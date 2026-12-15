# Publishing the illustrated guide

The canonical guide is `ball-chain-lab/User-Guide.html`, a standalone HTML file with inline SVG drawings. The build copies it to `dist/User-Guide.html`. Include that exact file in the corresponding GitHub Release as a separate download, in addition to the installable plugin ZIP. Users can also extract it from that ZIP and open it offline.

After the maintainer explicitly approves public distribution and completes the historical asset and sensitive-data audit, publish the validated guide as `index.html` in a dedicated `gh-pages` branch and configure Settings > Pages to deploy from that branch, root directory. The proposed URL is https://pozek.github.io/ball-chain-lab/ . Verify the published version and diagrams before linking to it from the plugin or README. Do not expose private content or enable public Pages in advance. Keep the release download for offline use and exact-version documentation.

SolidCraft 0.65.0 supports static pictures in native choice lists (`x-solidcraft-image`); this is not a full HTML viewer. No supported open-browser command or hide-result setting for read dialogs has been identified in the inspected host API. Use the guide-access topic to tell users where the file is available.
