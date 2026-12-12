# Prototype du moteur d'entrée (WCL-021)

Code jetable de l'étape 4 : il répond aux questions de l'[ADR-001](../../docs/adr/ADR-001.md#prototype-technique-étape-4) avant d'écrire le vrai moteur. Il ne sera pas livré. Résultats mesurés : [PROTOTYPE.md](../../docs/development/PROTOTYPE.md).

Deux binaires, une bibliothèque :

| Élément | Rôle |
| --- | --- |
| `src/limiter.rs` | Décision pure (fenêtre glissante, demi-tick, seau de jetons, debounce), testée sans Windows. |
| `src/win/` | Hook `WH_MOUSE_LL` sur son propre thread, horloge QPC, file sans verrou vers un collecteur, périmètre (fenêtre au premier plan), chien de garde Raw Input. |
| `wcl-probe` | Pour les tests manuels : installe le hook, applique un mode, affiche les CPS en direct et un résumé, écrit un CSV. |
| `wcl-bench` | Banc automatique : envoie des clics simulés vers sa propre fenêtre de test et mesure blocage, Raw Input, temps dans le hook, retrait du hook. |

Garanties du prototype :

- `wcl-probe` ne fabrique aucun clic, ne bloque jamais le clavier, ne touche à aucun processus.
- Seul `wcl-bench` appelle `SendInput`. Ses événements portent la marque `0x5743_4C42` (« WCLB ») dans `dwExtraInfo` et sont dirigés vers sa propre fenêtre. Pendant le banc, seuls ces événements passent par la décision : tes vrais clics ne sont jamais bloqués.
- Aucune élévation, aucun service, aucune écriture dans le registre. Ctrl+C désinstalle le hook proprement.

## Compiler

La toolchain du prototype est `stable-x86_64-pc-windows-gnu` (installation sans droits administrateur). Le vrai moteur sera compilé avec MSVC, imposé par Tauri (WCL-009). `windows-sys` est fixé en 0.59 : à partir de 0.60, la cible GNU demande `dlltool`, absent de la toolchain GNU de rustup.

```powershell
cd prototype\input-probe
cargo test --release
cargo build --release
```

Les binaires sont dans `target\release\`.

## Banc automatique

Ne touche pas la souris pendant le banc : le curseur saute sur une petite fenêtre blanche en haut à gauche.

```powershell
.\target\release\wcl-bench.exe all
```

| Sous-commande | Durée | Ce qui est mesuré |
| --- | --- | --- |
| `block` | 3 s | Mode « tout bloquer », puis limite 5 : l'appui bloqué n'atteint pas la fenêtre, le relâchement si. Raw Input voit-il les appuis bloqués ? |
| `latency [--count N]` | 40 s pour 100 000 | T3 : temps passé dans le callback, p50 à max. Cohérence entre décisions et messages reçus. |
| `removal` | 2 s | T4 : le hook est retiré comme le ferait Windows ; le chien de garde doit le réinstaller. |
| `timeout` | 8 s | T4 bis : le callback dort 1,2 s. Fige la souris environ 1 s, trois fois. Non inclus dans `all`. |

## Tests manuels avec `wcl-probe`

```powershell
.\target\release\wcl-probe.exe --help
```

Le résumé de fin donne : appuis vus, transmis, bloqués et pourquoi, pics sur 1 s glissante, comptes Raw Input comparés au hook, temps dans le hook, réinstallations, processeur et mémoire, fenêtres vues au premier plan. Chaque événement est dans le CSV (séparateur `;`).

Le protocole de chaque test (T1, T2, T5 à T9) est dans [PROTOTYPE.md](../../docs/development/PROTOTYPE.md#tests-manuels). Les CSV restent sur ta machine : ne les commite pas.
