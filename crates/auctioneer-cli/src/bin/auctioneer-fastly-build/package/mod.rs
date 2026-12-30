//! Inspection of the vendor package without extracting its members.
use crate::Result;
use flate2::read::MultiGzDecoder;
use std::fs::File;
use std::io::{self, Read, Write as _};
use std::path::Path;

const INVALID: &str = "invalid Fastly package";
const DIFFERENT: &str = "Fastly package differs from canonical build output";

pub(super) fn run(path: &Path) -> Result<()> {
    let input = File::open(path).map_err(|_error| "cannot read Fastly package")?;
    // Match CI's workspace-relative canonical build outputs, independent of
    // the helper binary's build directory. Neither file is extracted here.
    let adapter = Path::new("crates/auctioneer-adapter-fastly");
    let manifest = File::open(adapter.join("fastly.toml"))
        .map_err(|_error| "cannot read canonical Fastly manifest")?;
    let wasm = File::open(adapter.join("bin/main.wasm"))
        .map_err(|_error| "cannot read canonical Fastly guest")?;
    verify(input, manifest, wasm)?;
    writeln!(io::stdout().lock(), "verified Fastly package member: auctioneer/fastly.toml\nverified Fastly package member: auctioneer/bin/main.wasm")
        .map_err(|_error| "cannot write Fastly verification result")?;
    Ok(())
}

struct Counted<R> {
    inner: R,
    bytes: u64,
}

impl<R: Read> Read for Counted<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let count = self.inner.read(buf)?;
        self.bytes = self
            .bytes
            .checked_add(u64::try_from(count).map_err(|_error| io::Error::other(INVALID))?)
            .ok_or_else(|| io::Error::other(INVALID))?;
        Ok(count)
    }
}

fn compare<R: Read, C: Read>(input: &mut R, canonical: &mut C, wasm: bool) -> Result<()> {
    if wasm {
        let mut header = [0; 8];
        input
            .read_exact(&mut header)
            .map_err(|_error| "Fastly package guest is not WASM")?;
        if header != *b"\0asm\x01\0\0\0" {
            return Err("Fastly package guest is not WASM");
        }
        let mut expected = [0; 8];
        canonical
            .read_exact(&mut expected)
            .map_err(|_error| DIFFERENT)?;
        if header != expected {
            return Err(DIFFERENT);
        }
    }
    let mut actual = [0; 8192];
    let mut expected = [0; 8192];
    loop {
        let count = input.read(&mut actual).map_err(|_error| INVALID)?;
        if count == 0 {
            if canonical
                .read(&mut expected[..1])
                .map_err(|_error| DIFFERENT)?
                != 0
            {
                return Err(DIFFERENT);
            }
            return Ok(());
        }
        let expected_chunk = expected.get_mut(..count).ok_or(INVALID)?;
        canonical
            .read_exact(expected_chunk)
            .map_err(|_error| DIFFERENT)?;
        if actual.get(..count).ok_or(INVALID)? != expected_chunk {
            return Err(DIFFERENT);
        }
    }
}

fn unambiguous_field(field: &[u8]) -> bool {
    field
        .iter()
        .skip_while(|byte| **byte != 0)
        .all(|byte| *byte == 0)
}

fn verify<R: Read, M: Read, W: Read>(input: R, mut manifest: M, mut wasm: W) -> Result<()> {
    let reader = Counted {
        inner: MultiGzDecoder::new(input),
        bytes: 0,
    };
    let mut archive = tar::Archive::new(reader);
    let mut seen = [false; 4];
    let mut end = 0_u64;
    // Raw iteration refuses extension headers before the parser can consume or
    // normalize them. The short canonical paths need no GNU/PAX overrides;
    // sparse formats can also give different parsers different payloads.
    for item in archive.entries().map_err(|_error| INVALID)?.raw(true) {
        let mut entry = item.map_err(|_error| INVALID)?;
        let header = entry.header();
        let raw = header.as_bytes();
        // tar interprets the prefix only for exact USTAR magic/version.
        // Refuse nonempty fallback fields rather than accepting a second
        // parser's different interpretation of the member path.
        let prefix = &raw[345..500];
        let valid_prefix = if header.as_ustar().is_some() {
            unambiguous_field(prefix)
        } else {
            prefix.iter().all(|byte| *byte == 0)
        };
        if !unambiguous_field(&raw[..100])
            || raw[157..257].iter().any(|byte| *byte != 0)
            || !valid_prefix
        {
            return Err(INVALID);
        }
        let kind = header.entry_type();
        let name = entry.path_bytes();
        let index = match name.as_ref() {
            b"auctioneer/fastly.toml" if kind.is_file() || kind.is_contiguous() => 0,
            b"auctioneer/bin/main.wasm" if kind.is_file() || kind.is_contiguous() => 1,
            b"auctioneer" | b"auctioneer/" if kind.is_dir() && entry.size() == 0 => 2,
            b"auctioneer/bin" | b"auctioneer/bin/" if kind.is_dir() && entry.size() == 0 => 3,
            _ => return Err(INVALID),
        };
        let present = seen.get_mut(index).ok_or(INVALID)?;
        if *present {
            return Err("duplicate Fastly package member");
        }
        *present = true;
        end = entry
            .raw_file_position()
            .checked_add(entry.size().checked_add(511).ok_or(INVALID)? & !511)
            .ok_or(INVALID)?;
        match index {
            0 => compare(&mut entry, &mut manifest, false)?,
            1 => compare(&mut entry, &mut wasm, true)?,
            _ => {}
        }
    }
    // tar stops at the first zero block (and accepts EOF without one). Require
    // the complete two-block footer and block-aligned zero padding. Draining
    // through MultiGzDecoder also validates CRC/truncation, all gzip members,
    // trailing compressed garbage and archives hidden after the terminator.
    let mut remaining = archive.into_inner();
    let mut buffer = [0; 8192];
    loop {
        let count = remaining.read(&mut buffer).map_err(|_error| INVALID)?;
        if buffer
            .get(..count)
            .ok_or(INVALID)?
            .iter()
            .any(|byte| *byte != 0)
        {
            return Err(INVALID);
        }
        if count == 0 {
            break;
        }
    }
    let footer = remaining.bytes.checked_sub(end).ok_or(INVALID)?;
    if !seen[0] || !seen[1] || footer < 1024 || !footer.is_multiple_of(512) {
        return Err(INVALID);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::{Compression, write::GzEncoder};
    use tar::{Builder, EntryType, Header};

    const MANIFEST: &[u8] = b"name = 'fictional-package'\n";
    const WASM: &[u8] = b"\0asm\x01\0\0\0independent guest fixture";
    const MANIFEST_NAME: &str = "auctioneer/fastly.toml";
    const WASM_NAME: &str = "auctioneer/bin/main.wasm";

    fn members() -> Vec<(&'static str, EntryType, &'static [u8])> {
        vec![
            (MANIFEST_NAME, EntryType::Regular, MANIFEST),
            (WASM_NAME, EntryType::Regular, WASM),
        ]
    }
    fn tar_bytes(members: &[(&str, EntryType, &[u8])]) -> Vec<u8> {
        let mut archive = Builder::new(Vec::new());
        for (name, kind, bytes) in members {
            let mut header = Header::new_ustar();
            header.set_entry_type(*kind);
            header.set_size(u64::try_from(bytes.len()).unwrap());
            header.set_mode(0o600);
            header.set_cksum();
            archive.append_data(&mut header, name, *bytes).unwrap();
        }
        archive.into_inner().unwrap()
    }
    fn gzip(bytes: &[u8]) -> Vec<u8> {
        let mut encoder = GzEncoder::new(Vec::new(), Compression::fast());
        encoder.write_all(bytes).unwrap();
        encoder.finish().unwrap()
    }
    fn check(bytes: &[u8]) -> Result<()> {
        verify(bytes, MANIFEST, WASM)
    }
    #[test]
    fn refuses_extension_records_with_both_required_payloads_intact() {
        for kind in [
            EntryType::GNULongName,
            EntryType::GNULongLink,
            EntryType::XHeader,
            EntryType::XGlobalHeader,
            EntryType::GNUSparse,
        ] {
            for before in [false, true] {
                let mut rows = members();
                let extension = (MANIFEST_NAME, kind, b"auctioneer/fastly.toml\0".as_slice());
                if before {
                    rows.insert(0, extension);
                } else {
                    rows.push(extension);
                }
                assert!(
                    check(&gzip(&tar_bytes(&rows))).is_err(),
                    "{kind:?} before={before}"
                );
            }
        }
        // Even a benign path override cannot hide its raw extension header.
        let mut archive = Builder::new(Vec::new());
        archive
            .append_pax_extensions([("path", MANIFEST_NAME.as_bytes())])
            .unwrap();
        for (name, kind, bytes) in members() {
            let mut header = Header::new_ustar();
            header.set_entry_type(kind);
            header.set_size(u64::try_from(bytes.len()).unwrap());
            header.set_mode(0o600);
            header.set_cksum();
            archive.append_data(&mut header, name, bytes).unwrap();
        }
        assert!(check(&gzip(&archive.into_inner().unwrap())).is_err());
    }

    #[test]
    fn accepts_either_file_order_with_optional_canonical_directories() {
        for reverse in [false, true] {
            for dirs in [0_u8, 1, 2] {
                let mut rows = members();
                if reverse {
                    rows.reverse();
                }
                if dirs != 0 {
                    let names = if dirs == 1 {
                        ["auctioneer", "auctioneer/bin"]
                    } else {
                        ["auctioneer/", "auctioneer/bin/"]
                    };
                    for name in names {
                        rows.insert(0, (name, EntryType::Directory, b""));
                    }
                }
                assert_eq!(check(&gzip(&tar_bytes(&rows))), Ok(()));
            }
        }
        for kind in [EntryType::Continuous, EntryType::new(0)] {
            let rows: Vec<_> = members()
                .into_iter()
                .map(|(name, _, bytes)| (name, kind, bytes))
                .collect();
            assert_eq!(check(&gzip(&tar_bytes(&rows))), Ok(()));
        }
    }
    #[test]
    fn refuses_each_missing_extra_duplicate_and_directory_alias_member() {
        assert_eq!(check(&gzip(&tar_bytes(&members()))), Ok(()));
        for index in 0..2 {
            let mut rows = members();
            rows.remove(index);
            assert!(check(&gzip(&tar_bytes(&rows))).is_err(), "missing {index}");
            let mut duplicate = members();
            duplicate.push(duplicate[index]);
            assert!(
                check(&gzip(&tar_bytes(&duplicate))).is_err(),
                "duplicate {index}"
            );
        }
        for extra in [
            "unknown",
            "auctioneer/unknown",
            "auctioneer/bin/main.wasm/child",
        ] {
            let mut rows = members();
            rows.push((extra, EntryType::Regular, b""));
            assert!(check(&gzip(&tar_bytes(&rows))).is_err(), "extra {extra}");
        }
        for (first, second) in [
            ("auctioneer", "auctioneer/"),
            ("auctioneer/bin/", "auctioneer/bin"),
        ] {
            let mut rows = members();
            rows.extend([
                (first, EntryType::Directory, b"".as_slice()),
                (second, EntryType::Directory, b""),
            ]);
            assert!(check(&gzip(&tar_bytes(&rows))).is_err());
        }
        // Builder normalizes repeated slashes, so the raw lexical test owns them.
        for name in ["unknown/", "auctioneer/fastly.toml/"] {
            let mut rows = members();
            rows.push((name, EntryType::Directory, b""));
            assert!(check(&gzip(&tar_bytes(&rows))).is_err(), "directory {name}");
        }
    }
    #[test]
    fn refuses_every_nonregular_file_type_and_nonempty_directory() {
        for index in 0..2 {
            for kind in [
                EntryType::Directory,
                EntryType::Link,
                EntryType::Symlink,
                EntryType::Char,
                EntryType::Block,
                EntryType::Fifo,
                EntryType::GNUSparse,
                EntryType::GNULongName,
                EntryType::GNULongLink,
                EntryType::XHeader,
                EntryType::XGlobalHeader,
                EntryType::new(b'9'),
            ] {
                let mut rows = members();
                rows[index].1 = kind;
                assert!(check(&gzip(&tar_bytes(&rows))).is_err(), "{index} {kind:?}");
            }
        }
        let mut rows = members();
        rows.push(("auctioneer/", EntryType::Directory, b"hidden"));
        assert!(check(&gzip(&tar_bytes(&rows))).is_err());
    }
    // Builder normalizes paths, so raw header mutation owns invalid lexical controls.
    fn raw_name(bytes: &mut [u8], name: &[u8]) {
        let mut header = Header::from_byte_slice(&bytes[..512]).clone();
        header.as_mut_bytes()[..100].fill(0);
        header.as_mut_bytes()[..name.len()].copy_from_slice(name);
        header.set_cksum();
        bytes[..512].copy_from_slice(header.as_bytes());
    }
    // Raw mutation preserves the fixture payloads and checksums while exercising
    // format/prefix combinations that Builder deliberately does not emit.
    fn raw_format(bytes: &mut [u8], magic: [u8; 6], version: [u8; 2], prefix: &[u8]) {
        let mut header = Header::from_byte_slice(&bytes[..512]).clone();
        header.as_mut_bytes()[257..263].copy_from_slice(&magic);
        header.as_mut_bytes()[263..265].copy_from_slice(&version);
        let encoded_prefix = &mut header.as_mut_bytes()[345..500];
        encoded_prefix.fill(0);
        encoded_prefix[..prefix.len()].copy_from_slice(prefix);
        header.set_cksum();
        bytes[..512].copy_from_slice(header.as_bytes());
    }

    #[test]
    fn prefix_accepts_recognized_ustar_and_empty_legacy_headers() {
        for (offset, name, prefix) in [
            (0_usize, b"fastly.toml".as_slice(), b"auctioneer".as_slice()),
            (1024, b"main.wasm".as_slice(), b"auctioneer/bin".as_slice()),
        ] {
            let mut bytes = tar_bytes(&members());
            assert_eq!(check(&gzip(&bytes)), Ok(()));
            raw_name(&mut bytes[offset..], name);
            raw_format(&mut bytes[offset..], *b"ustar\0", *b"00", prefix);
            assert_eq!(check(&gzip(&bytes)), Ok(()));
        }
        for (magic, version) in [(*b"\0\0\0\0\0\0", *b"\0\0"), (*b"ustar ", *b" \0")] {
            for offset in [0_usize, 1024] {
                let mut bytes = tar_bytes(&members());
                raw_format(&mut bytes[offset..], magic, version, b"");
                assert_eq!(check(&gzip(&bytes)), Ok(()));
            }
        }
    }

    #[test]
    fn prefix_refuses_ignored_metadata_with_both_required_payloads_intact() {
        for (magic, version) in [
            (*b"\0\0\0\0\0\0", *b"\0\0"),
            (*b"other!", *b"00"),
            (*b"ustar\0", *b"01"),
            (*b"ustar ", *b" \0"),
        ] {
            for offset in [0_usize, 1024] {
                for prefix in [b"foreign".as_slice(), b"\0foreign".as_slice()] {
                    let mut bytes = tar_bytes(&members());
                    assert_eq!(check(&gzip(&bytes)), Ok(()));
                    raw_format(&mut bytes[offset..], magic, version, prefix);
                    assert_eq!(
                        check(&gzip(&bytes)),
                        Err("invalid Fastly package"),
                        "magic={magic:?}, version={version:?}, offset={offset}, prefix={prefix:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn refuses_raw_path_aliases_and_hidden_name_suffixes() {
        for name in [
            b"./auctioneer/fastly.toml".as_slice(),
            b"/auctioneer/fastly.toml",
            b"auctioneer//fastly.toml",
            b"auctioneer/../auctioneer/fastly.toml",
            b"auctioneer/./fastly.toml",
            b"auctioneer\\fastly.toml",
            b"auctioneer/fastly.toml/",
            b"auctioneer/fastly.toml\0hidden",
            b"auctioneer/\xffastly.toml",
        ] {
            let mut bytes = tar_bytes(&members());
            raw_name(&mut bytes, name);
            assert!(check(&gzip(&bytes)).is_err(), "{name:?}");
        }
        for name in [
            b"auctioneer///".as_slice(),
            b"auctioneer/bin//",
            b"./auctioneer/",
        ] {
            let mut rows = members();
            rows.insert(0, ("auctioneer/", EntryType::Directory, b""));
            let mut bytes = tar_bytes(&rows);
            raw_name(&mut bytes, name);
            assert!(check(&gzip(&bytes)).is_err());
        }
    }
    #[test]
    fn compares_each_canonical_file_with_independent_length_and_byte_controls() {
        for index in 0..2 {
            for replacement in [
                b"changed".as_slice(),
                b"",
                b"name = 'fictional-package'\nextra",
                b"\0asm\x01\0\0\0different guest",
            ] {
                let mut rows = members();
                rows[index].2 = replacement;
                assert!(
                    check(&gzip(&tar_bytes(&rows))).is_err(),
                    "{index} {replacement:?}"
                );
            }
        }
        let package = gzip(&tar_bytes(&members()));
        assert!(
            verify(
                package.as_slice(),
                b"different canonical manifest".as_slice(),
                WASM
            )
            .is_err()
        );
        assert!(
            verify(
                package.as_slice(),
                MANIFEST,
                b"\0asm\x01\0\0\0different canonical".as_slice()
            )
            .is_err()
        );
        let manifest = vec![b'm'; 0x8001];
        let mut wasm = b"\0asm\x01\0\0\0".to_vec();
        wasm.extend(vec![b'w'; 0x8001]);
        let rows = [
            (MANIFEST_NAME, EntryType::Regular, manifest.as_slice()),
            (WASM_NAME, EntryType::Regular, wasm.as_slice()),
        ];
        let large_package = gzip(&tar_bytes(&rows));
        assert_eq!(
            verify(
                large_package.as_slice(),
                manifest.as_slice(),
                wasm.as_slice()
            ),
            Ok(())
        );
        for index in [0, 8191, 8192, 0x8000] {
            let mut changed = manifest.clone();
            changed[index] ^= 1;
            assert!(
                verify(
                    large_package.as_slice(),
                    changed.as_slice(),
                    wasm.as_slice()
                )
                .is_err()
            );
        }
        for index in [8, 8191, 8192, 0x8008] {
            let mut changed = wasm.clone();
            changed[index] ^= 1;
            assert!(
                verify(
                    large_package.as_slice(),
                    manifest.as_slice(),
                    changed.as_slice()
                )
                .is_err()
            );
        }
    }
    #[test]
    fn wasm_header_is_required_even_when_canonical_bytes_match() {
        for invalid in [
            b"".as_slice(),
            b"\0asm\x01\0\0",
            b"\0asm\x02\0\0\0",
            b"fake\x01\0\0\0",
        ] {
            let mut rows = members();
            rows[1].2 = invalid;
            assert!(verify(gzip(&tar_bytes(&rows)).as_slice(), MANIFEST, invalid).is_err());
        }
    }
    #[test]
    fn refuses_malformed_gzip_tar_and_incomplete_or_hidden_footers() {
        let tar = tar_bytes(&members());
        let compressed = gzip(&tar);
        for bytes in [
            b"not gzip".as_slice(),
            &compressed[..compressed.len() - 1],
            &compressed[..10],
        ] {
            assert!(check(bytes).is_err());
        }
        let mut corrupt = compressed.clone();
        let last = corrupt.len() - 8;
        corrupt[last] ^= 1;
        assert!(check(&corrupt).is_err());
        let mut trailing = compressed.clone();
        trailing.extend(b"hidden compressed suffix");
        assert!(check(&trailing).is_err());
        let mut concatenated = compressed;
        concatenated.extend(gzip(b"hidden gzip member"));
        assert!(check(&concatenated).is_err());
        let mut corrupt_tar = tar.clone();
        corrupt_tar[0] ^= 1;
        assert!(check(&gzip(&corrupt_tar)).is_err());
        for length in [
            0,
            1,
            511,
            512,
            1024,
            tar.len() - 1024,
            tar.len() - 512,
            tar.len() - 1,
        ] {
            assert!(check(&gzip(&tar[..length])).is_err(), "truncated {length}");
        }
        let mut hidden = tar.clone();
        hidden.extend(tar_bytes(&members()));
        assert!(check(&gzip(&hidden)).is_err());
        let mut hidden_suffix = tar.clone();
        hidden_suffix.push(1);
        assert!(check(&gzip(&hidden_suffix)).is_err());
        let mut padded = tar;
        padded.extend([0; 512]);
        assert_eq!(check(&gzip(&padded)), Ok(()));
    }
}
