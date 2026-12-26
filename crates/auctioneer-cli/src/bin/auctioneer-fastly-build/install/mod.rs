//! Descriptor-relative atomic installation. Unsupported hosts fail explicitly.
use crate::Result;
#[cfg(unix)]
use std::io;
use std::path::Path;

pub(super) fn absolute(path: &Path) -> Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt as _;
        let bytes = path.as_os_str().as_bytes();
        if !bytes.starts_with(b"/")
            || bytes
                .split(|byte| *byte == b'/')
                .skip(1)
                .any(|part| part.is_empty() || part == b"." || part == b"..")
        {
            return Err("unsafe absolute Cargo path");
        }
        Ok(())
    }
    #[cfg(not(unix))]
    {
        let _path = path;
        Err("Fastly packaging requires a Unix host")
    }
}

pub(super) fn copy(source: &Path, destination: &Path) -> Result<()> {
    #[cfg(unix)]
    {
        let mut random = [0_u8; 16];
        getrandom::fill(&mut random).map_err(|_error| "cannot create private temporary name")?;
        let name = format!(".main.wasm-{}", hex::encode(random));
        unix::install(source, destination, &name, |reader, writer| {
            io::copy(reader, writer).map_err(|_error| "cannot copy selected artifact")?;
            Ok(())
        })
    }
    #[cfg(not(unix))]
    {
        let (_source, _destination) = (source, destination);
        Err("Fastly packaging requires a Unix host")
    }
}

#[cfg(unix)]
mod unix {
    use super::{Result, absolute};
    use rustix::fd::OwnedFd;
    use rustix::fs::{self, AtFlags, FileType, Mode, OFlags, Stat};
    use rustix::io::Errno;
    use std::ffi::{OsStr, OsString};
    use std::fs::File;
    use std::io::{Read as _, Seek as _, SeekFrom, Write as _};
    use std::path::Path;

    // Stat's time fields retain nanoseconds on both supported Unix backends.
    // Link count is intentionally absent: Cargo's two-link promotion is valid.
    #[derive(Debug, PartialEq, Eq)]
    struct State {
        device: i128,
        inode: i128,
        mode: i128,
        size: i128,
        modified: (i128, i128),
        changed: (i128, i128),
    }
    impl State {
        fn new(info: &Stat) -> Self {
            Self {
                device: info.st_dev.into(),
                inode: info.st_ino.into(),
                mode: info.st_mode.into(),
                size: info.st_size.into(),
                modified: (info.st_mtime.into(), info.st_mtime_nsec.into()),
                changed: (info.st_ctime.into(), info.st_ctime_nsec.into()),
            }
        }
        fn same_inode(&self, other: &Self) -> bool {
            self.device == other.device && self.inode == other.inode
        }
    }

    fn regular(info: &Stat) -> Result<State> {
        if FileType::from_raw_mode(info.st_mode) != FileType::RegularFile {
            return Err("selected file is not regular");
        }
        Ok(State::new(info))
    }

    struct Chain {
        directories: Vec<OwnedFd>,
        names: Vec<OsString>,
    }
    impl Chain {
        fn open(path: &Path, create_leaf: bool) -> Result<Self> {
            absolute(path)?;
            let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
            let root = fs::open("/", flags, Mode::empty())
                .map_err(|_error| "cannot pin root directory")?;
            let mut chain = Self {
                directories: vec![root],
                names: Vec::new(),
            };
            let mut parts = path.iter().skip(1).peekable();
            while let Some(part) = parts.next() {
                let parent = chain.last()?;
                if create_leaf && parts.peek().is_none() {
                    match fs::mkdirat(parent, part, Mode::from_raw_mode(0o755)) {
                        Ok(()) | Err(Errno::EXIST) => {}
                        Err(_error) => return Err("cannot create output directory"),
                    }
                }
                let child = fs::openat(parent, part, flags, Mode::empty())
                    .map_err(|_error| "cannot pin artifact directory")?;
                chain.directories.push(child);
                chain.names.push(part.to_owned());
            }
            chain.verify()?;
            Ok(chain)
        }
        fn last(&self) -> Result<&OwnedFd> {
            self.directories.last().ok_or("missing pinned directory")
        }
        fn verify(&self) -> Result<()> {
            for (name, pair) in self.names.iter().zip(self.directories.windows(2)) {
                let [parent, child] = pair else {
                    return Err("missing pinned directory");
                };
                let named = fs::statat(parent, name, AtFlags::SYMLINK_NOFOLLOW)
                    .map_err(|_error| "artifact directory changed")?;
                let opened = fs::fstat(child).map_err(|_error| "artifact directory changed")?;
                if FileType::from_raw_mode(named.st_mode) != FileType::Directory
                    || FileType::from_raw_mode(opened.st_mode) != FileType::Directory
                    || !State::new(&named).same_inode(&State::new(&opened))
                {
                    return Err("artifact directory changed");
                }
            }
            Ok(())
        }
    }

    fn destination_state(directory: &OwnedFd, name: &OsStr) -> Result<Option<State>> {
        match fs::statat(directory, name, AtFlags::SYMLINK_NOFOLLOW) {
            Ok(info) => regular(&info).map(Some),
            Err(Errno::NOENT) => Ok(None),
            Err(_error) => Err("cannot inspect destination"),
        }
    }

    struct Temporary<'a> {
        directory: &'a OwnedFd,
        name: &'a str,
        file: File,
        original: State,
        armed: bool,
    }
    impl Drop for Temporary<'_> {
        fn drop(&mut self) {
            // Never remove a replacement supplied by another actor.
            if !self.armed {
                return;
            }
            if let Ok(info) = fs::statat(self.directory, self.name, AtFlags::SYMLINK_NOFOLLOW)
                && self.original.same_inode(&State::new(&info))
            {
                let _ignored = fs::unlinkat(self.directory, self.name, AtFlags::empty());
            }
        }
    }

    pub(super) fn install(
        source: &Path,
        destination: &Path,
        temporary_name: &str,
        transfer: impl FnOnce(&mut File, &mut File) -> Result<()>,
    ) -> Result<()> {
        absolute(source)?;
        absolute(destination)?;
        let source_parent = Chain::open(source.parent().ok_or("missing artifact parent")?, false)?;
        let source_name = source.file_name().ok_or("missing artifact name")?;
        let descriptor = fs::openat(
            source_parent.last()?,
            source_name,
            OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC,
            Mode::empty(),
        )
        .map_err(|_error| "cannot open selected artifact")?;
        let mut reader = File::from(descriptor);
        let original =
            regular(&fs::fstat(&reader).map_err(|_error| "cannot inspect selected artifact")?)?;
        let mut header = [0_u8; 8];
        reader
            .read_exact(&mut header)
            .map_err(|_error| "selected artifact is not regular WASM")?;
        if header != *b"\0asm\x01\0\0\0" {
            return Err("selected artifact is not regular WASM");
        }
        reader
            .seek(SeekFrom::Start(0))
            .map_err(|_error| "cannot rewind selected artifact")?;
        let output = Chain::open(
            destination.parent().ok_or("missing destination parent")?,
            true,
        )?;
        let directory = output.last()?;
        let name = destination.file_name().ok_or("missing destination name")?;
        let before = destination_state(directory, name)?;
        if before
            .as_ref()
            .is_some_and(|state| state.same_inode(&original))
        {
            return Err("source and destination are the same file");
        }
        let temporary_descriptor = fs::openat(
            directory,
            temporary_name,
            OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC,
            Mode::from_raw_mode(0o600),
        )
        .map_err(|_error| "cannot create private temporary file")?;
        let file = File::from(temporary_descriptor);
        let temp_state =
            regular(&fs::fstat(&file).map_err(|_error| "cannot inspect private temporary file")?)?;
        let mut temporary = Temporary {
            directory,
            name: temporary_name,
            file,
            original: temp_state,
            armed: true,
        };
        transfer(&mut reader, &mut temporary.file)?;
        temporary
            .file
            .flush()
            .and_then(|()| temporary.file.sync_all())
            .map_err(|_error| "cannot sync selected artifact")?;
        source_parent.verify()?;
        output.verify()?;
        let named_source = fs::statat(
            source_parent.last()?,
            source_name,
            AtFlags::SYMLINK_NOFOLLOW,
        )
        .map_err(|_error| "selected artifact changed during copy")?;
        let opened_source =
            fs::fstat(&reader).map_err(|_error| "selected artifact changed during copy")?;
        if regular(&opened_source)? != original
            || regular(&named_source)? != original
            || destination_state(directory, name)? != before
        {
            return Err("artifact or destination changed during copy");
        }
        let named_temp = fs::statat(directory, temporary_name, AtFlags::SYMLINK_NOFOLLOW)
            .map_err(|_error| "private temporary file changed")?;
        let opened_temp =
            fs::fstat(&temporary.file).map_err(|_error| "private temporary file changed")?;
        if regular(&named_temp)? != regular(&opened_temp)?
            || !temporary.original.same_inode(&State::new(&named_temp))
        {
            return Err("private temporary file changed");
        }
        fs::renameat(directory, temporary_name, directory, name)
            .map_err(|_error| "cannot replace selected guest")?;
        temporary.armed = false;
        Ok(())
    }
}

#[cfg(test)]
#[cfg(unix)]
mod tests {
    use super::*;
    use crate::tests::{Fixture, GUEST, OLD, lexical};
    use std::fs;
    use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _, symlink};
    use std::time::UNIX_EPOCH;

    #[test]
    fn safe_copy_refuses_non_wasm_and_traversal() {
        let f = Fixture::new();
        fs::write(&f.source, b"not wasm").unwrap();
        f.unchanged(|| copy(&f.source, &f.destination));
        fs::write(&f.source, GUEST).unwrap();
        for (source, destination) in [
            (
                lexical(
                    f.source.parent().unwrap(),
                    "/../release/auctioneer-adapter-fastly.wasm",
                ),
                f.destination.clone(),
            ),
            (
                f.source.clone(),
                lexical(f.destination.parent().unwrap(), "/../bin/main.wasm"),
            ),
            (
                lexical(
                    f.source.parent().unwrap(),
                    "//auctioneer-adapter-fastly.wasm",
                ),
                f.destination.clone(),
            ),
            (
                f.source.clone(),
                lexical(f.destination.parent().unwrap(), "/./main.wasm"),
            ),
        ] {
            f.unchanged(|| copy(&source, &destination));
        }
        assert!(f.source.is_file());
        fs::remove_file(&f.source).unwrap();
        fs::create_dir_all(&f.source).unwrap();
        f.unchanged(|| copy(&f.source, &f.destination));
    }

    #[test]
    fn source_destination_and_ancestor_symlinks_refuse() {
        let f = Fixture::new();
        for path in [
            &f.source,
            f.source.parent().unwrap(),
            f.destination.parent().unwrap(),
            &f.destination,
        ] {
            assert!(path.exists(), "before-state file or ancestor exists");
            let original = path.with_extension("original");
            fs::rename(path, &original).unwrap();
            symlink(&original, path).unwrap();
            f.unchanged(|| copy(&f.source, &f.destination));
            assert!(fs::symlink_metadata(path).unwrap().is_symlink());
            fs::remove_file(path).unwrap();
            fs::rename(original, path).unwrap();
        }
        assert_eq!(fs::read(&f.destination).unwrap(), OLD);
    }

    #[test]
    fn regular_cargo_two_link_promotion_is_valid() {
        let f = Fixture::new();
        fs::hard_link(&f.source, f.source.with_extension("alias")).unwrap();
        assert_eq!(fs::metadata(&f.source).unwrap().nlink(), 2);
        copy(&f.source, &f.destination).unwrap();
        assert_eq!(fs::read(&f.destination).unwrap(), GUEST);
    }

    #[test]
    fn same_inode_and_nonregular_destination_refuse() {
        let f = Fixture::new();
        assert!(f.destination.is_file(), "before-state destination exists");
        fs::remove_file(&f.destination).unwrap();
        fs::hard_link(&f.source, &f.destination).unwrap();
        f.unchanged(|| copy(&f.source, &f.destination));
        fs::remove_file(&f.destination).unwrap();
        fs::create_dir_all(&f.destination).unwrap();
        assert!(copy(&f.source, &f.destination).is_err());
        assert!(f.destination.is_dir());
    }
    fn transferred(reader: &mut fs::File, writer: &mut fs::File) -> Result<()> {
        io::copy(reader, writer)
            .map(|_bytes| ())
            .map_err(|_error| "fictional copy failure")
    }
    const TEMP: &str = ".main.wasm-0123456789abcdef0123456789abcdef";

    #[test]
    fn changed_source_state_and_name_refuse_and_clean_owned_temporary() {
        for change in [
            "bytes", "mode", "name", "missing", "mtime", "ctime", "symlink",
        ] {
            let f = Fixture::new();
            assert!(f.source.is_file(), "before-state source exists");
            f.unchanged(|| {
                unix::install(&f.source, &f.destination, TEMP, |reader, writer| {
                    transferred(reader, writer)?;
                    match change {
                        "bytes" => fs::write(&f.source, b"\0asm\x01\0\0\0changed source").unwrap(),
                        "mode" => fs::set_permissions(
                            &f.source,
                            fs::Permissions::from_mode(
                                fs::metadata(&f.source).unwrap().permissions().mode() ^ 0o100,
                            ),
                        )
                        .unwrap(),
                        "name" => {
                            fs::rename(&f.source, f.source.with_extension("old")).unwrap();
                            fs::write(&f.source, GUEST).unwrap();
                        }
                        "missing" => fs::remove_file(&f.source).unwrap(),
                        "symlink" => {
                            let old = f.source.with_extension("old");
                            fs::rename(&f.source, &old).unwrap();
                            symlink(old, &f.source).unwrap();
                        }
                        "mtime" => fs::File::open(&f.source)
                            .unwrap()
                            .set_modified(UNIX_EPOCH)
                            .unwrap(),
                        "ctime" => {
                            let modified = fs::metadata(&f.source).unwrap().modified().unwrap();
                            fs::write(&f.source, GUEST).unwrap();
                            fs::File::open(&f.source)
                                .unwrap()
                                .set_modified(modified)
                                .unwrap();
                        }
                        _ => panic!("unknown fixture mutation"),
                    }
                    Ok(())
                })
            });
            assert!(!f.destination.parent().unwrap().join(TEMP).exists());
        }
    }

    #[test]
    fn changed_destination_state_and_presence_are_never_overwritten() {
        for change in ["bytes", "mode", "name", "missing", "symlink"] {
            let f = Fixture::new();
            assert!(f.destination.is_file());
            let result = unix::install(&f.source, &f.destination, TEMP, |reader, writer| {
                transferred(reader, writer)?;
                match change {
                    "bytes" => fs::write(&f.destination, b"external replacement").unwrap(),
                    "mode" => {
                        fs::set_permissions(
                            &f.destination,
                            fs::Permissions::from_mode(
                                fs::metadata(&f.destination).unwrap().permissions().mode() ^ 0o100,
                            ),
                        )
                        .unwrap();
                    }
                    "name" => {
                        fs::rename(&f.destination, f.destination.with_extension("old")).unwrap();
                        fs::write(&f.destination, OLD).unwrap();
                    }
                    "missing" => fs::remove_file(&f.destination).unwrap(),
                    "symlink" => {
                        fs::remove_file(&f.destination).unwrap();
                        symlink(&f.source, &f.destination).unwrap();
                    }
                    _ => panic!("unknown fixture mutation"),
                }
                Ok(())
            });
            assert!(result.is_err());
            match change {
                "bytes" => assert_eq!(fs::read(&f.destination).unwrap(), b"external replacement"),
                "missing" => assert!(!f.destination.exists()),
                "symlink" => assert!(fs::symlink_metadata(&f.destination).unwrap().is_symlink()),
                _ => assert_eq!(fs::read(&f.destination).unwrap(), OLD),
            }
            assert!(!f.destination.parent().unwrap().join(TEMP).exists());
        }
    }

    #[test]
    fn changed_ancestors_refuse_through_pinned_directories() {
        for output in [false, true] {
            let f = Fixture::new();
            let parent = if output {
                f.destination.parent().unwrap()
            } else {
                f.source.parent().unwrap()
            };
            let moved = parent.with_extension("moved");
            let result = unix::install(&f.source, &f.destination, TEMP, |reader, writer| {
                transferred(reader, writer)?;
                fs::rename(parent, &moved).unwrap();
                fs::create_dir_all(parent).unwrap();
                Ok(())
            });
            assert!(result.is_err());
            if output {
                assert_eq!(fs::read(moved.join("main.wasm")).unwrap(), OLD);
                assert!(!parent.join("main.wasm").exists());
                assert!(!moved.join(TEMP).exists());
            } else {
                assert_eq!(fs::read(&f.destination).unwrap(), OLD);
            }
        }
    }

    #[test]
    fn temporary_collision_failure_and_replacement_preserve_other_entries() {
        for change in ["collision", "transfer", "replacement", "symlink"] {
            let f = Fixture::new();
            let temporary = f.destination.parent().unwrap().join(TEMP);
            if change == "collision" {
                fs::write(&temporary, b"unowned collision").unwrap();
            }
            f.unchanged(|| {
                unix::install(&f.source, &f.destination, TEMP, |reader, writer| {
                    transferred(reader, writer)?;
                    match change {
                        "transfer" => return Err("fictional copy failure"),
                        "replacement" => {
                            fs::remove_file(&temporary).unwrap();
                            fs::write(&temporary, b"unowned replacement").unwrap();
                        }
                        "symlink" => {
                            fs::remove_file(&temporary).unwrap();
                            symlink(&f.source, &temporary).unwrap();
                        }
                        _ => panic!("unknown fixture mutation"),
                    }
                    Ok(())
                })
            });
            match change {
                "collision" => assert_eq!(fs::read(&temporary).unwrap(), b"unowned collision"),
                "replacement" => assert_eq!(fs::read(&temporary).unwrap(), b"unowned replacement"),
                "symlink" => assert!(fs::symlink_metadata(&temporary).unwrap().is_symlink()),
                _ => assert!(!temporary.exists()),
            }
        }
    }

    #[test]
    fn absent_destination_leaf_is_created_with_private_regular_output() {
        let f = Fixture::new();
        assert!(f.destination.is_file());
        fs::remove_file(&f.destination).unwrap();
        fs::remove_dir(f.destination.parent().unwrap()).unwrap();
        copy(&f.source, &f.destination).unwrap();
        assert_eq!(fs::read(&f.destination).unwrap(), GUEST);
        assert_eq!(
            fs::metadata(&f.destination).unwrap().permissions().mode() & 0o777,
            0o600
        );
        assert_eq!(
            fs::read_dir(f.destination.parent().unwrap())
                .unwrap()
                .count(),
            1
        );
    }
}
