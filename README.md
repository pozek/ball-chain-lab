<p align="center"><img src="docs/media/banner.svg" width="100%" alt="Ball Chain Lab — parametric ball-chain sprocket generator for SolidCraft CAD"></p>

# Ball Chain Lab

**Parametric ball-chain sprocket generator for SolidCraft CAD.**

<p align="center">
  <a href="https://github.com/pozek/ball-chain-lab/releases/latest"><img src="https://img.shields.io/badge/Download-Plugin-21883e?style=for-the-badge" alt="Download plugin"></a>
  <a href="https://pozek.github.io/ball-chain-lab/"><img src="https://img.shields.io/badge/User-Guide-326a91?style=for-the-badge" alt="Online user guide"></a>
  <a href="https://github.com/pozek/ball-chain-lab/issues"><img src="https://img.shields.io/badge/Feedback-Issues-617384?style=for-the-badge" alt="Feedback and issues"></a>
</p>


![Version](https://img.shields.io/badge/version-v0.5.2-blue) ![SolidCraft](https://img.shields.io/badge/SolidCraft-0.65.0%2B-415a77) ![Rust](https://img.shields.io/badge/Rust-WASM-b7410e) ![Host fixtures](https://img.shields.io/badge/v0.5.2-55%2F55%20passed-2e8658)

Design a sprocket around the chain you actually have and the space available. Ball Chain Lab translates bead size, pitch, clearance and mechanical fit into native, editable CAD geometry. It is an independent plugin, not an official SolidCraft product.

<p align="center"><img src="ball-chain-lab/images/help-diameters.png" width="390" alt="Pitch, wheel and guide-envelope diameters"><img src="ball-chain-lab/images/help-hub.png" width="390" alt="Hub and shaft geometry"></p>

## Features

- Textile-cord geometry for the 4.5 × 12 mm preset and measured custom textile chains.

- Standard chain presets and custom bead dimensions; live diameter and pocket-count recommendations.
- Spherical pockets, connecting cord groove, circular feature pattern and native timeline grouping.
- Configurable wheel width, round or D-flat bore, optional hub and radial set-screw pilot (unthreaded).
- Saved per-wheel configuration, native dimension parameters, in-place editing and separate design variants.
- Motor step and chain travel estimates, dimensional checks and an illustrated offline guide.
- **Combined mechanical editing:** combined hub, bore and pilot changes; protected edits of earlier independent Ball Chain Lab wheels.

- **Validated in v0.4.3:** in-place structural edits after fixed single-wheel rotations, translations and successive rigid transforms. Native Move definitions are preserved; tilted wheels are measured in local coordinates and checked against the world placement. Copies, referenced and expression-driven moves remain protected.

## Quick start

1. Install SolidCraft and the **compiled** plugin archive from [GitHub Releases](https://github.com/pozek/ball-chain-lab/releases). Do not install GitHub's automatic source ZIP.
2. Open **Create Wheel**, choose a chain and target diameter or available space, then configure the mechanical fit.
3. Review the recommended wheel and preview. Apply to generate native CAD geometry.
4. Select a generated wheel and open **Edit Wheel** to change its saved configuration, or choose **Create separate variant** to preserve the original.

In-app **Ball Chain Help** offers illustrated choices and live explanations. For full-size zoomable diagrams, extract `User-Guide.html` from the installable ZIP or download it as a separate asset from the matching [GitHub Release](https://github.com/pozek/ball-chain-lab/releases) when available. Open it locally in your browser. The [illustrated online guide](https://pozek.github.io/ball-chain-lab/) is also available through GitHub Pages.

## Compatibility and status

| Version | Minimum SolidCraft | Validation |
| --- | --- | --- |
| v0.3.3–v0.3.5 | 0.65.0 | 22, 26 and 31 host fixtures passed respectively on the developer's Mac; manual checks reported OK |
| v0.5.2 | 0.65.0 | 55/55 host fixtures passed; physical fit reported for reference textile wheels with 8 and 10 pockets |
| v0.5.1 | 0.65.0 | Public preview; 51/51 host fixtures passed, GUI accepted, three STL configurations checked; physical testing pending |
| v0.5.0 | 0.65.0 | 51/51 host fixtures passed; packaging and GUI smoke check reported OK; physical validation pending |
| v0.4.3 | 0.65.0 | 49/49 host fixtures passed; GUI acceptance reported OK (2026-12-15) |
| v0.4.2 | 0.65.0 | 45/45 host fixtures passed; translated-wheel GUI case validated |
| v0.4.1 | 0.65.0 | 44/44 CLI fixtures passed; GUI exposed unrelated Move rejection |
| v0.4.0 | 0.65.0 | 40/40 host fixtures passed on the developer's Mac with CLI 0.65.0; GUI acceptance pending |

Earlier v0.3.0–v0.3.2 manifests require 0.64.0. Later hosts are not automatically certified. Wheels created before v0.3.0 do not contain editable metadata and must be recreated to use Edit Wheel.

## Build from source

Prerequisites: SolidCraft CLI 0.65.0 (for v0.5.2), Rust via rustup, `wasm-tools`, `curl` and `zip`.

```sh
cargo install --locked wasm-tools
rustup target add wasm32-unknown-unknown
```

From the repository root, confirm `solidcraft-cli --version`, then run:

```sh
bash build.sh
```

The script fetches the pinned SolidCraft v0.64.0 `craft:plugin@0.2.0` WIT contract, builds and validates the WASM component and, when SolidCraft CLI is installed, runs the host fixtures. The output is `dist/ball-chain-lab-0.5.2.zip` plus the standalone guide. **A build without the CLI is not a validated release.** Require 55 passed / 0 failed / 0 skipped for v0.5.2, followed by the GUI acceptance plan.

## Documentation

- [Changelog](CHANGELOG.md) · [Roadmap](ROADMAP.md) · [Contributing](CONTRIBUTING.md)
- [Acceptance tests](TEST-PLAN.md) · [Implementation notes](docs/IMPLEMENTATION-v0.4.0.md)
- [Illustrated guide source](ball-chain-lab/User-Guide.html) · [Example input](example-4.5x6-N16.json)
- [Release process](docs/RELEASING.md) · [Historical import and validation](docs/HISTORY.md)

## Limitations

Oval beads are currently sizing-only. Threads, fasteners and guide housings are not modeled. Unknown downstream CAD features, missing or interleaved feature history and incompatible structural edits are deliberately rejected. Use a copy for experiments. Three exported STL configurations passed topology and dimensional checks. Physical fit was reported for two reference textile wheels; other configurations and durability remain to be validated. A successful CAD operation does not certify chain retention, strength or printability. Test the real chain and keep blind cords away from children.

## License

The original Ball Chain Lab code and documentation are available under the [MIT License](LICENSE), copyright (c) 2026 Marius Rus. Third-party materials retain their respective licenses; see [Third-party notices](THIRD-PARTY-NOTICES.md). The public repository contains an anonymized development history. Physical validation is ongoing.
