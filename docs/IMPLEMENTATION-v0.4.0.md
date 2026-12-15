# Ball Chain Lab 0.4.0 — SolidCraft 0.65.0

Development release. Source package; compile and run host fixtures before installing. The native forms, documentation and messages are in English.

## Build and installation

Run `source "$HOME/.cargo/env" && bash build.sh` with SolidCraft CLI 0.65.0. The build downloads the previously validated, pinned craft:plugin@0.2.0 WIT contract from v0.64.0, compiles Rust to WASM, validates the component, runs plugin check and all 40 host test cases, then creates `dist/ball-chain-lab-0.4.0.zip`. Open `dist/User-Guide.html` in a browser for the full-size zoomable diagrams. Keep your previous plugin archive and a copy of each design.

## Workflow

- **Create Wheel:** select chain, available space, mechanical fit, optional hub and radial pilot; inspect preview and generate the native parametric wheel. The default 4.5 x 6 mm chain is spherical.
- **Edit Wheel:** select a wheel created in 0.3.0 or later and reopen its stored configuration. Existing wheel is the default. Change dimensions and compatible structural options in one Apply. Create separate variant generates a new body without deleting the original.
- **Last Settings:** reopen last-used inputs. This application preference is not part of document undo/redo.
- **Ball Chain Help:** concise native topics; the illustrated offline HTML guide remains external.

## Combined in-place edits (new in 0.4.0)

- Change hub extension, Round/D-flat bore and radial pilot in the same form. A pilot still requires a sufficiently tall hub and valid wall thickness.
- The update temporarily suppresses an active pilot and bore correction when structural options change. It sets native parameters once, then creates or reactivates the hub, bore correction and pilot in dependency order. A disabled feature is retained for reuse. The native blank and original bore features are not replaced or deleted.
- A new hub is an annular revolve Join, inserted before any recorded bore correction or pilot. For a wheel originally created with a D-flat bore, an additional native segment Join extends the flat material through the hub. A round override, when requested, cuts after that segment. Original cylindrical hubs and the existing 0.3.x correction features are recognized. An active pilot is always cut after the hub and bore correction.
- The selected wheel must have a contiguous recorded history with the marker at the end. Structural changes may precede later complete, independently recorded Ball Chain Lab wheel groups. The plugin checks feature IDs and folder membership, preserves the order/state of unrelated features, and compares each later wheel's closed-solid volume and bounding box before and after the edit. Unknown downstream features, missing or interleaved histories and incompatible option ordering are refused. This is not a general-purpose dependency migration for arbitrary CAD designs.
- Structural updates check the selected body is closed and its axial height matches width + extension. Body name set and original feature IDs must remain unchanged. The native plugin edit transaction is relied on for undo/redo and rollback; test these in the GUI. A body name check is not a persistent native body-ID audit.
- Existing saved wheel metadata format remains 1. No migration or destructive replacement is performed. Compatibility with earlier wheels is intended; test with copies. Wheels from before 0.3.0 lack metadata and must be recreated to use Edit Wheel. Manual feature renaming, deletion or incompatible reordering can prevent editing.

## Regression cases

The original 31 fixtures are retained. Nine new cases cover simultaneous addition and removal from both original bore profiles, insertion before a stored bore correction, earlier-wheel insertion, the native D-shaped appended hub, and refusal of unmanaged downstream history. The combined tests compare edited closed-solid volume and bounds to a freshly generated reference, check original feature IDs and saved inputs, and exercise roundtrip reuse. Two bodies are intentionally created in these fixtures (the selected wheel and its independent reference); the edit must not add another. Source checks are not proof that the host passes these tests.

## Known limitations

- Oval beads remain sizing-only. No modeled thread, fastener or guide housing. The guide envelope is a clearance estimate.
- Native forms remain the interface. Full-size help diagrams open in the offline HTML guide. No custom wide docked panel.
- Previously reported display tessellation warnings are not fixed here. Closed-solid and measurement checks do not certify STL export quality, mechanical strength, torque or chain retention. Inspect mesh export and test with the real chain. Keep blind cords away from children.
- Unknown downstream CAD features remain protected; choose Create separate variant or work on a copy. No arbitrary geometry replacement.

## Validation

On 2026-12-15, a developer-reported macOS build from main completed Rust/WASM compilation and plugin validation with SolidCraft CLI 0.65.0: 40 passed, 0 failed, 0 skipped. The release archive was generated. Follow TEST-PLAN.md for remaining GUI acceptance, including legacy files, rollback, undo/redo, persistence and mesh export. This is a local host result, not a CI run.
