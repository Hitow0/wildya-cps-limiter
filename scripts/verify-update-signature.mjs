// Vérifie la signature de mise à jour d'un installeur (WCL-040) comme l'application le fera :
// signature minisign (Ed25519 sur l'empreinte BLAKE2b-512 du fichier) par la clé publique de
// `tauri.conf.json`, commentaire de confiance signé lui aussi, et version signée égale à la
// version publiée (`requireSignedVersion`). La release échoue ici plutôt que chez les joueurs :
// une clé publique absente, ou une clé privée qui ne lui correspond pas, rendrait toutes les
// mises à jour refusées.
//
//   node scripts/verify-update-signature.mjs <installeur> <version> [--pubkey-file <fichier .pub>]
//
// La signature est lue dans `<installeur>.sig`. `--pubkey-file` remplace la clé de
// `tauri.conf.json` (essai local avec une clé jetable).

import { createHash, createPublicKey, verify } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { basename } from 'node:path';

const args = process.argv.slice(2);
const flag = args.indexOf('--pubkey-file');
const pubkeyFile = flag >= 0 ? args.splice(flag, 2)[1] : null;
const [installer, version] = args;
if (!installer || !version || (flag >= 0 && !pubkeyFile)) {
  console.error(
    'Usage : node scripts/verify-update-signature.mjs <installeur> <version> [--pubkey-file <.pub>]',
  );
  process.exit(1);
}

function fail(message) {
  console.error(`${basename(installer)} : ${message}`);
  process.exit(1);
}

/** Lignes d'un fichier minisign, transmis en base64 par Tauri (clé publique et `.sig`). */
function minisignLines(base64, what) {
  const text = Buffer.from(base64.trim(), 'base64').toString('utf8');
  const lines = text.split(/\r?\n/).filter((line) => line.length > 0);
  if (lines.length < 2 || !lines[0].startsWith('untrusted comment:')) {
    fail(`${what} illisible.`);
  }
  return lines;
}

/** Clé publique Ed25519 brute (32 octets) vers un objet clé de Node. */
function ed25519(raw) {
  const spki = Buffer.concat([Buffer.from('302a300506032b6570032100', 'hex'), raw]);
  return createPublicKey({ key: spki, format: 'der', type: 'spki' });
}

let pubkey;
if (pubkeyFile) {
  pubkey = readFileSync(pubkeyFile, 'utf8');
} else {
  const conf = JSON.parse(
    readFileSync(new URL('../apps/desktop/src-tauri/tauri.conf.json', import.meta.url), 'utf8'),
  );
  pubkey = conf.plugins?.updater?.pubkey ?? '';
}
if (!pubkey.trim()) {
  fail(
    'clé publique de mise à jour absente de tauri.conf.json (plugins.updater.pubkey) : ' +
      "l'application refuserait toutes les mises à jour.",
  );
}
const keyBytes = Buffer.from(minisignLines(pubkey, 'Clé publique')[1], 'base64');
if (keyBytes.length !== 42 || keyBytes.toString('latin1', 0, 2) !== 'Ed') {
  fail('clé publique minisign invalide.');
}
const keyId = keyBytes.subarray(2, 10);
const key = ed25519(keyBytes.subarray(10));

let sig;
try {
  sig = readFileSync(`${installer}.sig`, 'utf8');
} catch {
  fail(`signature ${basename(installer)}.sig absente.`);
}
const lines = minisignLines(sig, 'Signature');
if (lines.length !== 4 || !lines[2].startsWith('trusted comment: ')) {
  fail('signature minisign incomplète.');
}
const sigBytes = Buffer.from(lines[1], 'base64');
if (sigBytes.length !== 74) {
  fail('signature minisign invalide.');
}
const algorithm = sigBytes.toString('latin1', 0, 2);
if (!sigBytes.subarray(2, 10).equals(keyId)) {
  fail(
    'signée par une autre clé que celle de tauri.conf.json : ' +
      'TAURI_SIGNING_PRIVATE_KEY ne correspond pas à la clé publique embarquée.',
  );
}
const signature = sigBytes.subarray(10);
const file = readFileSync(installer);
// « ED » : empreinte BLAKE2b-512 signée (Tauri) ; « Ed » : fichier signé tel quel.
const message =
  algorithm === 'ED'
    ? createHash('blake2b512').update(file).digest()
    : algorithm === 'Ed'
      ? file
      : fail(`algorithme de signature inconnu : ${algorithm}.`);
if (!verify(null, message, key, signature)) {
  fail('signature refusée : le fichier a été modifié depuis sa signature.');
}
const trusted = lines[2].slice('trusted comment: '.length);
const global = Buffer.from(lines[3], 'base64');
if (!verify(null, Buffer.concat([signature, Buffer.from(trusted, 'utf8')]), key, global)) {
  fail('commentaire de confiance modifié.');
}
const signed = /(?:^|\t)version:([^\t]+)/.exec(trusted)?.[1];
if (signed !== version) {
  fail(`version signée ${signed ?? 'absente'}, attendu ${version}.`);
}
console.log(`${basename(installer)} : signature de mise à jour valide, version ${version}.`);
