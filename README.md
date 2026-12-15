# Ball Chain Lab 0.2.0 — SolidCraft 0.64.0

English source distribution. This release extends the locally validated v0.1.2 CAD generator with a single native design dialog, a separate illustrated help dialog, and live numerical feedback via `dialog@0.1`. It targets the official SolidCraft v0.64.0 WIT 0.2 API. This release has not yet been compiled or run on a SolidCraft host.

## Build and install
From the extracted directory, run `source "$HOME/.cargo/env" && bash build.sh`. The script downloads the tagged WIT, compiles the component, validates it, runs SolidCraft CLI manifest checks and tests, then packages `dist/ball-chain-lab-0.2.0.zip`. Install that ZIP, not the source archive, via Preferences > Plugins. Remove the previous version before installing if the host does not replace it automatically. Start with a blank design.

## Workflow
- Select Ball Chain Lab from the Model ribbon. Choose a measured chain, target diameter and shaft. The default uses a strict 35 mm chain-plus-guide envelope. The default result is 15 pockets, wheel diameter 28.86 mm, envelope 34.66 mm.
- Custom dimensions only appear for custom chain types. Optional settings contain the hub, bore allowance, guide reserve, motor and body name. Hidden inputs use defaults; enable Advanced before supplying optional arguments to `generate` via CLI as well.
- The dialog hook shows a verdict and nearby alternatives below the target or pocket count. With native Preview enabled, SolidCraft calculates a scratch CAD model; larger wheels may take several seconds. The Generate Wheel button commits the model. Invalid configurations are refused by the generator even when the hook is pending.
- Ball Chain Help is an illustrated topic selector, with explanatory hints and local images in the dropdown. Select a topic to read its explanation. Full standalone illustrated guide: `ball-chain-lab/User-Guide.html`. No web hosting is necessary.
- `ball-chain-lab.calculate` remains callable via CLI/MCP, hidden from the graphical toolbar. It returns JSON with a verdict, errors, cautions, nearby options, and nominal motor travel. `ball-chain-lab.generate` creates the CAD body. `ball-chain-lab.help` returns the selected help topic. For programmatic custom sizing, use `mode: "d"`, `diameter_basis: "envelope"`, `rule: "below"`, `target_pitch_diameter: 35`; for explicit pocket count, use `mode: "n"`, `n: 16`.

## Scope and limitations
- Native graphics are illustrated dropdown images, not a fully custom embedded HTML canvas. The guide is included in the package and can be opened locally in a browser. The form hook provides text recommendations, not a clickable alternatives table. Choose manual pocket count to apply an alternative. No per-user persistence was added.
- Wheel outside diameter equals the blank/pitch diameter in this design. Chain + guide envelope is a conservative space estimate; no separate guide is generated. The default rule never exceeds the requested diameter. The nearest rule may exceed it. An infeasible target is rejected, not silently overridden.
- Spherical 3D seats, annular cord groove, round shaft bore and optional hub reuse the v0.1.2 modelling commands. Oval chains are sizing only. No D-shaft, set screw or linked global parametric expressions yet. Test CAD and physical fit, load, material strength, tolerances and retention before use. The tool does not certify mechanical safety.
- Source archive includes nine CLI test cases; runtime and UI verification must be performed on the user's Mac. The build downloads dependencies; the plugin itself requests no network or filesystem permissions.

API reference: https://github.com/tangency-labs/solidcraft/blob/v0.64.0/docs/plugins.md
