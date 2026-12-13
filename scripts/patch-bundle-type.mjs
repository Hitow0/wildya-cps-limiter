// Marque le type de paquet dans l'exécutable, comme `tauri bundle` le fait (WCL-039) : le plugin de
// mise à jour lit cette marque pour choisir l'installeur. Le build la pose lui-même, avant la
// signature Authenticode, puis lance `tauri bundle --no-binary-patching` : l'exécutable signé
// entre tel quel dans l'installeur. Même remplacement que `patch_binary` de tauri-bundler 2.13,
// mais exige une seule occurrence de la marque.
//
//   node scripts/patch-bundle-type.mjs target/release/wcl-desktop.exe nsis

import { readFileSync, writeFileSync } from 'node:fs';

const TYPES = { nsis: 'NSS', msi: 'MSI' };
const [file, type] = process.argv.slice(2);
if (!file || !TYPES[type]) {
  console.error('Usage : node scripts/patch-bundle-type.mjs <exécutable> <nsis|msi>');
  process.exit(1);
}

const unknown = Buffer.from('__TAURI_BUNDLE_TYPE_VAR_UNK');
const marked = Buffer.from(`__TAURI_BUNDLE_TYPE_VAR_${TYPES[type]}`);
const data = readFileSync(file);
const first = data.indexOf(unknown);
if (first < 0) {
  console.error(`${file} : marque de type absente (déjà posée, ou exécutable qui n'est pas de Tauri).`);
  process.exit(1);
}
if (data.indexOf(unknown, first + 1) >= 0) {
  console.error(`${file} : plusieurs marques de type, cas que tauri-bundler ne traite pas non plus.`);
  process.exit(1);
}
marked.copy(data, first);
writeFileSync(file, data);
console.log(`${file} : type de paquet ${type} posé.`);
