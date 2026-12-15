# SolidCraft 0.64.0 — manual acceptance tests

Use a new disposable design. Do not overwrite an existing design during testing.

1. Run build.sh: Rust, WASM validation, plugin check, all test fixtures. Stop on failure.
2. Install 0.3.2. Create default wheel (4.5 x 6, maximum envelope 35 mm): 15 pockets, pitch diameter about 28.86 mm. Confirm one body, one circular feature pattern and a timeline folder containing only its features; collapse it if expanded.
3. Create another wheel in the same design; confirm unique names/parameter namespaces and separate folders. Move a wheel away to inspect it if bodies overlap at the origin.
4. Select the first wheel > Edit Wheel. Confirm original input values. Change target to 40 mm maximum envelope, then thickness to 10 mm. Update: verify actual pocket count, measured diameter and thickness; second wheel must not change. Check body and folder identities remain stable.
5. Undo then redo once. Confirm geometry and saved inputs roll back/forward. Save a native .sc file, close, reopen and edit again. Verify Last Settings separately.
6. Create a D-flat bore with measured shaft dimensions and sufficient hub height. Inspect cross section. Create a hub with radial pilot and verify pilot reaches bore; no thread expected. Edit dimensions without toggling topology. Attempt to change profile or toggle hub/pilot in Existing wheel mode: reject with original geometry intact.
7. Reject an impossible diameter, overlapping pockets and groove interference. Verify a failed edit preserves the original body and unrelated features. Test a high pocket count for time limits.
8. Check nearby candidate selection, preview cancellation, selection errors, and legacy wheel edit rejection. Verify no temporary features are committed by preview.
9. Select Help topics; verify hints and whether the native result area is hidden. Open dist/User-Guide.html and verify the drawings enlarge and zoom.
10. Report screenshots, exact error messages and test output. Do not treat successful fixture tests as proof of all the above GUI interactions.

11. In Create Wheel and Edit Wheel, expand Advanced fit and guide, Motor and travel and CAD output. Verify the fields can be accessed with Preview on and off, and that a saved 0.3.0 configuration can be reopened without the obsolete advanced field.

12. In Edit Wheel, toggle the pilot or change the bore profile. Existing wheel mode must reject the change, leaving the original intact. Select Create separate variant and Apply; verify two bodies with distinct parameter namespaces and folders, the original settings unchanged, and the variant independently editable. Undo must remove only the new variant. Reopen Edit Wheel on either body and verify saved inputs.
