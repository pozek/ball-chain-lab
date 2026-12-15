# Changelog

Historical entries were reconstructed from distributed source archives. Validation describes reported host runs, not CI results.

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
