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
