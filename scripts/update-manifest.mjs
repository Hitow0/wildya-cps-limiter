// Manifeste de mise à jour `latest.json` (WCL-040), au format du plugin updater de Tauri 2.
// La signature minisign de l'installeur (`.sig`, écrite par `tauri build` avec la clé de mise à
// jour) y est recopiée : l'application la vérifie avec la clé publique embarquée avant
// d'installer quoi que ce soit.
//
//   node scripts/update-manifest.mjs <dossier> <version> <dépôt owner/nom> <fichier de notes>

import { readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

const [dir, version, repository, notesFile] = process.argv.slice(2);
if (!dir || !version || !repository || !notesFile) {
  console.error('Usage : node scripts/update-manifest.mjs <dossier> <version> <owner/nom> <notes>');
  process.exit(1);
}

const setups = readdirSync(dir).filter((name) => name.endsWith('-setup.exe'));
if (setups.length !== 1) {
  console.error(`Attendu un seul installeur dans ${dir}, trouvé : ${setups.join(', ') || 'aucun'}.`);
  process.exit(1);
}
const setup = setups[0];
if (!setup.includes(`_${version}_`)) {
  console.error(`L'installeur ${setup} ne porte pas la version ${version}.`);
  process.exit(1);
}

let signature;
try {
  signature = readFileSync(join(dir, `${setup}.sig`), 'utf8').trim();
} catch {
  console.error(`${setup}.sig absent : le build n'a pas signé la mise à jour (clé TAURI_SIGNING_PRIVATE_KEY).`);
  process.exit(1);
}

const platform = {
  signature,
  url: `https://github.com/${repository}/releases/download/v${version}/${encodeURIComponent(setup)}`,
};
const manifest = {
  version,
  notes: readFileSync(notesFile, 'utf8').trim(),
  pub_date: new Date().toISOString().replace(/\.\d{3}Z$/, 'Z'),
  platforms: {
    'windows-x86_64-nsis': platform,
    'windows-x86_64': platform,
  },
};
writeFileSync(join(dir, 'latest.json'), `${JSON.stringify(manifest, null, 2)}\n`);
console.log(`latest.json : ${version}, ${platform.url}`);
