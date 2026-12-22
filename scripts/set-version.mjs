// Change la version de l'application partout où check-versions.mjs la contrôle (WCL-042) :
// Cargo.toml de l'espace de travail, Cargo.lock, tauri.conf.json, package.json et
// package-lock.json de l'interface. Remplace le texte en place, sans reformater les fichiers,
// puis lance check-versions.mjs.
//
//   node scripts/set-version.mjs 1.0.0-rc.1

import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const SEMVER = /^\d+\.\d+\.\d+(-(beta|rc)\.\d+)?$/;
const next = process.argv[2];
if (!next || !SEMVER.test(next)) {
  console.error('Usage : node scripts/set-version.mjs X.Y.Z[-beta.N|-rc.N]');
  process.exit(1);
}

const url = (path) => new URL(`../${path}`, import.meta.url);

/** Remplace la seule correspondance de `pattern` (groupe 1 : la version) dans `path`. */
function replace(path, pattern) {
  const text = readFileSync(url(path), 'utf8');
  const matches = [...text.matchAll(new RegExp(pattern.source, `${pattern.flags}g`))];
  if (matches.length !== 1) {
    console.error(`${path} : ${matches.length} emplacements de version trouvés, 1 attendu.`);
    process.exit(1);
  }
  const [match] = matches;
  const start = match.index + match[0].lastIndexOf(match[1]);
  writeFileSync(url(path), text.slice(0, start) + next + text.slice(start + match[1].length));
}

replace('Cargo.toml', /\[workspace\.package\][^[]*?^version\s*=\s*"([^"]+)"/m);
for (const name of ['cps-engine', 'mouse-input', 'wcl-desktop']) {
  replace('Cargo.lock', new RegExp(`\\[\\[package\\]\\]\\r?\\nname = "${name}"\\r?\\nversion = "([^"]+)"`));
}
replace('apps/desktop/src-tauri/tauri.conf.json', /^ {2}"version": "([^"]+)"/m);
replace('apps/desktop/package.json', /^ {2}"version": "([^"]+)"/m);
replace('package-lock.json', /"apps\/desktop": \{\s*"name": "[^"]+",\s*"version": "([^"]+)"/);

execFileSync(process.execPath, [fileURLToPath(new URL('check-versions.mjs', import.meta.url))], {
  stdio: 'inherit',
});
