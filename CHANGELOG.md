# Changelog

Historical entries were reconstructed from distributed source archives. Validation describes reported host runs, not CI results.

## [0.5.2] — Textile chain geometry

Integrate textile-cord geometry into Calculate, Create Wheel and Edit Wheel. Add the custom textile chain option, update the 4.5 × 12 mm preset and illustrated guide. Other presets retain the chord model. Existing wheels require a separate variant when changing geometry model. 55/55 host fixtures passed; physical fit reported for two reference wheels with 8 and 10 pockets. Verify other chain configurations before use.

## [0.5.1] — Illustrated quick reference (development)

Restore existing topic illustrations in the native Help selector using supported image annotations. Add a guide-access topic and clearer offline/Release instructions. No new geometry, permissions or dependency changes. The host still renders read-command results as JSON; no unsupported workaround is used. Initial candidate: 51/51 host fixtures passed; native illustrations visible in the selector. Shorten topic labels and move Full user guide to the first option; final acceptance pending.

## [0.5.0] — Form and documentation stabilization (development)

Improve Create/Edit Wheel section order, mechanical fit labels, live dimensional hints and specific validation feedback. Reuse successful sizing results when building alternatives. Update the illustrated offline guide, diagram identifiers, navigation and troubleshooting; add two non-generatable calculation fixtures (51 total). Preserve geometry, saved input keys, document data format, permissions, native Move/Copy behavior and default host-call budget. First candidate: 51/51 CLI fixtures passed. Follow-up GUI polish: compact labels and result hints; fold optional sections by default in Create Wheel and calculation-only sections in both forms. Keep hub/pilot controls accessible to disable a saved pilot. 51/51 CLI fixtures passed. GUI review exposed a rejected dynamic field-hook reply: SolidCraft 0.65.0 forbids control characters in hints. Replace newline with a printable separator and sanitize all generated hints to the host's UTF-8 byte limit. Final host run: 51/51; dynamic hints restored in GUI. Lock dependencies and bundle project/third-party licenses; packaging ZIP and installation smoke check passed (2026-12-15). Physical validation pending.

## [0.4.3] — Structural edits after fixed rigid Moves (development)

Support selected wheels with fixed-axis rotations and successive rigid moves. Preserve native Move definitions; measure local axial height via timeline rollback/restore and check transformed centre of mass, volume and world bounds. Retain independent wheel checks and reject copies, referenced and expression-driven moves. Replace the former negative rotation fixture with a positive geometry comparison, add Z-axis and mixed-transform fixtures and an expression guard fixture (49 total, including the separate mixed-motion edit cycle). Keep the default 256 host-call budget by splitting the mixed-motion reference comparison and repeated edit cycle into separate fixtures. 49/49 host fixtures passed on the developer's Mac; GUI acceptance reported OK on 2026-12-15.

## [0.4.2] — Independent native wheel moves (development)

Accept a verified independent earlier wheel's fixed Move and a fixed rotation belonging to an independent wheel other than the one being structurally edited. Check unchanged Move definitions, independent body geometry and wheel history. Provide reason-specific Move errors and add a 45th regression fixture reproducing the GUI sequence. Structural edits of a selected rotated wheel and copies remain guarded. Pending host and GUI validation.

## [0.4.1] — Support fixed native wheel translations (development)

Recognize fixed single-wheel Move definitions, preserve the positioning feature and verify placement after structural editing. Improve D-flat validation hints and error details. Rotations, copies, construction-linked and expression-driven moves remain protected.

**Validation:** 44 fixtures included; not yet run.

## [0.4.0] — Combine structural edits and protect independent wheels

Apply hub, bore and pilot changes together; edit earlier independently managed wheels; reject unmanaged downstream history.

**Validation:** 40 passed, 0 failed, 0 skipped with SolidCraft CLI 0.65.0 on macOS (developer-reported run, 2026-12-15). GUI acceptance and STL checks pending.

## [0.3.5] — Enable reversible bore conversion

Convert Round and D-flat bores in place, including wheels with hubs and pilot holes.

**Validation:** 31/31; GUI acceptance reported OK.

## [0.3.4] — Enable dynamic radial pilot editing

Toggle and resize the radial pilot on existing wheels; add volume regression cases.

**Validation:** 26/26; GUI checks reported passed.

## [0.3.3] — Enable dynamic hub editing

Add, resize, suppress and reactivate a hub on an existing round-bore wheel.

**Validation:** 22/22; GUI checks reported passed.

## [0.3.2] — Add separate design variants

Offer in-place dimension edits or a separate variant when structural options change.

**Validation:** 20/20.

## [0.3.1] — Expose advanced settings in native sections

Remove the unreliable advanced-settings toggle and simplify recommendations.

**Validation:** 19/19.

## [0.3.0] — Introduce parametric wheel editing

Store wheel settings in the document; use native parameters and circular patterns; add D-flat bore and radial pilot.

**Validation:** 19/19.

## [0.2.2] — Group wheel features in timeline

Introduce timeline grouping and simplify printable hints.

**Validation:** 10/10 reported.

## [0.2.1] — Make wheel feature names unique

Avoid name collisions and expand illustrated offline help.

**Validation:** Historical source snapshot.

## [0.2.0] — Unify the wheel design dialog

Live sizing, illustrated chain presets, candidate selection and native preview.

**Validation:** Historical source snapshot; local fixes followed.

## [0.1.1] — Fix host compatibility and manifest

Corrected reserved field naming and added host fixtures.

**Validation:** 3/3.

## [0.1.0] — Initial SolidCraft prototype

Initial Rust/WASM port of the HTML sizing calculator.

**Validation:** Not verified.

## Missing snapshot

v0.1.2 was mentioned during development, but its source archive is unavailable. No synthetic tag has been created.
