# Ball Chain Lab 0.3.5 — SolidCraft 0.65.0

Development release. Requires compilation and SolidCraft host validation before installation.

## Build and install
Run `source "$HOME/.cargo/env" && bash build.sh`. Install `dist/ball-chain-lab-0.3.5.zip` only after host tests pass. Open `dist/User-Guide.html` in a browser for full-size zoomable diagrams. All plugin text and documentation are in English.

## Workflow
- **Create Wheel:** sizing, live recommendations, candidate selection, mechanical options and native preview.
- **Edit Wheel:** select one wheel created with 0.3.0 or later, reopen its saved configuration, then Apply. Native dimension parameters and a circular feature pattern are rebuilt in place. The command checks owned feature identities, body existence and downstream failures. The host transaction is intended to provide atomic undo/redo.
- **Last Settings:** reopen the last configuration from the application's per-plugin settings. Not part of document undo history.
- **Ball Chain Help:** concise native reference; full illustrated offline guide remains external.

## CAD changes
A single seed pocket and circular pattern replace individual pocket cuts. Namespaced native parameters drive the blank, bore, pocket position and count, groove, hub, and optional D-flat and unthreaded radial pilot. Generation checks timeline folder membership before reporting success. Collapse expanded folders manually.

## Current limitations
- Previous versions' wheels lack metadata. Recreate them to use Edit Wheel; originals remain unchanged.
- In Edit Wheel, in-place hub toggling is experimental and limited to round bores without a radial pilot on the last uninterrupted wheel group, with history at the end. Radial pilots can also be toggled on existing hubs in a separate edit, with either bore profile. Bore profile changes are supported experimentally in a separate edit on the last wheel group. Once a bore correction exists, enabling/disabling the hub still requires Create separate variant; other unsupported combinations also preserve the original. Prefer Edit Wheel to manual parameter/feature changes to avoid stale saved inputs. Renaming or deleting the recorded body/features can prevent editing.
- Oval beads are calculation-only; no modeled threads or fastener. The guide envelope is a clearance estimate, not a modeled housing.
- Native forms remain the UI; there is no custom wide docked panel or interactive table. Native Help's null result rendering is host-dependent. Full-size images use the external guide.
- Geometry checks are not a mechanical strength, torque or chain retention certification. Test the actual printed part and keep blind cords away from children.

## Validation
Run all included host test fixtures, then follow TEST-PLAN.md. Source checks are not proof of compilation, successful native expressions, pattern regeneration or GUI behavior.

## UI fix introduced in 0.3.1
Advanced fit, guide, motor and output settings are accessible as native collapsible sections in both Create Wheel and Edit Wheel. The redundant Show advanced settings checkbox was removed. Older saved configurations are cleaned on opening; CAD geometry, metadata format and validation rules remain unchanged. The live size hint is shorter; alternative sizes are still available in Wheel option and in the calculation report.

## Edit workflow in 0.3.2
The Edit Wheel form opens in Existing wheel mode. Choose Create separate variant to apply the current inputs as a new independent wheel. A read-only hint attempts to identify structural differences from the stored configuration. The submit command validates the original record and features before either path. No automatic replacement or deletion is performed.

## Targeted hub update in 0.3.3 (experimental)
- On a supported wheel, 0 to positive adds an annular native revolve Join to the same body, after the existing wheel features. The original bore and blank are not replaced. The hub profile overlaps the top of the wheel by 0.1 mm.
- Positive to zero suppresses the recorded hub feature(s), rather than deleting them. Re-enabling restores the same feature IDs. Existing cylindrical hubs from 0.3.0–0.3.2 are recognized.
- A structural hub change is refused if the history marker is not at the end or any foreign feature follows the start of the wheel group. D-flat and pilot structural toggles remain blocked.
- The update overlays submitted fields onto the stored inputs to retain omitted conditional values. The form attempts to display saved and requested hub heights.
- A hidden CLI regression entry runs only in an empty scratch design and checks native generation, 35→45 mm resize, hub enable/disable, body count, original feature IDs, stored settings and measured outside diameter and axial height. There are two fixtures: a wheel initially without a hub and a wheel initially with a hub.
- Source only, not host-validated by the author. Run build.sh with SolidCraft 0.65.0 CLI; all 22 tests must pass before trying the new version on a copy of a design. The existing WIT ABI is kept pinned to the previously working 0.64.0 contract. The display tessellation warnings reported with 0.65.0 are separate and have not been fixed here.

## Targeted pilot update in 0.3.4 (experimental)
- On the last uninterrupted wheel group, enable or disable the unthreaded radial pilot on an existing valid hub, with a round or D-flat bore. The hub and bore profile must already exist and the hub must remain enabled during the pilot toggle.
- New pilot cuts are appended to the wheel folder. Previously recorded pilots are suppressed/reactivated, not deleted. Disabled options are checked together. Hub toggles remain as in 0.3.3; disable the pilot before removing a hub.
- A pilot that precedes a later hub feature cannot be reactivated in place. Bore profile transitions remain protected.
- Four new host fixtures test pilot addition, original-pilot suppression, D-flat pilot addition and addition after an appended hub, with closed-body measurements, volume differences, feature IDs and body count. 26 fixtures total; host validation pending.
- SolidCraft 0.65.0 remains the minimum host; unchanged tested WIT ABI.

## Targeted bore conversion in 0.3.5 (experimental)
- The original bore and blank remain intact. Round to D-flat adds a parametric circular-segment Join with 0.05 mm overlap into the surrounding wall. D-flat to round adds a native through-cylinder Cut. Returning to the original profile suppresses the recorded correction; converting again reactivates the same feature IDs.
- When an existing pilot is recorded, the correction is inserted before that feature using the native timeline marker. The marker is restored to the end and the final order and group membership are verified. No new body is intended. A narrow wall, changed history, missing feature or unsupported order is refused.
- Make structural changes in separate edits. Hub extension can still be resized, but hub enable/disable on a converted wheel is not implemented. Create separate variant remains available. A profile correction does not change the existing limitation on toggling a hub on an originally D-flat wheel.
- Five new host fixtures exercise both original profiles, a native hub, an appended annular hub, and a recorded radial pilot, with closed-body volumes compared to the analytical circular-segment volume and checks of the original feature IDs, stored settings and one body. 31 cases total. Source package only: these new host tests have not yet been executed by the author.
- Minimum host SolidCraft 0.65.0. The previously validated WIT ABI remains pinned. No claim is made that the host's tessellation warnings are resolved.
