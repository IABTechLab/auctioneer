# Rust dependency inventory — 2026-12-17

Baseline: 104b30a1cc0a03a6677a5f8c873e4b6dafd5ba0b. Registry queries completed at 2026-12-17T22:02:37.332925+00:00.
Issue: [#284](https://github.com/IABTechLab/auctioneer/issues/284), under #12.

This is a frozen read-only discovery record, not an upgraded lockfile, executed compatibility evidence or a parallel backlog. The workspace manifest and lockfile remain the active declarations. Available versions below are candidates; actual resolver selection and feature/root reachability require implementation verification.

The baseline contains **471 locked package entries** and **73 project-owned registry declarations**. Queries cover **414 baseline names**, plus **5 additional SDK exact-pin names**. **29 declarations** have a newer stable candidate than their current lock selection or require a changed version requirement. **183 registry package entries** have a newer stable release; this is not a prediction of how many packages can be upgraded together.

Source: `https://crates.io/api/v1/crates/{name}`. Selection excludes yanked releases and SemVer prereleases; build metadata such as `+spec-1.1.0` is preserved and is not mistaken for a prerelease. An initial classifier that rejected hyphens in build metadata was corrected and all baseline names were queried again; this report contains only the corrected complete result.

## Project-owned registry declarations

Local workspace and Git SDK declarations are excluded from this table and retain their existing owners. Version ranges that already admit the selected current stable release need a lock refresh rather than unnecessary manifest churn.

| Package | Requirement | Locked versions by name | Available stable | Latest admitted by requirement | Declaration owner |
| --- | --- | --- | --- | --- | --- |
| aho-corasick | =1.1.5 | 1.1.5 | 1.1.5 | yes | Cargo.toml / workspace.dependencies |
| anyhow | 1 | 1.0.104 | 1.0.105 | yes | Cargo.toml / workspace.dependencies |
| async-trait | 0.1 | 0.1.92 | 0.1.92 | yes | Cargo.toml / workspace.dependencies |
| axum | 0.8 | 0.8.9 | 0.8.9 | yes | Cargo.toml / workspace.dependencies |
| base64 | =0.23.1 | 0.22.1, 0.23.1 | 0.23.1 | yes | Cargo.toml / workspace.dependencies |
| brotli | =8.0.4 | 8.0.4 | 9.1.6 | no | Cargo.toml / workspace.dependencies |
| bytes | =1.12.1 | 1.12.1 | 1.12.2 | no | Cargo.toml / workspace.dependencies |
| chrono | 0.4 | 0.4.45 | 0.4.46 | yes | Cargo.toml / workspace.dependencies |
| clap | 4 | 4.6.10 | 4.6.10 | yes | Cargo.toml / workspace.dependencies |
| cookie | =0.18.2 | 0.18.2 | 0.18.4 | no | Cargo.toml / workspace.dependencies |
| fastly | =0.13.3 | 0.13.3 | 0.13.3 | yes | Cargo.toml / workspace.dependencies |
| flate2 | 1 | 1.1.9 | 1.1.11 | yes | Cargo.toml / workspace.dependencies |
| fs2 | 0.4 | 0.4.3 | 0.4.3 | yes | Cargo.toml / workspace.dependencies |
| futures | 0.3 | 0.3.34 | 0.3.34 | yes | Cargo.toml / workspace.dependencies |
| getrandom | 0.4 | 0.2.17, 0.3.4, 0.4.3 | 0.4.4 | yes | Cargo.toml / workspace.dependencies |
| gimli | =0.34.0 | 0.34.0 | 0.34.1 | no | Cargo.toml / workspace.dependencies |
| hex | 0.4 | 0.4.3 | 0.4.3 | yes | Cargo.toml / workspace.dependencies |
| hmac | =0.13.0 | 0.13.0 | 0.13.0 | yes | Cargo.toml / workspace.dependencies |
| http | 1 | 1.4.2 | 1.6.0 | yes | Cargo.toml / workspace.dependencies |
| http-body-util | 0.1 | 0.1.5 | 0.1.5 | yes | Cargo.toml / workspace.dependencies |
| hyper | 1 | 1.12.0 | 1.13.1 | yes | Cargo.toml / workspace.dependencies |
| hyper-util | 0.1 | 0.1.21 | 0.1.22 | yes | Cargo.toml / workspace.dependencies |
| ipnetwork | 0.21 | 0.21.1 | 0.21.1 | yes | Cargo.toml / workspace.dependencies |
| js-sys | 0.3 | 0.3.107 | 0.3.107 | yes | crates/auctioneer-adapter-cloudflare/Cargo.toml / target.cfg(target_arch = "wasm32").dependencies |
| jsonschema | =0.62.0 | 0.62.0 | 0.66.1 | no | Cargo.toml / workspace.dependencies |
| jsonschema-macros-core | =0.62.0 | 0.62.0 | 0.66.1 | no | Cargo.toml / workspace.dependencies |
| log | 0.4 | 0.4.35 | 0.4.35 | yes | Cargo.toml / workspace.dependencies |
| lru | 0.19 | 0.19.1 | 0.19.2 | yes | Cargo.toml / workspace.dependencies |
| mime | 0.3.18 | 0.3.18 | 0.3.18 | yes | Cargo.toml / workspace.dependencies |
| object | =0.41.0 | 0.39.1, 0.41.0 | 0.41.1 | no | Cargo.toml / workspace.dependencies |
| once_cell | 1 | 1.21.4 | 1.21.4 | yes | Cargo.toml / workspace.dependencies |
| percent-encoding | 2 | 2.3.2 | 2.3.2 | yes | Cargo.toml / workspace.dependencies |
| png | =0.18.1 | 0.18.1 | 0.18.1 | yes | Cargo.toml / workspace.dependencies |
| proc-macro2 | 1 | 1.0.107 | 1.0.107 | yes | Cargo.toml / workspace.dependencies |
| proptest | 1 | 1.12.0 | 1.12.0 | yes | Cargo.toml / workspace.dependencies |
| psl | 2 | 2.1.260 | 2.1.280 | yes | Cargo.toml / workspace.dependencies |
| pulldown-cmark | =0.13.6 | 0.13.6 | 0.13.6 | yes | crates/auctioneer-openrtb-catalogue/Cargo.toml / dependencies |
| quote | 1 | 1.0.47 | 1.0.47 | yes | Cargo.toml / workspace.dependencies |
| regex | =1.13.2 | 1.13.2 | 1.13.2 | yes | Cargo.toml / workspace.dependencies |
| regex-automata | =0.4.19 | 0.4.19 | 0.4.19 | yes | Cargo.toml / workspace.dependencies |
| regex-syntax | =0.8.12 | 0.8.12 | 0.8.12 | yes | Cargo.toml / workspace.dependencies |
| reqwest | 0.12 | 0.12.28, 0.13.4 | 0.13.5 | no | Cargo.toml / workspace.dependencies |
| rustix | 1.1 | 1.1.6 | 1.1.6 | yes | Cargo.toml / workspace.dependencies |
| rustls | 0.23 | 0.23.46 | 0.23.49 | yes | Cargo.toml / workspace.dependencies |
| serde | 1 | 1.0.229 | 1.0.230 | yes | Cargo.toml / workspace.dependencies |
| serde_json | 1 | 1.0.150 | 1.0.157 | yes | Cargo.toml / workspace.dependencies |
| serde_path_to_error | 0.1 | 0.1.20 | 0.1.20 | yes | Cargo.toml / workspace.dependencies |
| serde_yaml_ng | =0.10.0 | 0.10.0 | 0.10.0 | yes | Cargo.toml / workspace.dependencies |
| sha2 | 0.11 | 0.9.9, 0.11.1 | 0.11.3 | yes | Cargo.toml / workspace.dependencies |
| simple_logger | 5 | 5.2.0 | 5.2.0 | yes | Cargo.toml / workspace.dependencies |
| spin-sdk | =8.0.0 | 8.0.0 | 8.0.0 | yes | Cargo.toml / workspace.dependencies |
| subtle | 2 | 2.6.1 | 2.6.1 | yes | Cargo.toml / workspace.dependencies |
| syn | 3 | 1.0.109, 2.0.119, 3.0.10 | 3.0.10 | yes | Cargo.toml / workspace.dependencies |
| tar | 0.4.46 | 0.4.46 | 0.4.47 | yes | Cargo.toml / workspace.dependencies |
| tempfile | 3 | 3.27.0 | 3.27.0 | yes | Cargo.toml / workspace.dependencies |
| testing_logger | 0.1 | 0.1.1 | 0.1.1 | yes | Cargo.toml / workspace.dependencies |
| thiserror | 2 | 1.0.69, 2.0.21 | 2.0.21 | yes | Cargo.toml / workspace.dependencies |
| time | 0.3 | 0.3.55 | 0.3.55 | yes | Cargo.toml / workspace.dependencies |
| tokio | 1 | 1.54.1 | 1.54.2 | yes | Cargo.toml / workspace.dependencies |
| tokio-rustls | 0.26 | 0.26.6 | 0.26.6 | yes | Cargo.toml / workspace.dependencies |
| toml | 1.2 | 1.2.2+spec-1.1.0 | 1.2.3+spec-1.1.0 | yes | Cargo.toml / workspace.dependencies |
| tracing | 0.1 | 0.1.44 | 0.1.45 | yes | Cargo.toml / workspace.dependencies |
| trybuild | =1.0.125 | 1.0.125 | 1.0.128 | no | Cargo.toml / workspace.dependencies |
| unicode-case-mapping | =1.0.0 | 1.0.0 | 1.0.0 | yes | Cargo.toml / workspace.dependencies |
| url | 2 | 2.5.9 | 2.5.9 | yes | Cargo.toml / workspace.dependencies |
| uuid-simd | =0.8.0 | 0.8.0 | 0.8.0 | yes | Cargo.toml / workspace.dependencies |
| validator | 0.21 | 0.21.0 | 0.21.0 | yes | Cargo.toml / workspace.dependencies |
| wasm-encoder | =0.263.0 | 0.262.0, 0.263.0 | 0.264.0 | no | Cargo.toml / workspace.dependencies |
| wasmparser | =0.263.0 | 0.262.0, 0.263.0 | 0.264.0 | no | Cargo.toml / workspace.dependencies |
| web-time | 1 | 1.1.0 | 1.1.0 | yes | Cargo.toml / workspace.dependencies |
| worker | =0.8.5 | 0.8.5 | 0.9.0 | no | Cargo.toml / workspace.dependencies |
| yaml-rust2 | =0.13.2 | 0.13.2 | 0.13.2 | yes | Cargo.toml / workspace.dependencies |
| zeroize | 1.9 | 1.9.2 | 1.9.2 | yes | Cargo.toml / workspace.dependencies |

## Selected SDK exact requirements

Official EdgeZero v1.0.1 resolves to 05dabecf17dcaddb4a2afb1471faf8811b7adbaa. Its [workspace manifest](https://github.com/IABTechLab/edgezero/blob/05dabecf17dcaddb4a2afb1471faf8811b7adbaa/Cargo.toml) is the source of the following exact requirements. These declarations do not prove that optional dependencies are reachable in an Auctioneer feature graph. In particular, optional AWS services must remain disabled unless already selected by an approved application path.

| Package | SDK exact pin | Available stable | Newer published |
| --- | --- | --- | --- |
| alloc-no-stdlib | 3.0.0 | 3.0.0 | no |
| alloc-stdlib | 0.3.0 | 0.3.0 | no |
| adler2 | 2.0.1 | 2.0.1 | no |
| async-compression | 0.4.54 | 0.4.54 | no |
| aws-config | 1.14.0 | 1.15.0 | yes |
| aws-sdk-dynamodb | 1.143.0 | 1.144.0 | yes |
| aws-sdk-secretsmanager | 1.132.0 | 1.133.0 | yes |
| aws-smithy-runtime-api | 1.22.3 | 1.23.0 | yes |
| aws-types | 1.8.0 | 1.8.0 | no |
| base64 | 0.23.1 | 0.23.1 | no |
| brotli | 9.1.5 | 9.1.6 | yes |
| brotli-decompressor | 6.4.2 | 6.4.2 | no |
| bytes | 1.12.2 | 1.12.2 | no |
| compression-codecs | 0.4.49 | 0.4.49 | no |
| compression-core | 0.4.34 | 0.4.34 | no |
| crc32fast | 1.5.6 | 1.5.6 | no |
| fastly | 0.13.3 | 0.13.3 | no |
| fastly-shared | 0.13.3 | 0.13.3 | no |
| fastly-sys | 0.13.3 | 0.13.3 | no |
| flate2 | 1.1.11 | 1.1.11 | no |
| http | 1.6.0 | 1.6.0 | no |
| httparse | 1.10.1 | 1.10.1 | no |
| hyper | 1.13.1 | 1.13.1 | no |
| miniz_oxide | 0.9.1 | 0.9.1 | no |
| log-fastly | 0.13.3 | 0.13.3 | no |
| reqwest | 0.13.5 | 0.13.5 | no |
| simd-adler32 | 0.3.10 | 0.3.10 | no |
| rustls | 0.23.48 | 0.23.49 | yes |
| serde_json | 1.0.157 | 1.0.157 | no |
| percent-encoding | 2.3.2 | 2.3.2 | no |
| spin-sdk | 8.0.0 | 8.0.0 | no |
| tokio-rustls | 0.26.6 | 0.26.6 | no |
| url | 2.5.9 | 2.5.9 | no |
| worker | 0.9.0 | 0.9.0 | no |
| wasm-streams | 0.7.1 | 0.7.1 | no |

The six below-latest SDK declarations require explicit classification: four AWS cohort pins where selected, plus Brotli and rustls. Preserve the selected SDK and audited tuple; do not loosen upstream requirements, add a fork or advertise strict all-latest completion. Any accepted scope exception must name the retained versions and affected graph; otherwise the all-latest outcome remains blocked.

## Complete baseline lock inventory

Each baseline package entry appears once. A lower version may remain because of a transitive major constraint, target-only dependency or compatibility requirement; only the future resolver/root audit can establish that reason. Source-owned copies inside retained upstream archives are provenance, not independently editable application dependencies.

Baseline SDK source: git+https://github.com/IABTechLab/edgezero?tag=v1.0.0#cfcbfd2f41934176bef8f1c48b5a91a927a42e28. Both vendored patch identities remain governed by vendor/README.md.

| Package | Locked | Available stable | Source | Publication status |
| --- | --- | --- | --- | --- |
| adler2 | 2.0.1 | 2.0.1 | registry |  |
| ahash | 0.8.12 | 0.8.17 | registry | newer stable published |
| aho-corasick | 1.1.5 | 1.1.5 | registry |  |
| alloc-no-stdlib | 2.0.4 | 3.0.0 | registry | newer stable published |
| alloc-stdlib | 0.2.4 | 0.3.0 | registry | newer stable published |
| allocator-api2 | 0.2.21 | 0.4.0 | registry | newer stable published |
| android_system_properties | 0.1.6 | 0.1.7 | registry | newer stable published |
| anstream | 1.0.0 | 1.0.1 | registry | newer stable published |
| anstyle | 1.0.14 | 1.0.15 | registry | newer stable published |
| anstyle-parse | 1.0.0 | 1.0.1 | registry | newer stable published |
| anstyle-query | 1.1.5 | 1.1.6 | registry | newer stable published |
| anstyle-wincon | 3.0.11 | 3.0.12 | registry | newer stable published |
| anyhow | 1.0.104 | 1.0.105 | registry | newer stable published |
| ar_archive_writer | 0.5.5 | 0.5.5 | registry |  |
| arraydeque | 0.5.1 | 0.5.1 | registry |  |
| async-compression | 0.4.43 | 0.4.54 | registry | newer stable published |
| async-stream | 0.3.6 | 0.3.6 | registry |  |
| async-stream-impl | 0.3.6 | 0.3.6 | registry |  |
| async-trait | 0.1.92 | 0.1.92 | registry |  |
| atomic-waker | 1.1.2 | 1.1.2 | registry |  |
| auctioneer-adapter-axum | 0.1.0 | not registry-owned | workspace |  |
| auctioneer-adapter-cloudflare | 0.1.0 | not registry-owned | workspace |  |
| auctioneer-adapter-fastly | 0.1.0 | not registry-owned | workspace |  |
| auctioneer-adapter-spin | 0.1.0 | not registry-owned | workspace |  |
| auctioneer-bidder | 0.1.0 | not registry-owned | workspace |  |
| auctioneer-cli | 0.1.0 | not registry-owned | workspace |  |
| auctioneer-config | 0.1.0 | not registry-owned | workspace |  |
| auctioneer-config-data | 0.1.0 | not registry-owned | workspace |  |
| auctioneer-core | 0.1.0 | not registry-owned | workspace |  |
| auctioneer-exchange | 0.1.0 | not registry-owned | workspace |  |
| auctioneer-gvl-schema | 0.1.0 | not registry-owned | workspace |  |
| auctioneer-macros | 0.1.0 | not registry-owned | workspace |  |
| auctioneer-openrtb | 0.1.0 | not registry-owned | workspace |  |
| auctioneer-openrtb-catalogue | 0.1.0 | not registry-owned | workspace |  |
| auctioneer-privacy | 0.1.0 | not registry-owned | workspace |  |
| auctioneer-runtime | 0.1.0 | not registry-owned | workspace |  |
| autocfg | 1.5.1 | 1.5.2 | registry | newer stable published |
| aws-lc-rs | 1.19.0 | 1.20.0 | registry | newer stable published |
| aws-lc-sys | 0.47.0 | 0.48.0 | registry | newer stable published |
| axum | 0.8.9 | 0.8.9 | registry |  |
| axum-core | 0.5.6 | 0.5.6 | registry |  |
| base16ct | 1.0.0 | 1.0.0 | registry |  |
| base64 | 0.22.1 | 0.23.1 | registry | newer stable published |
| base64 | 0.23.1 | 0.23.1 | registry |  |
| bit-set | 0.8.0 | 0.11.1 | registry | newer stable published |
| bit-set | 0.11.1 | 0.11.1 | registry |  |
| bit-vec | 0.8.0 | 0.10.2 | registry | newer stable published |
| bit-vec | 0.10.2 | 0.10.2 | registry |  |
| bitflags | 1.3.2 | 2.13.2 | registry | newer stable published |
| bitflags | 2.13.2 | 2.13.2 | registry |  |
| block-buffer | 0.9.0 | 0.12.2 | registry | newer stable published |
| block-buffer | 0.12.1 | 0.12.2 | registry | newer stable published |
| borrow-or-share | 0.2.4 | 0.2.4 | registry |  |
| borsh | 1.8.1 | 1.9.0 | registry | newer stable published |
| borsh-derive | 1.8.1 | 1.9.0 | registry | newer stable published |
| brotli | 8.0.4 | 9.1.6 | registry | newer stable published |
| brotli-decompressor | 5.0.1 | 6.4.2 | registry | newer stable published |
| bstr | 1.14.0 | 1.14.0 | registry |  |
| bumpalo | 3.20.4 | 3.20.4 | registry |  |
| bytecount | 0.6.9 | 0.6.9 | registry |  |
| bytes | 1.12.1 | 1.12.2 | registry | newer stable published |
| cc | 1.11.3 | 1.14.0 | registry | newer stable published |
| cfg-if | 1.0.5 | 1.0.5 | registry |  |
| cfg_aliases | 0.2.2 | 0.2.2 | registry |  |
| chacha20 | 0.10.2 | 0.10.2 | registry |  |
| chrono | 0.4.45 | 0.4.46 | registry | newer stable published |
| clap | 4.6.10 | 4.6.10 | registry |  |
| clap_builder | 4.6.10 | 4.6.10 | registry |  |
| clap_derive | 4.6.9 | 4.6.9 | registry |  |
| clap_lex | 1.1.2 | 1.1.2 | registry |  |
| cmake | 0.1.58 | 0.1.58 | registry |  |
| cmov | 0.5.4 | 0.5.4 | registry |  |
| colorchoice | 1.0.5 | 1.0.6 | registry | newer stable published |
| colored | 3.1.1 | 3.1.1 | registry |  |
| combine | 4.6.9 | 4.6.10 | registry | newer stable published |
| compression-codecs | 0.4.38 | 0.4.49 | registry | newer stable published |
| compression-core | 0.4.32 | 0.4.34 | registry | newer stable published |
| const-oid | 0.10.3 | 0.10.3 | registry |  |
| cookie | 0.18.2 | 0.18.4 | registry | newer stable published |
| core-foundation | 0.9.4 | 0.10.1 | registry | newer stable published |
| core-foundation | 0.10.1 | 0.10.1 | registry |  |
| core-foundation-sys | 0.8.7 | 0.8.7 | registry |  |
| core_detect | 1.0.0 | 1.0.0 | registry |  |
| cpufeatures | 0.2.17 | 0.3.2 | registry | newer stable published |
| cpufeatures | 0.3.1 | 0.3.2 | registry | newer stable published |
| crc32fast | 1.5.0 | 1.5.6 | registry | newer stable published |
| crypto-common | 0.2.2 | 0.2.2 | registry |  |
| ctor | 1.0.14 | 1.0.15 | registry | newer stable published |
| ctutils | 0.4.8 | 0.4.9 | registry | newer stable published |
| darling | 0.20.11 | 0.24.1 | registry | newer stable published |
| darling | 0.23.0 | 0.24.1 | registry | newer stable published |
| darling_core | 0.20.11 | 0.24.1 | registry | newer stable published |
| darling_core | 0.23.0 | 0.24.1 | registry | newer stable published |
| darling_macro | 0.20.11 | 0.24.1 | registry | newer stable published |
| darling_macro | 0.23.0 | 0.24.1 | registry | newer stable published |
| data-encoding | 2.11.1 | 2.11.1 | registry |  |
| deranged | 0.5.9 | 0.5.9 | registry |  |
| derive_builder | 0.20.2 | 0.20.2 | registry |  |
| derive_builder_core | 0.20.2 | 0.20.2 | registry |  |
| derive_builder_macro | 0.20.2 | 0.20.2 | registry |  |
| digest | 0.9.0 | 0.11.3 | registry | newer stable published |
| digest | 0.11.3 | 0.11.3 | registry |  |
| displaydoc | 0.2.7 | 0.2.7 | registry |  |
| downcast-rs | 1.2.1 | 2.0.2 | registry | newer stable published |
| dunce | 1.0.5 | 1.0.5 | registry |  |
| edgezero-adapter | 0.1.0 | not registry-owned | SDK Git |  |
| edgezero-adapter-axum | 0.1.0 | not registry-owned | SDK Git |  |
| edgezero-adapter-cloudflare | 0.1.0 | not registry-owned | SDK Git |  |
| edgezero-adapter-fastly | 0.1.0 | not registry-owned | SDK Git |  |
| edgezero-adapter-spin | 0.1.0 | not registry-owned | SDK Git |  |
| edgezero-cli | 0.1.0 | not registry-owned | SDK Git |  |
| edgezero-core | 0.1.0 | not registry-owned | SDK Git |  |
| edgezero-macros | 0.1.0 | not registry-owned | SDK Git |  |
| edgezero-store-aws | 0.1.0 | not registry-owned | SDK Git |  |
| edgezero-store-celld | 0.1.0 | not registry-owned | SDK Git |  |
| either | 1.19.0 | 1.19.0 | registry |  |
| elsa | 1.11.2 | 1.11.2 | registry |  |
| email_address | 0.2.10 | 0.3.0 | registry | newer stable published |
| encoding_rs | 0.8.44 | 0.8.44 | registry |  |
| equivalent | 1.0.3 | 1.0.3 | registry |  |
| errno | 0.3.15 | 0.3.15 | registry |  |
| fallible-iterator | 0.3.0 | 0.3.0 | registry |  |
| fallible-streaming-iterator | 0.1.9 | 0.1.9 | registry |  |
| fancy-regex | 0.20.2 | 0.21.0 | registry | newer stable published |
| fastly | 0.13.3 | 0.13.3 | registry |  |
| fastly-macros | 0.13.3 | 0.13.3 | registry |  |
| fastly-shared | 0.13.3 | 0.13.3 | registry |  |
| fastly-sys | 0.13.3 | 0.13.3 | registry |  |
| fastrand | 2.5.0 | 2.5.0 | registry |  |
| fdeflate | 0.3.7 | 0.3.7 | registry |  |
| fern | 0.7.1 | 0.7.1 | registry |  |
| filetime | 0.2.30 | 0.2.30 | registry |  |
| find-msvc-tools | 0.1.15 | 0.1.18 | registry | newer stable published |
| flate2 | 1.1.9 | 1.1.11 | registry | newer stable published |
| fluent-uri | 0.4.1 | 0.4.1 | registry |  |
| fnv | 1.0.7 | 1.0.7 | registry |  |
| foldhash | 0.2.0 | 0.2.0 | registry |  |
| foreign-types | 0.3.2 | 0.5.0 | registry | newer stable published |
| foreign-types-shared | 0.1.1 | 0.3.1 | registry | newer stable published |
| form_urlencoded | 1.2.3 | 1.2.3 | registry |  |
| fraction | 0.17.0 | 0.17.1 | registry | newer stable published |
| fs2 | 0.4.3 | 0.4.3 | registry |  |
| fs_extra | 1.3.0 | 1.3.0 | registry |  |
| futures | 0.3.34 | 0.3.34 | registry |  |
| futures-channel | 0.3.34 | 0.3.34 | registry |  |
| futures-core | 0.3.34 | 0.3.34 | registry |  |
| futures-executor | 0.3.34 | 0.3.34 | registry |  |
| futures-io | 0.3.34 | 0.3.34 | registry |  |
| futures-macro | 0.3.34 | 0.3.34 | registry |  |
| futures-sink | 0.3.34 | 0.3.34 | registry |  |
| futures-task | 0.3.34 | 0.3.34 | registry |  |
| futures-util | 0.3.34 | 0.3.34 | registry |  |
| generic-array | 0.14.9 | 1.4.5 | registry | newer stable published |
| getrandom | 0.2.17 | 0.4.4 | registry | newer stable published |
| getrandom | 0.3.4 | 0.4.4 | registry | newer stable published |
| getrandom | 0.4.3 | 0.4.4 | registry | newer stable published |
| gimli | 0.34.0 | 0.34.1 | registry | newer stable published |
| glob | 0.3.4 | 0.3.4 | registry |  |
| h2 | 0.4.20 | 0.4.21 | registry | newer stable published |
| handlebars | 6.4.4 | 6.4.4 | registry |  |
| hashbrown | 0.17.1 | 0.17.2 | registry | newer stable published |
| hashlink | 0.12.2 | 0.12.3 | registry | newer stable published |
| heck | 0.5.0 | 0.5.0 | registry |  |
| hex | 0.4.3 | 0.4.3 | registry |  |
| hmac | 0.13.0 | 0.13.0 | registry |  |
| http | 1.4.2 | 1.6.0 | registry | newer stable published |
| http-body | 1.1.0 | 1.1.0 | registry |  |
| http-body-util | 0.1.5 | 0.1.5 | registry |  |
| httparse | 1.10.1 | 1.10.1 | registry |  |
| httpdate | 1.0.3 | 1.0.4 | registry | newer stable published |
| hybrid-array | 0.4.15 | 0.4.16 | registry | newer stable published |
| hyper | 1.12.0 | 1.13.1 | registry | newer stable published |
| hyper-rustls | 0.27.10 | 0.27.11 | registry | newer stable published |
| hyper-tls | 0.6.0 | 0.6.0 | registry |  |
| hyper-util | 0.1.21 | 0.1.22 | registry | newer stable published |
| iana-time-zone | 0.1.65 | 0.1.65 | registry |  |
| iana-time-zone-haiku | 0.1.2 | 0.1.2 | registry |  |
| icu_collections | 2.4.0 | 2.4.0 | registry |  |
| icu_locale_core | 2.4.0 | 2.4.0 | registry |  |
| icu_normalizer | 2.4.0 | 2.4.0 | registry |  |
| icu_normalizer_data | 2.4.0 | 2.4.0 | registry |  |
| icu_properties | 2.4.0 | 2.4.0 | registry |  |
| icu_properties_data | 2.4.0 | 2.4.0 | registry |  |
| icu_provider | 2.4.0 | 2.4.0 | registry |  |
| id-arena | 2.3.0 | 2.3.0 | registry |  |
| ident_case | 1.0.1 | 1.0.1 | registry |  |
| idna | 1.1.0 | 1.1.0 | registry |  |
| idna_adapter | 1.2.2 | 1.2.2 | registry |  |
| indexmap | 2.14.2 | 2.15.0 | registry | newer stable published |
| ipnet | 2.12.2 | 2.12.3 | registry | newer stable published |
| ipnetwork | 0.21.1 | 0.21.1 | registry |  |
| is_terminal_polyfill | 1.70.2 | 1.70.2 | registry |  |
| itertools | 0.13.0 | 0.16.0 | registry | newer stable published |
| itoa | 1.0.19 | 1.0.19 | registry |  |
| jni | 0.22.4 | 0.22.5 | registry | newer stable published |
| jni-macros | 0.22.4 | 0.22.5 | registry | newer stable published |
| jni-sys | 0.4.1 | 0.4.1 | registry |  |
| jni-sys-macros | 0.4.1 | 0.4.1 | registry |  |
| jobserver | 0.1.35 | 0.1.36 | registry | newer stable published |
| js-sys | 0.3.107 | 0.3.107 | registry |  |
| jsonschema | 0.62.0 | 0.66.1 | registry | newer stable published |
| jsonschema-macros | 0.62.0 | 0.66.1 | registry | newer stable published |
| jsonschema-macros-core | 0.62.0 | 0.66.1 | vendored patch | newer stable published |
| jsonschema-regex | 0.62.0 | 0.66.1 | registry | newer stable published |
| jsonschema-value | 0.62.0 | 0.66.1 | registry | newer stable published |
| leb128fmt | 0.1.0 | 0.1.0 | registry |  |
| libc | 0.2.191 | 0.2.191 | registry |  |
| libsqlite3-sys | 0.38.2 | 0.41.0 | registry | newer stable published |
| link-section | 0.19.4 | 0.19.5 | registry | newer stable published |
| linktime-proc-macro | 0.2.3 | 0.2.3 | registry |  |
| linux-raw-sys | 0.12.1 | 0.12.1 | registry |  |
| litemap | 0.8.3 | 0.8.3 | registry |  |
| lock_api | 0.4.14 | 0.5.0 | registry | newer stable published |
| log | 0.4.35 | 0.4.35 | registry |  |
| log-fastly | 0.13.3 | 0.13.3 | registry |  |
| lru | 0.19.1 | 0.19.2 | registry | newer stable published |
| lru-slab | 0.1.3 | 0.1.3 | registry |  |
| matchit | 0.7.3 | 0.9.2 | registry | newer stable published |
| matchit | 0.8.4 | 0.9.2 | registry | newer stable published |
| matchit | 0.9.2 | 0.9.2 | registry |  |
| memchr | 2.8.3 | 2.8.4 | registry | newer stable published |
| micromap | 0.3.0 | 0.3.0 | registry |  |
| mime | 0.3.18 | 0.3.18 | registry |  |
| miniz_oxide | 0.8.9 | 0.9.1 | registry | newer stable published |
| mio | 1.2.5 | 1.2.6 | registry | newer stable published |
| multiversion_no_op | 1.0.0 | 1.0.0 | registry |  |
| native-tls | 0.2.18 | 0.2.18 | registry |  |
| num | 0.4.3 | 0.4.3 | registry |  |
| num-bigint | 0.4.8 | 0.5.1 | registry | newer stable published |
| num-cmp | 0.1.0 | 0.1.0 | registry |  |
| num-complex | 0.4.6 | 0.4.6 | registry |  |
| num-conv | 0.2.2 | 0.2.2 | registry |  |
| num-integer | 0.1.47 | 0.1.47 | registry |  |
| num-iter | 0.1.46 | 0.1.46 | registry |  |
| num-modular | 0.6.5 | 0.7.0 | registry | newer stable published |
| num-order | 1.2.0 | 1.2.0 | registry |  |
| num-rational | 0.4.2 | 0.4.2 | registry |  |
| num-traits | 0.2.19 | 0.2.19 | registry |  |
| num_threads | 0.1.8 | 0.1.8 | registry |  |
| object | 0.39.1 | 0.41.1 | registry | newer stable published |
| object | 0.41.0 | 0.41.1 | registry | newer stable published |
| once_cell | 1.21.4 | 1.21.4 | registry |  |
| once_cell_polyfill | 1.70.2 | 1.70.2 | registry |  |
| opaque-debug | 0.3.1 | 0.4.0 | registry | newer stable published |
| openssl | 0.10.82 | 0.10.82 | registry |  |
| openssl-macros | 0.1.1 | 0.1.2 | registry | newer stable published |
| openssl-probe | 0.2.2 | 0.2.2 | registry |  |
| openssl-sys | 0.9.118 | 0.9.118 | registry |  |
| outref | 0.5.2 | 0.5.2 | registry |  |
| parking_lot | 0.12.5 | 0.13.0 | registry | newer stable published |
| parking_lot_core | 0.9.12 | 0.10.0 | registry | newer stable published |
| percent-encoding | 2.3.2 | 2.3.2 | registry |  |
| pest | 2.9.6 | 2.9.7 | registry | newer stable published |
| pest_derive | 2.9.6 | 2.9.7 | registry | newer stable published |
| pest_generator | 2.9.6 | 2.9.7 | registry | newer stable published |
| pest_meta | 2.9.6 | 2.9.7 | registry | newer stable published |
| pest_stack_guard | 1.0.1 | 1.0.1 | registry |  |
| pin-project | 1.2.0 | 1.2.0 | registry |  |
| pin-project-internal | 1.2.0 | 1.2.0 | registry |  |
| pin-project-lite | 0.2.18 | 0.2.19 | registry | yanked locked version |
| pkg-config | 0.3.34 | 0.3.34 | registry |  |
| png | 0.18.1 | 0.18.1 | registry |  |
| potential_utf | 0.1.6 | 0.1.6 | registry |  |
| powerfmt | 0.2.1 | 0.2.1 | registry |  |
| prettyplease | 0.3.0 | 0.3.0 | registry |  |
| proc-macro-crate | 3.5.0 | 3.5.0 | registry |  |
| proc-macro-error-attr3 | 3.1.1 | 3.1.1 | registry |  |
| proc-macro-error3 | 3.1.1 | 3.1.1 | registry |  |
| proc-macro2 | 1.0.107 | 1.0.107 | registry |  |
| proptest | 1.12.0 | 1.12.0 | registry |  |
| psl | 2.1.260 | 2.1.280 | registry | newer stable published |
| psl-types | 2.0.11 | 2.0.11 | registry |  |
| psm | 0.1.32 | 0.1.32 | registry |  |
| pulldown-cmark | 0.13.6 | 0.13.6 | registry |  |
| quinn | 0.11.12 | 0.11.12 | registry |  |
| quinn-proto | 0.11.19 | 0.11.19 | registry |  |
| quinn-udp | 0.5.16 | 0.6.3 | registry | newer stable published |
| quote | 1.0.47 | 1.0.47 | registry |  |
| r-efi | 5.3.0 | 7.2.0 | registry | newer stable published |
| r-efi | 6.0.0 | 7.2.0 | registry | newer stable published |
| rand | 0.10.4 | 0.10.5 | registry | newer stable published |
| rand_core | 0.10.1 | 0.10.1 | registry |  |
| rand_pcg | 0.10.3 | 0.10.3 | registry |  |
| rand_xorshift | 0.5.0 | 0.5.0 | registry |  |
| redb | 4.6.0 | 5.0.1 | registry | newer stable published |
| redox_syscall | 0.5.18 | 0.10.0 | registry | newer stable published |
| ref-cast | 1.0.27 | 1.0.27 | registry |  |
| ref-cast-impl | 1.0.27 | 1.0.27 | registry |  |
| referencing | 0.62.0 | 0.66.1 | registry | newer stable published |
| regex | 1.13.2 | 1.13.2 | registry |  |
| regex-automata | 0.4.19 | 0.4.19 | vendored patch |  |
| regex-syntax | 0.8.12 | 0.8.12 | registry |  |
| reqwest | 0.12.28 | 0.13.5 | registry | newer stable published |
| reqwest | 0.13.4 | 0.13.5 | registry | newer stable published |
| ring | 0.17.14 | 0.17.14 | registry |  |
| rusqlite | 0.40.2 | 0.44.0 | registry | newer stable published |
| rustc-hash | 2.1.3 | 2.1.5 | registry | newer stable published |
| rustc_version | 0.4.1 | 0.4.1 | registry |  |
| rustix | 1.1.6 | 1.1.6 | registry |  |
| rustls | 0.23.46 | 0.23.49 | registry | newer stable published |
| rustls-native-certs | 0.8.5 | 0.8.5 | registry |  |
| rustls-pki-types | 1.16.0 | 1.16.0 | registry |  |
| rustls-platform-verifier | 0.7.1 | 0.7.1 | registry |  |
| rustls-platform-verifier-android | 0.2.0 | 0.2.0 | registry |  |
| rustls-webpki | 0.103.17 | 0.103.17 | registry |  |
| rustversion | 1.0.23 | 1.0.23 | registry |  |
| ryu | 1.0.23 | 1.0.23 | registry |  |
| same-file | 1.0.6 | 1.0.6 | registry |  |
| schannel | 0.1.30 | 0.1.31 | registry | newer stable published |
| scopeguard | 1.2.0 | 1.2.0 | registry |  |
| security-framework | 3.7.0 | 3.7.0 | registry |  |
| security-framework-sys | 2.17.0 | 2.17.0 | registry |  |
| semver | 1.0.28 | 1.0.28 | registry |  |
| serde | 1.0.229 | 1.0.230 | registry | yanked locked version |
| serde-wasm-bindgen | 0.6.5 | 0.6.5 | registry |  |
| serde_core | 1.0.229 | 1.0.230 | registry | yanked locked version |
| serde_derive | 1.0.229 | 1.0.230 | registry | yanked locked version |
| serde_json | 1.0.150 | 1.0.157 | registry | newer stable published |
| serde_path_to_error | 0.1.20 | 0.1.20 | registry |  |
| serde_repr | 0.1.21 | 0.1.21 | registry |  |
| serde_spanned | 1.1.3 | 1.1.3 | registry |  |
| serde_urlencoded | 0.7.1 | 0.7.1 | registry |  |
| serde_yaml_ng | 0.10.0 | 0.10.0 | registry |  |
| sha2 | 0.9.9 | 0.11.3 | registry | newer stable published |
| sha2 | 0.11.1 | 0.11.3 | registry | newer stable published |
| shlex | 2.0.1 | 2.0.1 | registry |  |
| signal-hook-registry | 1.4.8 | 1.4.9 | registry | newer stable published |
| simd-adler32 | 0.3.9 | 0.3.10 | registry | newer stable published |
| simd_cesu8 | 1.2.0 | 1.2.1 | registry | newer stable published |
| simdutf8 | 0.1.5 | 0.1.5 | registry |  |
| similar | 3.2.1 | 3.3.0 | registry | newer stable published |
| simple_logger | 5.2.0 | 5.2.0 | registry |  |
| slab | 0.4.12 | 0.4.12 | registry |  |
| smallvec | 1.16.6 | 1.16.6 | registry |  |
| socket2 | 0.6.5 | 0.6.7 | registry | newer stable published |
| spin-macro | 8.0.0 | 8.0.0 | registry |  |
| spin-sdk | 8.0.0 | 8.0.0 | registry |  |
| stable_deref_trait | 1.2.1 | 1.2.1 | registry |  |
| stacker | 0.1.25 | 0.1.25 | registry |  |
| strsim | 0.11.1 | 0.11.1 | registry |  |
| strum | 0.27.2 | 0.28.0 | registry | newer stable published |
| strum | 0.28.0 | 0.28.0 | registry |  |
| strum_macros | 0.27.2 | 0.28.0 | registry | newer stable published |
| strum_macros | 0.28.0 | 0.28.0 | registry |  |
| subtle | 2.6.1 | 2.6.1 | registry |  |
| syn | 1.0.109 | 3.0.10 | registry | newer stable published |
| syn | 2.0.119 | 3.0.10 | registry | newer stable published |
| syn | 3.0.10 | 3.0.10 | registry |  |
| sync_wrapper | 1.0.2 | 1.0.3 | registry | newer stable published |
| synstructure | 0.14.0 | 0.14.0 | registry |  |
| system-configuration | 0.7.0 | 0.8.0 | registry | newer stable published |
| system-configuration-sys | 0.6.0 | 0.6.0 | registry |  |
| tar | 0.4.46 | 0.4.47 | registry | newer stable published |
| target-tuple | 1.0.2 | 1.0.2 | registry |  |
| tempfile | 3.27.0 | 3.27.0 | registry |  |
| termcolor | 1.4.1 | 1.4.1 | registry |  |
| testing_logger | 0.1.1 | 0.1.1 | registry |  |
| thiserror | 1.0.69 | 2.0.21 | registry | newer stable published |
| thiserror | 2.0.21 | 2.0.21 | registry |  |
| thiserror-impl | 1.0.69 | 2.0.21 | registry | newer stable published |
| thiserror-impl | 2.0.21 | 2.0.21 | registry |  |
| time | 0.3.55 | 0.3.55 | registry |  |
| time-core | 0.1.9 | 0.1.9 | registry |  |
| time-macros | 0.2.32 | 0.2.32 | registry |  |
| tinystr | 0.8.5 | 0.8.5 | registry |  |
| tinyvec | 1.13.3 | 1.13.3 | registry |  |
| tokio | 1.54.1 | 1.54.2 | registry | newer stable published |
| tokio-macros | 2.7.2 | 2.7.2 | registry |  |
| tokio-native-tls | 0.3.1 | 0.3.1 | registry |  |
| tokio-rustls | 0.26.6 | 0.26.6 | registry |  |
| tokio-util | 0.7.20 | 0.7.20 | registry |  |
| toml | 1.2.2+spec-1.1.0 | 1.2.3+spec-1.1.0 | registry | newer stable published |
| toml_datetime | 1.1.3+spec-1.1.0 | 1.1.3+spec-1.1.0 | registry |  |
| toml_edit | 0.25.20+spec-1.1.0 | 0.25.22+spec-1.1.0 | registry | newer stable published |
| toml_parser | 1.1.6+spec-1.1.0 | 1.1.7+spec-1.1.0 | registry | newer stable published |
| toml_writer | 1.2.0+spec-1.1.0 | 1.2.0+spec-1.1.0 | registry |  |
| tower | 0.5.3 | 0.5.3 | registry |  |
| tower-http | 0.6.11 | 0.7.1 | registry | newer stable published |
| tower-layer | 0.3.3 | 0.3.3 | registry |  |
| tower-service | 0.3.3 | 0.3.3 | registry |  |
| tracing | 0.1.44 | 0.1.45 | registry | newer stable published |
| tracing-attributes | 0.1.31 | 0.1.32 | registry | newer stable published |
| tracing-core | 0.1.36 | 0.1.37 | registry | newer stable published |
| try-lock | 0.2.5 | 0.2.5 | registry |  |
| trybuild | 1.0.125 | 1.0.128 | registry | newer stable published |
| typenum | 1.20.1 | 1.20.1 | registry |  |
| ucd-trie | 0.1.8 | 0.1.8 | registry |  |
| unarray | 0.1.4 | 0.1.4 | registry |  |
| unicase | 2.10.0 | 2.10.0 | registry |  |
| unicode-case-mapping | 1.0.0 | 1.0.0 | registry |  |
| unicode-general-category | 1.1.0 | 1.1.0 | registry |  |
| unicode-ident | 1.0.27 | 1.0.27 | registry |  |
| unsafe-libyaml | 0.2.11 | 0.2.11 | registry |  |
| untrusted | 0.9.0 | 0.9.0 | registry |  |
| url | 2.5.9 | 2.5.9 | registry |  |
| utf8_iter | 1.1.0 | 1.1.0 | registry |  |
| utf8parse | 0.2.2 | 0.2.2 | registry |  |
| utf_types | 1.0.0 | 1.0.0 | registry |  |
| uuid-simd | 0.8.0 | 0.8.0 | registry |  |
| validator | 0.21.0 | 0.21.0 | registry |  |
| validator_derive | 0.20.1 | 0.20.1 | registry |  |
| vcpkg | 0.2.15 | 0.2.15 | registry |  |
| version_check | 0.9.5 | 0.9.5 | registry |  |
| vsimd | 0.8.0 | 0.8.0 | registry |  |
| walkdir | 2.5.1 | 3.1.1 | registry | newer stable published |
| want | 0.3.2 | 0.3.2 | registry |  |
| wasi | 0.11.1+wasi-snapshot-preview1 | 0.14.7+wasi-0.2.4 | registry | newer stable published |
| wasip2 | 1.0.4+wasi-0.2.12 | 2.0.2+wasi-0.2.12 | registry | newer stable published |
| wasip2 | 2.0.2+wasi-0.2.12 | 2.0.2+wasi-0.2.12 | registry |  |
| wasip3 | 0.10.0+wasi-0.3.2 | 0.12.0+wasi-0.3.2 | registry | newer stable published |
| wasm-bindgen | 0.2.130 | 0.2.130 | registry |  |
| wasm-bindgen-futures | 0.4.80 | 0.4.80 | registry |  |
| wasm-bindgen-macro | 0.2.130 | 0.2.130 | registry |  |
| wasm-bindgen-macro-support | 0.2.130 | 0.2.130 | registry |  |
| wasm-bindgen-shared | 0.2.130 | 0.2.130 | registry |  |
| wasm-encoder | 0.262.0 | 0.264.0 | registry | newer stable published |
| wasm-encoder | 0.263.0 | 0.264.0 | registry | newer stable published |
| wasm-metadata | 0.262.0 | 0.264.0 | registry | newer stable published |
| wasm-streams | 0.6.0 | 0.7.1 | registry | newer stable published |
| wasmparser | 0.262.0 | 0.264.0 | registry | newer stable published |
| wasmparser | 0.263.0 | 0.264.0 | registry | newer stable published |
| web-sys | 0.3.107 | 0.3.107 | registry |  |
| web-time | 1.1.0 | 1.1.0 | registry |  |
| webpki-root-certs | 1.0.12 | 1.0.12 | registry |  |
| winapi | 0.3.9 | 0.3.9 | registry |  |
| winapi-i686-pc-windows-gnu | 0.4.0 | 0.4.0 | registry |  |
| winapi-util | 0.1.11 | 0.1.11 | registry |  |
| winapi-x86_64-pc-windows-gnu | 0.4.0 | 0.4.0 | registry |  |
| windows-core | 0.62.2 | 0.101.0 | registry | newer stable published |
| windows-implement | 0.60.2 | 0.101.0 | registry | newer stable published |
| windows-interface | 0.59.3 | 0.101.0 | registry | newer stable published |
| windows-link | 0.2.1 | 0.101.0 | registry | newer stable published |
| windows-registry | 0.6.1 | 0.101.0 | registry | newer stable published |
| windows-result | 0.4.1 | 0.101.0 | registry | newer stable published |
| windows-strings | 0.5.1 | 0.101.0 | registry | newer stable published |
| windows-sys | 0.52.0 | 0.101.0 | registry | newer stable published |
| windows-sys | 0.61.2 | 0.101.0 | registry | newer stable published |
| windows-targets | 0.52.6 | 0.53.5 | registry | newer stable published |
| windows_aarch64_gnullvm | 0.52.6 | 0.53.1 | registry | newer stable published |
| windows_aarch64_msvc | 0.52.6 | 0.53.1 | registry | newer stable published |
| windows_i686_gnu | 0.52.6 | 0.53.1 | registry | newer stable published |
| windows_i686_gnullvm | 0.52.6 | 0.53.1 | registry | newer stable published |
| windows_i686_msvc | 0.52.6 | 0.53.1 | registry | newer stable published |
| windows_x86_64_gnu | 0.52.6 | 0.53.1 | registry | newer stable published |
| windows_x86_64_gnullvm | 0.52.6 | 0.53.1 | registry | newer stable published |
| windows_x86_64_msvc | 0.52.6 | 0.53.1 | registry | newer stable published |
| winnow | 1.0.5 | 1.0.5 | registry |  |
| wit-bindgen | 0.57.1 | 0.64.1 | registry | newer stable published |
| wit-bindgen | 0.63.0 | 0.64.1 | registry | newer stable published |
| wit-bindgen | 0.64.1 | 0.64.1 | registry |  |
| wit-bindgen-core | 0.63.0 | 0.64.1 | registry | newer stable published |
| wit-bindgen-rust | 0.63.0 | 0.64.1 | registry | newer stable published |
| wit-bindgen-rust-macro | 0.63.0 | 0.64.1 | registry | newer stable published |
| wit-component | 0.262.0 | 0.264.0 | registry | newer stable published |
| wit-parser | 0.262.0 | 0.264.0 | registry | newer stable published |
| worker | 0.8.5 | 0.9.0 | registry | newer stable published |
| worker-macros | 0.8.7 | 0.9.0 | registry | newer stable published |
| worker-sys | 0.8.7 | 0.9.0 | registry | newer stable published |
| writeable | 0.6.4 | 0.6.4 | registry |  |
| yaml-rust2 | 0.13.2 | 0.13.2 | registry |  |
| yoke | 0.8.4 | 0.8.4 | registry |  |
| yoke-derive | 0.8.4 | 0.8.4 | registry |  |
| zerocopy | 0.8.64 | 0.8.66 | registry | newer stable published |
| zerocopy-derive | 0.8.64 | 0.8.66 | registry | newer stable published |
| zerofrom | 0.1.8 | 0.1.8 | registry |  |
| zerofrom-derive | 0.1.8 | 0.1.8 | registry |  |
| zeroize | 1.9.2 | 1.9.2 | registry |  |
| zerotrie | 0.2.5 | 0.2.5 | registry |  |
| zerovec | 0.11.9 | 0.11.9 | registry |  |
| zerovec-derive | 0.11.7 | 0.11.7 | registry |  |
| zmij | 1.0.23 | 1.0.23 | registry |  |

## Verification boundary

All baseline registry lookups completed without unresolved fetch/classification errors. No Cargo resolution, build, product test, guest execution, provider packaging, target fit or deployment was performed for this inventory. The future implementation must re-query stable availability before its release cutoff, retain an explicit constraints report and validate actual selected feature graphs.
