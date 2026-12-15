# Ball Chain Lab 0.3.2 — SolidCraft 0.64.0

Development release. Requires compilation and SolidCraft host validation before installation.

## Build and install
Run `source "$HOME/.cargo/env" && bash build.sh`. Install `dist/ball-chain-lab-0.3.2.zip` only after host tests pass. Open `dist/User-Guide.html` in a browser for full-size zoomable diagrams. All plugin text and documentation are in English.

## Workflow
- **Create Wheel:** sizing, live recommendations, candidate selection, mechanical options and native preview.
- **Edit Wheel:** select one wheel created with 0.3.0 or later, reopen its saved configuration, then Apply. Native dimension parameters and a circular feature pattern are rebuilt in place. The command checks owned feature identities, body existence and downstream failures. The host transaction is intended to provide atomic undo/redo.
- **Last Settings:** reopen the last configuration from the application's per-plugin settings. Not part of document undo history.
- **Ball Chain Help:** concise native reference; full illustrated offline guide remains external.

## CAD changes
A single seed pocket and circular pattern replace individual pocket cuts. Namespaced native parameters drive the blank, bore, pocket position and count, groove, hub, and optional D-flat and unthreaded radial pilot. Generation checks timeline folder membership before reporting success. Collapse expanded folders manually.

## Current limitations
- Previous versions' wheels lack metadata. Recreate them to use Edit Wheel; originals remain unchanged.
- In Edit Wheel, choose Create separate variant to change bore profile or enable/disable the hub or pilot. In-place topology changes remain blocked; the original is preserved. Prefer Edit Wheel to manual parameter/feature changes to avoid stale saved inputs. Renaming or deleting the recorded body/features can prevent editing.
- Oval beads are calculation-only; no modeled threads or fastener. The guide envelope is a clearance estimate, not a modeled housing.
- Native forms remain the UI; there is no custom wide docked panel or interactive table. Native Help's null result rendering is host-dependent. Full-size images use the external guide.
- Geometry checks are not a mechanical strength, torque or chain retention certification. Test the actual printed part and keep blind cords away from children.

## Validation
Run all included host test fixtures, then follow TEST-PLAN.md. Source checks are not proof of compilation, successful native expressions, pattern regeneration or GUI behavior.

## UI fix introduced in 0.3.1
Advanced fit, guide, motor and output settings are accessible as native collapsible sections in both Create Wheel and Edit Wheel. The redundant Show advanced settings checkbox was removed. Older saved configurations are cleaned on opening; CAD geometry, metadata format and validation rules remain unchanged. The live size hint is shorter; alternative sizes are still available in Wheel option and in the calculation report.

## Edit workflow in 0.3.2
The Edit Wheel form opens in Existing wheel mode. Choose Create separate variant to apply the current inputs as a new independent wheel. A read-only hint attempts to identify structural differences from the stored configuration. The submit command validates the original record and features before either path. No automatic replacement or deletion is performed.
