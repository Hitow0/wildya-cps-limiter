// Manifeste de mise à jour `latest.json` (WCL-040), au format du plugin updater de Tauri 2.
// La signature minisign de chaque fichier (`.sig`, écrite par `tauri build` avec la clé de mise à
// jour) y est recopiée : l'application la vérifie avec la clé publique embarquée avant
// d'installer quoi que ce soit. Le paquet `.deb` n'y est pas : il se met à jour à la main.
//
//   node scripts/update-manifest.mjs <dossier> <version> <dépôt owner/nom> <fichier de notes>

import { readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

const [dir, version, repository, notesFile] = process.argv.slice(2);
if (!dir || !version || !repository || !notesFile) {
  console.error('Usage : node scripts/update-manifest.mjs <dossier> <version> <owner/nom> <notes>');
  process.exit(1);
}

/** Fichier de mise à jour de chaque système : une fin de nom, et les plateformes de Tauri. */
const TARGETS = [
  ['x64-setup.exe', ['windows-x86_64-nsis', 'windows-x86_64']],
  ['amd64.AppImage', ['linux-x86_64']],
  ['universal.app.tar.gz', ['darwin-x86_64', 'darwin-aarch64']],
];

const names = readdirSync(dir);
const platforms = {};
for (const [suffix, keys] of TARGETS) {
  const found = names.filter((name) => name.endsWith(`_${version}_${suffix}`));
  if (found.length !== 1) {
    console.error(`Attendu un seul fichier *_${version}_${suffix} dans ${dir}, trouvé : ${found.length}.`);
    process.exit(1);
  }
  const [name] = found;
  if (!names.includes(`${name}.sig`)) {
    console.error(`${name}.sig absent : le build n'a pas signé la mise à jour (clé TAURI_SIGNING_PRIVATE_KEY).`);
    process.exit(1);
  }
  for (const key of keys) {
    platforms[key] = {
      signature: readFileSync(join(dir, `${name}.sig`), 'utf8').trim(),
      url: `https://github.com/${repository}/releases/download/v${version}/${encodeURIComponent(name)}`,
    };
  }
}

const manifest = {
  version,
  notes: readFileSync(notesFile, 'utf8').trim(),
  pub_date: new Date().toISOString().replace(/\.\d{3}Z$/, 'Z'),
  platforms,
};
writeFileSync(join(dir, 'latest.json'), `${JSON.stringify(manifest, null, 2)}\n`);
console.log(`latest.json : ${version}, ${Object.keys(platforms).join(', ')}`);
