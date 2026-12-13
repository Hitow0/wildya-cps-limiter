// Notes d'une version, tirées de CHANGELOG.md (WCL-040) : la section `## [X.Y.Z]` jusqu'à la
// suivante, sans son titre. Échoue si la section manque ou si elle est vide : une release ne part
// pas sans notes.
//
//   node scripts/release-notes.mjs 1.0.0-rc.1

import { readFileSync } from 'node:fs';

const version = process.argv[2];
if (!version) {
  console.error('Usage : node scripts/release-notes.mjs <version>');
  process.exit(1);
}

const changelog = readFileSync(new URL('../CHANGELOG.md', import.meta.url), 'utf8').replace(/\r\n/g, '\n');
const heading = new RegExp(`^## \\[${version.replace(/[.+-]/g, '\\$&')}\\].*$`, 'm');
const start = heading.exec(changelog);
if (!start) {
  console.error(`CHANGELOG.md n'a pas de section ## [${version}].`);
  process.exit(1);
}
const rest = changelog.slice(start.index + start[0].length);
const next = /^## /m.exec(rest);
const notes = (next ? rest.slice(0, next.index) : rest).replace(/^\[[^\]]+\]: .*$/gm, '').trim();
if (!notes) {
  console.error(`La section ## [${version}] de CHANGELOG.md est vide.`);
  process.exit(1);
}
console.log(notes);
