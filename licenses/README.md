# Rust dependency license inventory — Ball Chain Lab v0.5.0

Source: local Cargo registry license collection supplied by the maintainer, checked against Cargo.lock on 2026-12-15. Target: `wasm32-unknown-unknown`.

- 33 external packages; 34 packages including Ball Chain Lab.
- 75 collected original license and notice files; no package has an empty list in the supplied inventory.
- Every external package in Cargo.lock has a registry source and a checksum.
- No package/version discrepancies between the supplied inventory and Cargo.lock.
- Original v0.5.0 Cargo.lock SHA-256: `4323ebc1fc2180e621953921c06c2e41e76b9afbd9673d085ebee2bde44ea472`.

v0.5.1 changes only the root package version in Cargo.lock; the external dependency entries and collected license files are unchanged. Recheck with `cargo metadata --locked` before release.

`RUST-DEPENDENCIES.json` preserves the supplied Cargo metadata inventory. `SHA256SUMS.txt` records the SHA-256 of every collected license file relative to the repository root. Files under `rust/` retain their exact original bytes.

Declared terms are primarily MIT/Apache-2.0, including LLVM exception alternatives. Foldhash is Zlib; memchr offers Unlicense or MIT; unicode-ident additionally requires Unicode-3.0. All supplied alternative terms are retained. The historical `MIT/Apache-2.0` notation in id-arena is preserved as supplied.

Scope limitation: collection covers root-level license/copyright/notice files and any declared license_file in the supplied archive. It is not a full scan of dependency source headers, embedded assets, toolchain output, historical source archives or repository history, and does not establish exact final-binary linkage. The lockfile improves dependency repeatability but does not pin the whole toolchain. Public distribution remains pending the outstanding checks in THIRD-PARTY-NOTICES.md.
