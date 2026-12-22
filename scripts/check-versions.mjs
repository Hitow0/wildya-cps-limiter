// Vérifie que la version de l'application est la même partout (WCL-038) : Cargo.toml de
// l'espace de travail, Cargo.lock, tauri.conf.json, package.json et package-lock.json de
// l'interface. Avec un tag en argument (`v1.0.0-rc.1`), vérifie aussi qu'il lui correspond.
//
//   node scripts/check-versions.mjs [vX.Y.Z]

import { readFileSync } from 'node:fs';

const read = (path) => readFileSync(new URL(`../${path}`, import.meta.url), 'utf8');
const SEMVER = /^\d+\.\d+\.\d+(-(beta|rc)\.\d+)?$/;

const workspace = /\[workspace\.package\][^[]*?^version\s*=\s*"([^"]+)"/ms.exec(read('Cargo.toml'));
const lock = read('Cargo.lock');
const crate = (name) =>
  new RegExp(`\\[\\[package\\]\\]\\nname = "${name}"\\nversion = "([^"]+)"`).exec(lock)?.[1];
const npmLock = JSON.parse(read('package-lock.json'));

const found = {
  'Cargo.toml [workspace.package]': workspace?.[1],
  'Cargo.lock cps-engine': crate('cps-engine'),
  'Cargo.lock mouse-input': crate('mouse-input'),
  'Cargo.lock wcl-desktop': crate('wcl-desktop'),
  'apps/desktop/src-tauri/tauri.conf.json': JSON.parse(read('apps/desktop/src-tauri/tauri.conf.json')).version,
  'apps/desktop/package.json': JSON.parse(read('apps/desktop/package.json')).version,
  'package-lock.json apps/desktop': npmLock.packages?.['apps/desktop']?.version,
};

const tag = process.argv[2];
if (tag !== undefined) {
  found[`tag ${tag}`] = tag.startsWith('v') ? tag.slice(1) : undefined;
}

const reference = found['apps/desktop/src-tauri/tauri.conf.json'];
const errors = [];
if (!reference || !SEMVER.test(reference)) {
  errors.push(`version de tauri.conf.json invalide : ${reference} (attendu X.Y.Z, X.Y.Z-beta.N ou X.Y.Z-rc.N)`);
}
for (const [where, version] of Object.entries(found)) {
  if (version !== reference) {
    errors.push(`${where} : ${version ?? 'absente'}, attendu ${reference}`);
  }
}

if (errors.length > 0) {
  console.error(`Versions différentes :\n- ${errors.join('\n- ')}`);
  process.exit(1);
}
console.log(`Version ${reference} partout (${Object.keys(found).length} emplacements).`);
