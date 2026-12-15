# Release process

Use the matching SolidCraft CLI and application version. Build in a clean checkout of the tag, require all fixtures to pass, and complete the GUI acceptance plan. Confirm the archive contains plugin.json, plugin.wasm, icons, images, the guide, LICENSE, LICENSE-SOLIDCRAFT-MIT, THIRD-PARTY-NOTICES.md and licenses/. Verify the license SHA-256 manifest. Record validation results in the release notes; mark development versions as prereleases. Never upload an unvalidated binary as a validated release.

Attach `dist/ball-chain-lab-VERSION.zip`, `dist/User-Guide.html` and a SHA-256 checksum file to the GitHub Release. GitHub generates source archives automatically; the installable ZIP is a separate asset. For earlier tagged versions, use the compiled artifact from that exact version or rebuild and validate it. Do not relabel a binary from another tag. Keep the version in Cargo.toml, Cargo.lock, plugin.json and build.sh synchronized for future releases.

Use GitHub Releases for installable archives, not the Git source tree. No automated host CI is configured yet: its availability and licensing must be verified before adding it.

See [documentation publishing](PUBLISHING-GUIDE.md) for standalone guide access and optional Pages deployment after public approval.
