# Algorithme CPS

> **Spécification de `crates/cps-engine`.** Décisions D3, D4 et D11 de l'[ADR-001](../adr/ADR-001.md). Toute divergence entre ce document et le code est un bug de l'un des deux.

Le joueur choisit **un mode parmi deux** : Smart CPS plafonne les CPS, Debounce ignore les appuis trop rapprochés. Les deux ne se combinent pas.

## Définitions

| Terme | Définition |
| --- | --- |
| Appui | Un événement « bouton enfoncé » d'un bouton filtré, dans le périmètre, qui ne vient pas d'un logiciel. |
| Relâchement | Un événement « bouton relâché » du même bouton. Il n'est jamais compté ni bloqué. |
| CPS à l'instant t | Nombre d'appuis dont l'horodatage est dans l'intervalle ]t − 1000 ms, t]. |
| Cliqués, transmis, retirés | Les trois CPS affichés : tous les appuis, ceux que le jeu a reçus, ceux qui ont été supprimés. |
| Front | Dernier appui transmis, ou relâchement d'un appui transmis, du même bouton. Sert au debounce. |

Le bouton gauche et le bouton droit ont chacun leur état : ils ne se gênent jamais.

## Réglages

| Réglage | Bornes | Par défaut |
| --- | --- | --- |
| Mode | Smart CPS, Debounce | Smart CPS |
| Limite N (Smart CPS) | 10 à 20 CPS | 18 |
| Écart minimal d (Debounce) | 0 à 20 ms | 10 ms dans l'application |

Sous 10 CPS, une limite n'apporte rien en jeu. Au-delà de 20, le serveur sanctionne.

## Smart CPS

Deux garanties, dans cet ordre :

1. **Rien n'est retiré tant que le joueur n'a pas dépassé sa limite.** Le compte porte sur ses propres appuis de la dernière seconde, pas sur les appuis transmis. N appuis ou moins : tout passe, même deux clics à 5 ms d'écart.
2. **L'épée ne s'arrête pas.** Au-dessus de la limite, un appui passe toujours si le dernier transmis date de 200 ms ou plus. L'animation d'un coup dure 6 ticks, soit 300 ms, en 1.8.9 (`EntityLivingBase.getArmSwingAnimationEnd`) : le coup suivant arrive avant qu'elle finisse.

Le reste ne sert qu'à choisir quels appuis en trop retirer :

- la limite est atteinte (N appuis déjà transmis dans la seconde) : l'appui est retiré ;
- sinon, un seau de 3 jetons rempli à N jetons par seconde étale les appuis transmis : seau vide, l'appui est retiré.

Chaque appui transmis consomme un jeton. Sans le seau, les N premiers appuis de la seconde passeraient tous, puis plus rien avant la seconde suivante.

## Debounce

Un appui à moins de d ms du front est retiré. Un appui retiré n'est pas un front, et son relâchement non plus : le jeu ne les a pas vus. Des clics rapides et longs ne sont donc jamais tous pris pour des rebonds.

À 0 ms, rien n'est retiré. Le debounce ne plafonne pas les CPS : l'application prévient quand plus de 20 CPS passent.

## Ordre des décisions

```mermaid
flowchart TD
  A["Appui à l'instant t<br/>ajouté aux appuis cliqués<br/>seau rempli"] --> M{"Mode ?"}
  M -->|Debounce| D{"t − front < d ?"}
  D -->|oui| BD["Retiré · trop proche"]
  D -->|non| P["Transmis<br/>ajouté aux transmis, front ← t<br/>un jeton consommé"]
  M -->|Smart CPS| U{"Plus de N appuis cliqués<br/>dans la seconde ?"}
  U -->|non| P
  U -->|oui| H{"Dernier transmis à 200 ms ou plus<br/>et moins de 20 transmis ?"}
  H -->|oui| P
  H -->|non| W{"N transmis dans la seconde ?"}
  W -->|oui| BW["Retiré · limite atteinte"]
  W -->|non| T{"Moins d'un jeton ?"}
  T -->|oui| BT["Retiré · en trop dans une rafale"]
  T -->|non| P

  R["Relâchement à l'instant t"] --> RP["Transmis<br/>front ← t si son appui a été transmis"]
```

## Pseudo-code

```rust
// Aucun appel système, aucune allocation : t est fourni par l'appelant, en ms.
fn on_press(&mut self, t: f64) -> Reason {
    self.detected.push(t);
    self.tokens = (self.tokens + (t - self.tokens_at) * n / 1000.0).min(3.0);
    self.tokens_at = t;

    let reason = match mode {
        Mode::Debounce if t - self.last_edge < debounce_ms => Reason::Bounce,
        Mode::Debounce => Reason::Passed,
        Mode::Smart => self.smart(t),
    };
    self.press_blocked = reason.is_blocked();
    if !self.press_blocked {
        self.passed.push(t);
        self.tokens = (self.tokens - 1.0).max(0.0);
        self.last_edge = t;
    }
    reason
}

fn smart(&self, t: f64) -> Reason {
    if self.detected.count(t) <= n {
        return Reason::Passed; // le joueur n'a pas dépassé sa limite
    }
    let full = self.passed.count(t) >= n;
    if t - self.last_pass() >= 200.0 && self.passed.count(t) < 20 {
        return if full { Reason::KeptSwinging } else { Reason::Passed };
    }
    if full {
        Reason::Limit
    } else if self.tokens < 1.0 {
        Reason::Spread
    } else {
        Reason::Passed
    }
}

fn on_release(&mut self, t: f64) {
    if !self.press_blocked {
        self.last_edge = t;
    }
}
```

Les deux fenêtres et le seau suivent aussi en mode Debounce : un passage en Smart CPS tient compte de la dernière seconde.

### Structures de données

Chaque bouton garde deux anneaux de 32 instants (appuis cliqués, appuis transmis). Demander « y a-t-il au moins k appuis dans la seconde ? » revient à lire le k-ième en partant du dernier : le coût ne dépend pas de la cadence, et rien n'est alloué. Le compte affiché plafonne à 32.

## Exemples

Ces exemples sont des tests (`crates/cps-engine/src/limiter.rs`).

### Smart CPS, limite 18

Un appui toutes les 30 ms, soit 33 CPS :

| t (ms) | Cliqués | Déjà transmis | Dernier transmis | Décision |
| --- | --- | --- | --- | --- |
| 0 à 510 | 1 à 18 | 0 à 17 | 30 ms | Transmis : la limite n'est pas dépassée |
| 540 | 19 | 18 | 30 ms | Retiré · limite atteinte |
| 690 | 24 | 18 | 180 ms | Retiré · limite atteinte |
| 720 | 25 | 18 | 210 ms | Transmis pour ne pas arrêter l'épée |
| 930 | 32 | 19 | 210 ms | Transmis pour ne pas arrêter l'épée |

À 930 ms, 20 appuis sont passés dans la seconde : c'est le maximum possible, jamais dépassé.

### Debounce, 10 ms

| t (ms) | Événement | Décision |
| --- | --- | --- |
| 0 | Appui | Transmis, front ← 0 |
| 4 | Appui (rebond) | Retiré · trop proche (4 < 10) |
| 6 | Relâchement de l'appui retiré | Transmis, le front ne bouge pas |
| 12 | Appui | Transmis (12 ≥ 10), front ← 12 |
| 40 | Relâchement | Transmis, front ← 40 |
| 45 | Appui (rebond du relâchement) | Retiré · trop proche (5 < 10) |
| 80 | Appui | Transmis |

## Limites connues

- **Un dépassement de 1 à 3 CPS est possible.** Garder l'épée en mouvement peut faire passer un appui alors que N sont déjà transmis. Le total ne dépasse jamais 20 par seconde.
- **À 19 et 20, l'épée peut marquer un arrêt.** Il reste trop peu de marge sous le serveur pour le garantir à toute cadence, au-delà de 28 CPS cliqués environ. L'application le dit sous le curseur. De 10 à 18, les tests vérifient chaque cadence régulière de 11 à 40 CPS : aucun trou n'atteint 300 ms.
- **Célérité II** raccourcit l'animation à 4 ticks (200 ms), au lieu de 6 : un trou de 200 à 300 ms peut alors se voir.
- **Un debounce haut coupe de vrais clics.** Deux doigts peuvent reposer le bouton quelques millisecondes après l'avoir relâché ([mesures](#mesures)).

## Cas limites

| Cas | Comportement |
| --- | --- |
| Limite abaissée en pleine rafale | S'applique à l'appui suivant. Rien n'est retiré du passé. |
| Passage de Debounce à Smart CPS | La dernière seconde est déjà comptée : pas de rafale au-dessus de la limite. |
| Appui exactement à t − 1000 | Hors de la fenêtre (borne exclue). La règle exacte du serveur est la question Q2 ; la marge par défaut couvre l'écart. |
| Rebond pendant un appui maintenu | Le second appui est retiré, mais le relâchement intermédiaire est passé : le jeu voit le bouton relâché (risque R10). |
| Relâchement d'un appui retiré | Transmis sous Windows et macOS, sans effet dans Minecraft (T6). Sous Linux, le noyau l'ignore : la souris recréée n'a jamais enfoncé ce bouton. |
| Appui fabriqué par un logiciel | Ni compté ni filtré (D4). |
| Hors périmètre | Aucune décision, rien n'est compté. |
| Sortie de veille de Windows | État remis à zéro. |
| Changement d'heure système | Sans effet : horloge monotone. |

## Mesures

**Vrais clics.** Des clics physiques en jeu (Lunar 1.8.9), enregistrés par le prototype, sont rejoués à chaque test (`crates/cps-engine/tests/real_clicks.rs`) :

- butterfly jusqu'à 18 CPS, limite 18 : 0 appui retiré sur 489 ;
- à vitesse réelle et accélérés jusqu'à ×1,5, à chaque limite de 10 à 20 : aucun appui retiré à 200 ms ou plus du dernier transmis, sauf si 20 sont déjà passés ; jamais plus de 20 transmis par seconde ;
- mode Debounce sur le même butterfly : 0 appui retiré de 0 à 4 ms, 17 (3,5 %) à 10 ms, 62 (12,7 %) à 15 ms et 96 (19,6 %) à 20 ms, sans jamais deux de suite. Une seule souris, un seul joueur.

**Simulation.** Butterfly synthétique de 22 CPS en moyenne pendant 2 minutes, limite 18 : 17,4 CPS transmis en moyenne et jamais moins de 16 sur une seconde. Ce chiffre vient d'un calcul, pas d'une partie.

L'algorithme précédent lissait aussi près de la limite, avec un écart minimal d'un demi-tick. Ses mesures restent dans [PROTOTYPE.md](../development/PROTOTYPE.md) et dans l'historique de l'ADR ; ses règles ont été retirées le 22 décembre 2026 parce qu'elles supprimaient des clics sous la limite.
