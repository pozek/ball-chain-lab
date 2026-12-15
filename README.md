# Ball Chain Lab 0.2.1 — SolidCraft 0.64.0

## Build and install
Run `source "$HOME/.cargo/env" && bash build.sh`. Install `dist/ball-chain-lab-0.2.1.zip` in SolidCraft Preferences > Plugins. The build uses wit-bindgen 0.64.1, the tagged 0.64.0 WIT, and a 30-second guest deadline. It preserves the previous 0.2.0 directory. Open `dist/User-Guide.html` in a browser for full-size drawings, click-to-enlarge and zoom controls. The native Help command is a quick text reference; SolidCraft's illustrated selector does not provide a full-size image viewer or local HTML links.

## Changes
The generator reads the existing design before creating a wheel and chooses an unused namespace for its body and features. Existing sketches and timeline features reserve their names even if the body was removed. Names are suffixed automatically, e.g. BallChainWheel-02. No existing geometry is deleted. The report returns the actual new body name. Calculation and CAD operations are otherwise unchanged. The live alternatives hint is split into lines. Illustrated chain selection is retained.

## Validation
The previous release passed ten host tests. This version must be compiled and tested on the SolidCraft host. The original CLI cases are included, and three Rust naming regression tests are included in source. Manual regression: generate a wheel; delete only its body, leave its sketch/timeline; generate again with the same defaults and verify the new name and successful preview; repeat with both bodies present. The full guide is standalone and offline. No external network or file grants are added to the plugin.

## Limitations
Oval beads are sizing-only. The guide envelope is not a generated guide. A geometric check is not a strength or safety validation. Test actual printed parts and keep blind cords inaccessible to children.
