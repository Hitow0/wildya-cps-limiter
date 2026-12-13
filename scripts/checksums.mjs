// Sommes SHA-256 des fichiers publiés (WCL-041), au format de `sha256sum` : un joueur peut les
// vérifier avec PowerShell (`Get-FileHash`), un mainteneur avec `sha256sum -c`.
//
//   node scripts/checksums.mjs write <dossier>    écrit <dossier>/SHA256SUMS.txt
//   node scripts/checksums.mjs verify <dossier>   revérifie chaque ligne ; échoue sur une somme
//                                                 différente, un fichier absent ou non listé

import { createHash } from 'node:crypto';
import { existsSync, readdirSync, readFileSync, statSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

const NAME = 'SHA256SUMS.txt';

function fail(message) {
  console.error(message);
  process.exit(1);
}

const sha256 = (file) => createHash('sha256').update(readFileSync(file)).digest('hex');
const published = (dir) =>
  readdirSync(dir)
    .filter((name) => name !== NAME && statSync(join(dir, name)).isFile())
    .sort();

const [command, dir] = process.argv.slice(2);
if (!dir || !existsSync(dir)) {
  fail('Usage : node scripts/checksums.mjs write|verify <dossier>');
}

if (command === 'write') {
  const files = published(dir);
  if (files.length === 0) {
    fail(`Aucun fichier dans ${dir}.`);
  }
  const lines = files.map((name) => `${sha256(join(dir, name))}  ${name}`);
  writeFileSync(join(dir, NAME), `${lines.join('\n')}\n`);
  console.log(lines.join('\n'));
} else if (command === 'verify') {
  const lines = readFileSync(join(dir, NAME), 'utf8').split(/\r?\n/).filter(Boolean);
  const listed = new Set();
  const errors = [];
  for (const line of lines) {
    const match = /^([0-9a-f]{64}) [ *]([^/\\]+)$/.exec(line);
    if (!match) {
      errors.push(`ligne invalide : ${line}`);
      continue;
    }
    const [, expected, name] = match;
    listed.add(name);
    const file = join(dir, name);
    if (!existsSync(file)) {
      errors.push(`${name} : absent`);
    } else if (sha256(file) !== expected) {
      errors.push(`${name} : somme différente`);
    } else {
      console.log(`${name} : OK`);
    }
  }
  for (const name of published(dir).filter((name) => !listed.has(name))) {
    errors.push(`${name} : absent de ${NAME}`);
  }
  if (lines.length === 0) {
    errors.push(`${NAME} est vide`);
  }
  if (errors.length > 0) {
    fail(`Sommes refusées :\n- ${errors.join('\n- ')}`);
  }
  console.log(`${listed.size} fichiers vérifiés.`);
} else {
  fail('Usage : node scripts/checksums.mjs write|verify <dossier>');
}
