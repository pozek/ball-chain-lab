# SolidCraft 0.65.0 — manual acceptance tests

Use a new disposable design. Do not overwrite an existing design during testing.

1. Run build.sh: Rust, WASM validation, plugin check, all test fixtures. Stop on failure.
2. Install 0.3.5. Create default wheel (4.5 x 6, maximum envelope 35 mm): 15 pockets, pitch diameter about 28.86 mm. Confirm one body, one circular feature pattern and a timeline folder containing only its features; collapse it if expanded.
3. Create another wheel in the same design; confirm unique names/parameter namespaces and separate folders. Move a wheel away to inspect it if bodies overlap at the origin.
4. Select the first wheel > Edit Wheel. Confirm original input values. Change target to 40 mm maximum envelope, then thickness to 10 mm. Update: verify actual pocket count, measured diameter and thickness; second wheel must not change. Check body and folder identities remain stable.
5. Undo then redo once. Confirm geometry and saved inputs roll back/forward. Save a native .sc file, close, reopen and edit again. Verify Last Settings separately.
6. Create a D-flat bore with measured shaft dimensions and sufficient hub height. Inspect cross section. Create a hub with radial pilot and verify pilot reaches bore; no thread expected. Edit dimensions without toggling topology. Profile conversion is tested separately below. For D-flat or pilot wheels, hub toggles are still refused.
7. Reject an impossible diameter, overlapping pockets and groove interference. Verify a failed edit preserves the original body and unrelated features. Test a high pocket count for time limits.
8. Check nearby candidate selection, preview cancellation, selection errors, and legacy wheel edit rejection. Verify no temporary features are committed by preview.
9. Select Help topics; verify hints and whether the native result area is hidden. Open dist/User-Guide.html and verify the drawings enlarge and zoom.
10. Report screenshots, exact error messages and test output. Do not treat successful fixture tests as proof of all the above GUI interactions.

11. In Create Wheel and Edit Wheel, expand Advanced fit and guide, Motor and travel and CAD output. Verify the fields can be accessed with Preview on and off, and that a saved 0.3.0 configuration can be reopened without the obsolete advanced field.

12. In Edit Wheel, change the bore profile. Select Create separate variant and Apply; verify two bodies with distinct parameter namespaces and folders, the original settings unchanged, and the variant independently editable. Undo must remove only the new variant. Reopen Edit Wheel on either body and verify saved inputs.

13. In a new design, create a round-bore wheel with Hub extension = 0 mm and pilot off. Edit, change only diameter from 35 to 45 mm. Apply. Verify 20 pockets, same body. Reopen, set only Hub extension to 8 mm. Apply. Verify one body, 16 mm total height, through-bore remains open. Undo/redo. Reopen, set extension to 0; verify total height 8 mm. Reopen, set extension to 6 mm; verify 14 mm total height. Original blank, bore and pocket feature IDs must be preserved; hub features stay in the wheel folder.
14. Repeat on a wheel initially created with an 8 mm cylindrical hub. Try changing a hub on an older wheel followed by a separate feature; it must refuse without modifying the design. Test variant creation separately.
15. On 0.65.0 check for tessellation warnings, and inspect section and closed-body measurements before trusting exports.

16. Create a round-bore wheel with an 8 mm hub, hub diameter 16 mm, and pilot off. Edit, enable a 2.5 mm pilot, Apply. Inspect the bore and hub in section. Confirm one body and the pilot in the existing folder. Edit pilot diameter, disable, then re-enable. Verify Undo/Redo and reopen a saved file.
17. Repeat with a wheel initially created with the pilot enabled and with a D-flat bore. Test a wheel that gained an annular hub via 0.3.3. Disable pilot before removing hub; re-enable hub before enabling pilot. Check another wheel following the selected wheel causes a structural edit to be refused.
18. Run all 31 host fixtures and inspect volume regression results. The source package is not proof of host compilation or GUI compatibility.

19. In a disposable design, create a round-bore wheel with shaft diameter 5 mm and no hub. Edit Wheel > Existing wheel > D-shaped bore, across-flat span 3.5 mm. Apply. Inspect the bore in top and section views. Reopen, change the span to 4 mm, return to Round bore, and convert again. Confirm one body, same original feature IDs and no extra correction features on repeated conversion. Undo/redo. Save and reopen.
20. Start with a D-shaped bore, convert to Round bore, and restore D-shaped bore. Repeat on a round-bore wheel with an 8 mm hub, and on a wheel whose hub was appended via Edit Wheel. Verify the cross-section stays constant through the entire thickness and hub.
21. On a wheel with an existing radial pilot, switch it off, change bore profile, then re-enable it. Check the pilot cuts through the new bore and the correction precedes the pilot in the timeline. Also check a profile switch with an already active pilot. If the host refuses the timeline insertion, verify the original remains intact and report the exact error.
22. Attempt to change the hub enabled/disabled state on a converted wheel, or two structural options together. Expect a clear refusal and unchanged geometry. Test separate variant as fallback. Verify unchanged round-bore wheels retain hub/pilot editing behavior.
