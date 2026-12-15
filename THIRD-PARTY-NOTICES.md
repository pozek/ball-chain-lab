# Third-party notices and release review

Ball Chain Lab's original code and documentation are licensed under MIT (see LICENSE). Third-party materials retain their own licenses.

## SolidCraft plugin interface

The build script downloads the `craft:plugin@0.2.0` WIT interface from SolidCraft v0.64.0. That upstream tag provides MIT and Apache 2.0 license texts. The upstream MIT notice is preserved in [LICENSE-SOLIDCRAFT-MIT](LICENSE-SOLIDCRAFT-MIT).

- Interface: https://github.com/tangency-labs/solidcraft/blob/v0.64.0/crates/craft-plugin/wit/plugin.wit
- License: https://github.com/tangency-labs/solidcraft/blob/v0.64.0/LICENSE-MIT
- SolidCraft's branding and artwork have separate terms: https://github.com/tangency-labs/solidcraft/blob/main/LICENSE-BRAND

Ball Chain Lab is an independent plugin. No affiliation or endorsement is implied. Do not copy SolidCraft branding or interface artwork into the plugin without the necessary permission.

## Rust dependencies

The resolved v0.5.0 Cargo dependency inventory is recorded in [licenses/RUST-DEPENDENCIES.json](licenses/RUST-DEPENDENCIES.json). The repository includes Cargo.lock and preserves all 75 license and notice files collected from the 33 external packages in the local Cargo registry. The original collected files are under `licenses/rust/`, with package name and version in each directory. This is a conservative inventory including build-time dependencies; it does not assert that every listed package is linked into the final WASM. Alternative license texts are preserved, not re-licensed. For `unicode-ident`, retain the Unicode license in addition to the applicable MIT/Apache license. For `foldhash`, retain the Zlib notice.

See [licenses/README.md](licenses/README.md) for scope, verification and limitations. The installable archive includes the project license, the SolidCraft MIT notice, this file and the collected Rust licenses.

## Project asset provenance

The original HTML calculator, plugin icons, chain illustrations,
technical diagrams and illustrated user guide were developed
for Ball Chain Lab with AI assistance, under the maintainer's
direction.

Manufacturer catalogs were consulted as technical references
for nominal chain dimensions and engineering information.
No manufacturer photographs or catalog illustrations were
intentionally reproduced, as confirmed by the maintainer
on 2026-12-15.

Historical technical references:

- Uni-Soleil: Ball Chain Range
- Benthin: Roller Blind Components, page 29
- Tsubaki: Sprocket engineering reference

Manufacturer names identify technical reference sources only.
No affiliation or endorsement is implied.

## Before public distribution

- Verify upstream interface notice and any additional applicable notices in dependency source files or documentation, and review the tools used to generate the final component where applicable.
- Review historical calculator sources, catalog references, icons, and illustrations for third-party provenance and any required attribution.
- Review repository history and private historical release assets for sensitive information.
- Verify the updated archive installs in SolidCraft and rerun all host fixtures before tagging a release.

Historical binary releases remain in the private development archive. The initial public preview is distributed from the anonymized source repository. Further dependency notice review and physical validation remain ongoing.
