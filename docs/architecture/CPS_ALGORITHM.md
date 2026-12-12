# Algorithme CPS

> **Spécification de `crates/cps-engine`.** Décisions D3, D4 et D11 de l'[ADR-001](../adr/ADR-001.md). Le comportement est celui de la maquette validée (planche « Algorithme ») ; toute divergence entre ce document et le code est un bug de l'un des deux.

## Définitions

| Terme | Définition |
| --- | --- |
| Appui | Un événement « bouton enfoncé » (`WM_LBUTTONDOWN`, `WM_RBUTTONDOWN`) d'un bouton limité, dans le périmètre, non injecté. |
| Relâchement | Un événement « bouton relâché » du même bouton. Il n'est jamais compté ni bloqué. |
| CPS à l'instant t | Nombre d'appuis dont l'horodatage est dans l'intervalle ]t − 1000 ms, t]. |
| Détectés, transmis, bloqués | Les trois CPS affichés : tous les appuis, ceux qui ont atteint le jeu, ceux qui ont été supprimés. |
| Tick | Pas de simulation du jeu : 50 ms, soit 20 par seconde. Une seconde glissante couvre 20 ticks. |
| Front | Dernier appui non rejeté par le debounce, ou dernier relâchement, du même bouton. Sert au debounce. |

Chaque bouton limité a son propre état (fenêtre, front, seau de lissage). Le clic gauche et le clic droit ne se partagent pas leur limite.

## Réglages

| Réglage | Valeurs | Défaut |
| --- | --- | --- |
| Mode | Smart, No Debounce | Smart |
| Limite N | 1 à 20 | 18 |
| Lissage | Désactivé, Standard, Fort | Standard (Q1) |
| Debounce | 0 à 10 ms | 0 |

## Règles

Trois garanties, sans exception :

1. **Rien n'est retardé.** La décision est prise dans le callback, sur l'appui lui-même : transmis maintenant ou jamais.
2. **Rien n'est ajouté.** Le moteur ne fabrique, ne rejoue et ne met en file aucun clic.
3. **Les relâchements passent toujours.** Un bouton ne peut pas rester enfoncé à cause du limiteur.

### Décision sur un appui à l'instant t

En mode **No Debounce** : transmis. L'appui est quand même ajouté à la fenêtre et devient le dernier transmis et le front, pour qu'un retour en mode Smart tienne compte de la dernière seconde (limite, demi-tick et debounce).

En mode **Smart**, dans cet ordre :

| Ordre | Test | Si vrai | Raison affichée |
| --- | --- | --- | --- |
| 1 | Debounce > 0 et t − front < debounce | Bloqué, le front ne bouge pas | Rebond |
| 2 | — | front ← t | — |
| 3 | — | Le seau de lissage se remplit du temps écoulé | — |
| 4 | Au moins N appuis transmis dans ]t − 1000, t] | Bloqué | Limite atteinte |
| 5 | Lissage actif, au moins N − 3 appuis transmis dans ]t − 1000, t], et t − dernier transmis < 25 ms | Bloqué | Même tick |
| 6 | Lissage actif, au moins N − 3 appuis transmis dans ]t − 1000, t], et seau < 1 jeton | Bloqué | Rafale trop serrée |
| 7 | — | Transmis : un jeton consommé si le lissage est actif (le seau ne descend pas sous 0), t ajouté à la fenêtre, dernier transmis ← t | — |

### Décision sur un relâchement à l'instant t

Transmis. Si le debounce est actif, front ← t : un appui qui suit de trop près un relâchement est un rebond de relâchement.

### Lissage

La fenêtre seule garantit la limite, mais elle laisse passer les N premiers appuis d'une rafale puis bloque tout jusqu'à ce que le plus ancien sorte de la fenêtre : un long trou en fin de seconde. Et deux appuis transmis dans le même tick consomment deux places de la limite pour un seul effet en jeu.

Le lissage ajoute deux règles, pensées pour les ticks de 50 ms :

- **Demi-tick** : un appui à moins de 25 ms du dernier transmis tomberait probablement dans le même tick. Il est bloqué.
- **Seau de jetons** : le seau se remplit à 0,95 × N jetons par seconde, jusqu'à un plafond (2 en Standard, 1,5 en Fort). Un appui transmis consomme un jeton. Le seau autorise une courte rafale, puis cale le rythme juste sous la limite.

| Lissage | Plafond du seau | Demi-tick | Effet |
| --- | --- | --- | --- |
| Désactivé | — | Non | Fenêtre seule |
| Standard | 2 jetons | Oui | Un appui par tick autant que possible, sans long trou |
| Fort | 1,5 jeton | Oui | Plus régulier, plus de marge, quelques ticks sans appui |

Le seau est plein au démarrage. Un changement de lissage s'applique à l'appui suivant (le seau est ramené au nouveau plafond).

**Seuil d'activation.** Les deux règles n'agissent qu'à partir de N − 3 appuis transmis dans la seconde (15 pour une limite de 18 ; dès le premier appui si N ≤ 3). Sous ce seuil, tout appui passe : un joueur qui respecte la limite ne perd rien. Le seau continue de suivre le rythme (un jeton par appui transmis, plancher à 0), pour que le lissage parte du bon état quand le seuil est atteint. Raison : en jeu, sans ce seuil, la règle du demi-tick retirait 10 % des clics d'un butterfly qui ne dépassait jamais la limite (mesures ci-dessous).

## Algorithme de limitation

```mermaid
flowchart TD
  A["Appui à l'instant t"] --> M{"Mode No Debounce ?"}
  M -->|oui| PassND["Transmis<br/>ajouté à la fenêtre"]
  M -->|non| D{"Debounce > 0<br/>et t − front < debounce ?"}
  D -->|oui| BD["Bloqué · rebond"]
  D -->|non| F["front ← t<br/>remplir le seau"]
  F --> W{"N appuis transmis<br/>dans la dernière seconde ?"}
  W -->|oui| BW["Bloqué · limite atteinte"]
  W -->|non| S{"Lissage actif et<br/>au moins N − 3 transmis ?"}
  S -->|non| Pass["Transmis<br/>ajouté à la fenêtre<br/>jeton consommé si lissage"]
  S -->|oui| G{"t − dernier transmis < 25 ms ?"}
  G -->|oui| BG["Bloqué · même tick"]
  G -->|non| T{"Seau < 1 jeton ?"}
  T -->|oui| BT["Bloqué · rafale trop serrée"]
  T -->|non| Pass2["Transmis<br/>jeton consommé, ajouté à la fenêtre"]

  R["Relâchement à l'instant t"] --> RP["Transmis<br/>front ← t"]
```

## Pseudo-code

```rust
// Aucun appel système, aucune allocation : t est fourni par l'appelant (QPC, en ms).
fn on_press(&mut self, t: f64) -> Decision {
    if self.mode == Mode::NoDebounce {
        // Tout passe, mais l'état suit : un retour en Smart tient compte de la dernière seconde.
        self.last_edge = t;
        self.window.push(t);
        self.last_pass = t;
        return Decision::Pass;
    }
    if self.debounce_ms > 0.0 && t - self.last_edge < self.debounce_ms {
        return Decision::Block(Reason::Bounce);
    }
    self.last_edge = t;
    let cap = self.smoothing.bucket_cap(); // 0, 2.0 ou 1.5
    if cap > 0.0 {
        let rate = 0.95 * self.limit as f64 / 1000.0;
        self.tokens = (self.tokens + (t - self.tokens_at) * rate).min(cap);
    }
    self.tokens_at = t;
    if self.window.count_since(t - 1000.0) >= self.limit {
        return Decision::Block(Reason::Window);
    }
    // Le lissage n'agit que près de la limite : au moins N − 3 appuis transmis dans la seconde.
    let smoothing = cap > 0.0 && self.window.count_since(t - 1000.0) >= self.limit.saturating_sub(3);
    if smoothing && t - self.last_pass < 25.0 {
        return Decision::Block(Reason::SameTick);
    }
    if smoothing && self.tokens < 1.0 {
        return Decision::Block(Reason::Rate);
    }
    if cap > 0.0 {
        self.tokens = (self.tokens - 1.0).max(0.0);
    }
    self.window.push(t);
    self.last_pass = t;
    Decision::Pass
}

fn on_release(&mut self, t: f64) -> Decision {
    self.last_edge = t;
    Decision::Pass
}
```

### Fenêtre en temps constant

La fenêtre est un anneau de 32 horodatages préalloué (au moins la limite maximale, 20). « Au moins N appuis transmis dans ]t − 1000, t] » équivaut à « le N-ième appui transmis le plus récent date de moins de 1000 ms ». Le test lit une seule case de l'anneau : pas de boucle de purge, temps constant quelle que soit la cadence.

## Exemples

### Fenêtre seule, limite 5

Appuis toutes les 100 ms, lissage désactivé, debounce 0.

| t (ms) | Transmis dans ]t − 1000, t] avant décision | Décision |
| --- | --- | --- |
| 0 à 400 | 0 à 4 | Transmis |
| 500 à 900 | 5 | Bloqué · limite atteinte |
| 1000 | 4 (l'appui de 0 est sorti) | Transmis |
| 1100 | 4 (celui de 100 est sorti) | Transmis |

Sur toute fenêtre d'une seconde, 5 appuis transmis au plus. Le trou de 400 à 1000 ms est celui que le lissage évite.

### Lissage Standard, limite 18

Butterfly régulier, un appui toutes les 30 ms (33 CPS). Le seau se remplit de 0,0171 jeton par ms (0,95 × 18 / 1000). Les 15 premiers appuis, de 0 à 420 ms, passent tous : le lissage n'agit qu'à partir de 15 appuis transmis. Ils vident le seau.

| t (ms) | Appuis transmis dans la seconde | Seau avant décision | Écart au dernier transmis | Décision |
| --- | --- | --- | --- | --- |
| 450 | 15 | 0,513 | 30 | Bloqué · rafale trop serrée |
| 480 | 15 | 1,026 | 60 | Transmis (seau 0,026) |
| 510 | 16 | 0,539 | 30 | Bloqué · rafale trop serrée |
| 540 | 16 | 1,052 | 60 | Transmis (seau 0,052) |
| 570 | 17 | 0,565 | 30 | Bloqué · rafale trop serrée |
| 600 | 17 | 1,078 | 60 | Transmis (seau 0,078) |
| 630 | 18 | 0,591 | 30 | Bloqué · limite atteinte |

Près de la limite, un appui sur deux passe, toutes les 60 ms : environ un tick sur un, sans long trou. La cadence moyenne converge vers 0,95 × 18 = 17,1 CPS.

### Demi-tick

Lissage Standard, près de la limite (au moins N − 3 appuis transmis dans la seconde). Appui transmis à t = 0, appui suivant à t = 18 : moins de 25 ms, bloqué (« même tick »). Appui suivant à t = 51 : transmis. Loin de la limite, l'appui de t = 18 serait passé.

### Debounce 4 ms

| t (ms) | Événement | Décision |
| --- | --- | --- |
| 0 | Appui | Transmis, front ← 0 |
| 2 | Appui (rebond) | Bloqué · rebond (2 < 4) |
| 30 | Relâchement | Transmis, front ← 30 |
| 32 | Appui (rebond du relâchement) | Bloqué · rebond (2 < 4) |
| 80 | Appui | Transmis |

## Cas limites

| Cas | Comportement |
| --- | --- |
| Limite abaissée en pleine rafale | La fenêtre contient déjà plus d'appuis que la nouvelle limite : tout appui est bloqué jusqu'à ce qu'elle redescende. Rien n'est retiré du passé. |
| Limite relevée | Effet sur l'appui suivant. |
| Passage en No Debounce puis retour en Smart | La fenêtre a continué d'enregistrer les appuis transmis : pas de rafale au-dessus de la limite au retour. |
| Appui exactement à t − 1000 | Hors de la fenêtre (borne exclue). La règle exacte du serveur est la question Q2 ; la marge par défaut couvre l'écart. |
| Debounce plus long que l'écart butterfly | Des appuis volontaires sont supprimés. L'aide de l'écran le dit ; défaut à 0. |
| Rebond à l'appui pendant un maintien | Le second appui est bloqué mais le relâchement intermédiaire est passé : le jeu voit le bouton relâché (risque R10). |
| Relâchement d'un appui bloqué | Transmis. Sans effet attendu en jeu, à vérifier (T6). |
| Appui injecté par un logiciel | Ni compté ni filtré (D4). |
| Hors périmètre | Aucune décision, rien n'est ajouté à la fenêtre. |
| Sortie de veille de Windows | État remis à zéro : fenêtre vide, seau plein. |
| Cadence extrême (macro, souris défectueuse) | Décision en temps constant ; la fenêtre ne grossit pas au-delà de son anneau. |
| Changement d'heure système | Sans effet : horloge monotone. |

## Mesures de simulation

Flux synthétiques (butterfly et rafales, 8 graines, 5 décalages de ticks, limite 18), simulés hors du jeu avec un lissage qui agissait dès le premier appui. Ce sont des estimations pour choisir les réglages, **pas des mesures en jeu** : le test T10 les confirmera ou non.

| Politique | CPS transmis | Ticks avec un appui par s | Appuis en double par s | Plus long trou |
| --- | --- | --- | --- | --- |
| Fenêtre seule | 17,59 | 13,77 | 3,81 | 9 ticks |
| Seau 2 à 0,95 × N | 17,06 | 15,32 | 1,74 | 2 ticks |
| Standard (seau 2 + demi-tick) | 16,69 | 15,30 | 1,39 | 2 ticks |
| Fort (seau 1,5 + demi-tick) | 15,74 | 14,81 | 0,93 | — |
| Écart minimal de 50 ms seul | 13,17 | 13,17 | 0 | — |

Sur toutes les séquences, le maximum d'appuis transmis sur 20 ticks consécutifs n'a jamais dépassé N.

Lecture : le Standard transmet à peine moins (16,7 contre 17,6 CPS) mais touche plus de ticks (15,3 contre 13,8) et divise par près de 3 les appuis gaspillés dans un même tick. L'écart minimal de 50 ms (un appui par tick au plus) a été écarté : il coûte plus de 4 CPS.

### Mesures sur de vrais clics

Clics physiques en jeu (Lunar 1.8.9), enregistrés par le prototype puis rejoués dans l'algorithme. Le rejeu retrouve exactement les décisions prises en jeu (même nombre d'appuis transmis). Détail : [PROTOTYPE.md](../development/PROTOTYPE.md).

| Cas | Sans lissage | Standard dès le premier appui | Standard près de la limite |
| --- | --- | --- | --- |
| Butterfly jusqu'à 18 CPS, limite 18 : appuis transmis | 100 % | 90,2 % | 99,6 % |
| Clics des trois premiers tests accélérés ×1,5 (jusqu'à 25 CPS), limite 18 : appuis transmis | 91,3 % | 82,1 % | 85,9 % |
| Idem : pause entre deux coups quand des appuis sont bloqués, 95e centile | 188 ms | 109 ms | 118 ms |
| Butterfly jusqu'à 19 CPS, limite 12 (mesuré en jeu avec la règle retenue) : pause, 95e centile | 203 ms | 171 ms | 171 ms |

Debounce sur le même butterfly (jusqu'à 18 CPS, limite 18, sans lissage pour isoler le debounce, une seule souris et un seul joueur), rejoué dans le moteur : aucun appui coupé de 0 à 4 ms ; 1 à 5 ms, 2 à 6 ms, 7 à 7 ms, 8 à 8 ms, 10 à 9 ms, 17 sur 489 (3,5 %) à 10 ms. Ce rejeu est un test de `cps-engine` (`tests/real_clicks.rs`). Il ne remplace pas T9, qui compare deux ou trois souris.

Debounce et lissage : avec le lissage Standard, près de la limite, la règle du demi-tick bloque déjà les rebonds à l'appui (quelques ms) ; le debounce ne fait que les étiqueter « rebond ». Il est utile lissage désactivé, et contre les rebonds de relâchement.

## Statistiques affichées

| Indicateur | Calcul |
| --- | --- |
| CPS détectés, transmis, bloqués | Appuis de chaque catégorie dans ]t − 1000, t] ; les clics injectés n'y comptent pas |
| Fluidité | Sur 10 s : part des tranches de 50 ms (comptées depuis l'instant affiché) contenant au moins un appui détecté qui contiennent aussi au moins un appui transmis, en pour cent ; rien sans appui détecté |
| Régularité | Sur 10 s : écart-type des intervalles entre appuis transmis consécutifs, en ms, pauses de 300 ms et plus exclues ; rien sous 5 intervalles |
| Pic | CPS détectés maximal de la session, relevé à chaque appui |

Ces calculs sont faits par le thread de statistiques, jamais dans le hook (`cps_engine::Stats`, qui garde les appuis des 10 dernières secondes). Les formules sont celles de la maquette validée.
