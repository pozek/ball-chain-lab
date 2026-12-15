# Third-party notices and release review

Ball Chain Lab's original code and documentation are licensed under MIT (see LICENSE). Third-party materials retain their own licenses. This file is a preliminary inventory, not a complete dependency or asset audit.

## SolidCraft plugin interface

The build script downloads the `craft:plugin@0.2.0` WIT interface from SolidCraft v0.64.0. That upstream tag provides MIT and Apache 2.0 license texts. The upstream MIT notice is preserved in [LICENSE-SOLIDCRAFT-MIT](LICENSE-SOLIDCRAFT-MIT).

- Interface: https://github.com/tangency-labs/solidcraft/blob/v0.64.0/crates/craft-plugin/wit/plugin.wit
- License: https://github.com/tangency-labs/solidcraft/blob/v0.64.0/LICENSE-MIT
- SolidCraft's branding and artwork have separate terms: https://github.com/tangency-labs/solidcraft/blob/main/LICENSE-BRAND

Ball Chain Lab is an independent plugin. No affiliation or endorsement is implied. Do not copy SolidCraft branding or interface artwork into the plugin without the necessary permission.

## Rust dependencies

- wit-bindgen (pinned to 0.64.1): https://github.com/bytecodealliance/wit-bindgen
- serde_json (1.x): https://github.com/serde-rs/json — MIT or Apache 2.0.

## Before public distribution

- Resolve the exact Cargo dependency graph for each released binary and retain applicable copyright notices and license texts, including for generated bindings where required.
- Review historical calculator sources, catalog references, icons, and illustrations for third-party provenance and any required attribution.
- Include the project license and applicable third-party notices/license texts in installable ZIPs and verify their contents before public distribution.
- Historical tags and existing private release artifacts have not been changed by the adoption of the project license.

Keep the repository private until these checks are complete.
