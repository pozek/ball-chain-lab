# Ball Chain Lab 0.2.2 — SolidCraft 0.64.0

## Build and install
Run `source "$HOME/.cargo/env" && bash build.sh`. Install `dist/ball-chain-lab-0.2.2.zip` in SolidCraft Preferences > Plugins. Open `dist/User-Guide.html` in a browser for the full-size illustrations and zoom. Native Help provides short explanations; it is not an HTML viewer.

## Changes
- Group all newly generated wheel features into a single named timeline folder using `timeline.group`. Expand the folder to edit its features. Existing geometry and existing folders are not changed. The actual geometry algorithm is unchanged.
- Remove newline characters from dynamic hints (the documented hint contract is printable text). Help also returns the selected explanation in the command result.
- Keep unique names for the wheel and all its features, including the blank.

## Validation
Source-level changes only; compile and run the existing host tests on SolidCraft 0.64.0. Test the new folder on an empty design and on a design with unrelated features. Check that the folder contains the blank, bore, all pocket cuts, groove sketch and revolve, plus the hub when enabled. Collapse the folder manually if the host opens it expanded. Test Help with each topic, and test diameter changes. No circular-pattern optimization is included yet. No permissions for opening local files or external network access are added.

Oval beads are sizing-only. Geometric checks are not strength or safety validation. Test actual printed parts and keep blind cords inaccessible to children.
