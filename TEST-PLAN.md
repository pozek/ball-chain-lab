# Ball Chain Lab 0.4.0 — SolidCraft 0.65.0 acceptance tests

Use disposable designs or copies, and keep the v0.3.5 package. Stop on any failed fixture. Do not overwrite your production design.

## Automated gate

1. Run `build.sh` with SolidCraft CLI 0.65.0; require Rust/WASM success, plugin check, and 40 passed / 0 failed / 0 skipped.
2. The 31 earlier tests must still pass. The nine new fixtures compare edited and freshly generated solids, roundtrip the options, check feature IDs and saved inputs, exercise earlier-wheel insertion, and verify an unmanaged downstream feature blocks a structural edit without a change.
3. Install only after passing. Confirm plugin version 0.4.0 in SolidCraft.

## GUI: combined edits

1. Create a round-bore wheel, 5 mm shaft, 8 mm wheel width, 35 mm envelope, hub extension 0, hub diameter 16 mm, pilot off. Confirm one body and its timeline folder.
2. Edit Wheel > Existing wheel. In ONE Apply set hub extension 8 mm, D-flat bore, flat span 3.5 mm and radial pilot on (2.5 mm). Confirm same body, 16 mm total height, flat through the whole bore, pilot reaching the bore. Inspect with section view.
3. In ONE Apply restore Round, hub 0, pilot off. Confirm total height 8 mm and original round bore. Re-enable all three options in one Apply. Verify that existing optional features are reused, not duplicated.
4. Change diameter, width, flat span, hub height and pilot diameter while options stay active. Verify correct native geometry, one body, and expected saved input values.
5. Start with a native D-flat wheel without a hub. Add hub and pilot, retaining D-flat; inspect the full D through-bore. Convert to Round while hub and pilot are active. Remove hub and pilot while returning to D-flat; re-enable both. Repeat with a wheel initially created with hub and pilot.
6. Create a round wheel without hub, convert to D-flat, return to Round, then add a hub, D-flat and pilot at once. Check native timeline order: hub before bore correction before radial pilot. No duplicate correction features on later edits.

## GUI: independent wheels and protection

7. Create two separately named wheels; edit the first structurally with all three options in one Apply. Confirm both bodies remain, the second is unchanged in volume, bounds, saved settings and history. Switch the second wheel and repeat. If bodies overlap, use individual body visibility rather than adding a move feature before testing.
8. Create a separate native feature after a wheel, outside Ball Chain Lab. Attempt a structural edit of the earlier wheel; it must refuse without changing geometry or metadata. Try Create separate variant instead; only a new independent wheel should appear.
9. Save a native .sc file, close and reopen. Edit each wheel and confirm its own inputs are preserved. Undo/redo one combined edit: both geometry and document settings should roll back/forward together. Last Settings remains separate.
10. Open a copy of a design with wheels created in 0.3.3–0.3.5 (including appended hub and suppressed corrections); repeat combined edits. For earlier metadata-less wheels, verify a friendly rejection. Do not overwrite the original file.

## Remaining checks

11. Test advanced collapsible sections, live candidate selection, preview cancellation, help topics, and the standalone zoomable guide. Try invalid inputs (pilot without hub, overlapping pockets, undersized D flat) and check no geometry changes.
12. Inspect the section, closed-solid measurements, and STL mesh export for tessellation warnings, watertightness and correct dimensions. The plugin does not certify mesh export or mechanical suitability.

## v0.4.1 positioned-wheel acceptance (development)

Require 44 passed / 0 failed / 0 skipped. Create a round wheel, move it by fixed X/Y/Z offsets, create and move a second wheel. Select the first and add hub, D-flat and pilot in one Apply. Confirm unchanged placement, independent second wheel, no additional body, correct dimensions and preserved Move feature. Repeat with another translation of the first wheel after creating the second, then remove and restore options, Undo/Redo and save/reopen. Confirm rotation, copy and unsupported downstream features are refused. Try an invalid D-flat span and verify the error shows the entered dimension and valid interval.

## v0.4.2 independent-Move acceptance (development)

Require 45 passed / 0 failed / 0 skipped. Use a copy of the reported 2rotimutate.sc design or reproduce it: create both wheel groups first, translate the earlier wheel by Y=61 mm, rotate the other around a fixed axis and point. Add/remove the hub and change the bore/pilot on the translated wheel. Confirm its placement and the rotated wheel's bounds, volume, orientation and record are preserved. In a separate scratch design, edit the newer unrotated wheel after a later Move of the earlier wheel. Verify Undo/Redo and save/reopen. Structural edits to the selected rotated wheel, copies, referenced moves and expressions remain intentionally refused. Do not merge before CLI and GUI acceptance.

## v0.4.3 fixed-rotation acceptance (development)

Require 49 passed / 0 failed / 0 skipped. The rotation test now requires successful structural editing and compares the rebuilt wheel with separately generated geometry under the same native Move sequence. New Z-axis, mixed multi-axis and expression rejection fixtures cover further positioning cases. Mixed-motion reference comparison and repeated edit cycle run separately to respect the default 256 host-call budget. In a copy of 2rotimutate.sc, edit the rotated wheel: enable/disable its hub, switch Round/D-shaped bore and toggle the radial pilot; inspect position and orientation, and verify the other wheel is unchanged. Repeat after multiple fixed-axis rotations and XYZ translations, then Undo/Redo and save/reopen. Verify copies, referenced moves and expressions still reject structural edits without changing history. Do not merge before host and GUI acceptance.

## v0.5.0 stabilization acceptance (development)

Require 51 passed / 0 failed / 0 skipped on SolidCraft CLI 0.65.0. All 49 v0.4.3 fixtures must remain green; two added calculation cases verify that invalid D-flat and pilot configurations are reported as not generatable. Install the new package and compare Create Wheel and Edit Wheel: verify section order, preset visibility, available diameter/manual count, live alternatives, error hints, hub and pilot dimensions, native preview and cancel, and Last Settings. Open an existing v0.4.3 design and confirm saved values, fixed placement and in-place editing remain unchanged. Review in-app Help, offline guide navigation, zoom and keyboard operation. Do not merge or publish before CLI and GUI acceptance.

GUI polish follow-up: Create Wheel starts with wheel fit, hub, guide, motor and CAD output folded; Edit Wheel keeps shaft, wheel fit and hub visible. Check short dropdown labels at narrow window widths, result and warning text, explicit pilot-off + zero hub height, and unchanged saved inputs when collapsed. Repeat all 51 fixtures.

Dynamic hook follow-up: verify that Wheel option is a dropdown rather than raw `auto`, that the recommendation and live hints appear on first open, and that changing target diameter updates the pocket choices. Check both forms. Hook hints must contain no control characters and be at most 1024 UTF-8 bytes.

## v0.5.1 illustrated Help and packaging

Require 51 passed / 0 failed / 0 skipped with SolidCraft CLI 0.65.0 and no image warnings in plugin check. Install the new version from its own ZIP. Open Ball Chain Help and expand the topic selector: verify thumbnails and highlighted image for the eight illustrated general topics and seven chain presets. Confirm text-only topics remain selectable and live hints update. Check the Full user guide topic, offline guide zoom, Create/Edit and Last Settings. The host's read-result box can still show null after submission; this is a known host limitation, not an accepted geometry failure. Verify license checksums and ZIP integrity. Do not publish until provenance/history and remaining acceptance checks are complete.

Check the compact topic labels at the default native dialog width; Full user guide is first in the selector, Quick start remains the default. Thumbnail size is host-controlled.
