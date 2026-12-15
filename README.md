# Ball Chain Lab – SolidCraft Edition 0.1.1 (source prototype, target v0.64.0)

Port al calculatorului Ball Chain Lab HTML v1.0.0, inclus în reference/. Nu este încă un plugin compilat sau validat în SolidCraft.

## macOS: build
Instalează Rust (https://rustup.rs/), apoi în Terminal, în directorul extras:

```sh
cargo install --locked wasm-tools
./build.sh
```

Scriptul descarcă WIT oficial 0.1 din tagul v0.64.0 dacă lipsește, compilează pentru wasm32-unknown-unknown, creează componenta WASM, o validează și, dacă există CLI-ul, execută `solidcraft-cli plugin check`. Pachetul rezultat se află în `dist/`. Instalează ZIP-ul rezultat, nu arhiva de surse, din Preferences > Plugins > Install plugin. Folosește un document nou și un nume de corp unic. API-ul 0.1 este documentat ca fiind compatibil cu hosturile 0.2; compatibilitatea comenzilor CAD trebuie verificată pe versiunea instalată.

## Test fără compilarea pluginului
`solidcraft-cli run example-4.5x6-N16.json` (într-o sesiune nouă; consultă `solidcraft-cli run --help` pentru salvarea rezultatului). Exemplul este o listă de comenzi CAD, nu fișier de model. Nu a fost executat în SolidCraft aici.

## Funcții și limite
- 7 preseturi, două moduri de dimensionare, calcule mecanice și motor; valorile custom se folosesc numai la preset custom. Câmpurile rămân vizibile în dialog pentru compatibilitate.
- `calculate` returnează raport JSON (inclusiv ovale); `generate` creează un solid nativ cu cilindru, gaura axului, locașuri sferice, canal periferic dreptunghiular prin revoluție și butuc opțional. Cotele sunt editabile în timeline, dar nu sunt legate între ele prin expresii: schimbarea pasului sau a N necesită regenerare. Nu există încă flanșe, prindere D-shaft sau șurub, locașuri ovale 3D, diagramă de variante ori panou dedicat pentru rezultatele numerice. Rezerva de ghidaj este calculată, nu generează piesa de ghidaj. Preseturile și formulele provin din HTML; geometria canalului și butucului reprezintă decizii noi, preliminare.
- Valoarea shaft_fit este un adaos diametral, nu radial; implicit zero pentru paritate cu HTML.
- Prototipul nu este validat mecanic, geometric în kernel, sau la print. Verifică interferențele, ghidarea lanțului, rezistența și potrivirea pe ax; păstrează lanțul inaccesibil copiilor.
- Nu cere acces la fișiere sau rețea la rulare. Scriptul de compilare necesită internet pentru dependențe și WIT.

## Referințe
https://docs.solidcraft.io/dev/plugins.html
https://docs.solidcraft.io/reference/commands.html
https://github.com/tangency-labs/solidcraft/blob/main/docs/plugin-runtime.md

## Modificări 0.1.1
- WIT fixat la tagul v0.64.0; min_host_version 0.64.0 (țintă de dezvoltare, nu compatibilitate testată).
- Buget host_calls 256; fuel 1 miliard; comandă Generate în Model; preview automat dezactivat pentru a evita regenerări costisitoare.
- Panoul dedicat rămâne neimplementat.
