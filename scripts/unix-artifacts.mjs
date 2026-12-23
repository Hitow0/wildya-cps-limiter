// Rassemble les fichiers publiés d'un build Linux ou macOS, sous les noms de la release : sans
// espace, comme windows-artifacts.ps1, pour que SHA256SUMS.txt donne les noms publiés. Les
// signatures de mise à jour (`.sig`) suivent quand la release les demande.
//
//   node scripts/unix-artifacts.mjs <dossier « bundle » de tauri build> <dossier de sortie>

import { copyFileSync, existsSync, mkdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

const [bundle, out] = process.argv.slice(2);
if (!bundle || !out) {
  console.error('Usage : node scripts/unix-artifacts.mjs <bundle> <sortie>');
  process.exit(1);
}
const conf = new URL('../apps/desktop/src-tauri/tauri.conf.json', import.meta.url);
const { version, productName } = JSON.parse(readFileSync(conf, 'utf8'));

// L'archive `.app.tar.gz` ne sert qu'à la mise à jour : elle n'existe qu'avec une clé de signature.
const files =
  process.platform === 'darwin'
    ? [
        [`dmg/${productName}_${version}_universal.dmg`, 'universal.dmg'],
        [`macos/${productName}.app.tar.gz`, 'universal.app.tar.gz', 'mise à jour'],
      ]
    : [
        [`appimage/${productName}_${version}_amd64.AppImage`, 'amd64.AppImage'],
        [`deb/${productName}_${version}_amd64.deb`, 'amd64.deb'],
      ];

mkdirSync(out, { recursive: true });
for (const [from, suffix, optional] of files) {
  const source = join(bundle, from);
  if (!existsSync(source)) {
    if (optional) {
      continue;
    }
    console.error(`Fichier absent : ${source}`);
    process.exit(1);
  }
  const name = `${productName.replaceAll(' ', '.')}_${version}_${suffix}`;
  copyFileSync(source, join(out, name));
  if (existsSync(`${source}.sig`)) {
    copyFileSync(`${source}.sig`, join(out, `${name}.sig`));
  }
  console.log(name);
}
