/**
 * Toutes les chaînes de l'interface, en français. Tutoiement, phrases courtes (DESIGN_SYSTEM.md,
 * « Ton »). Une autre langue sera un fichier de même forme (type {@link Messages}).
 */
export const fr = {
  app: {
    name: 'Wildya CPS Limiter',
    brand: 'WILDYA',
    product: 'CPS LIMITER',
    loading: 'Connexion au moteur…',
  },
  titleBar: {
    minimize: 'Réduire',
    maximize: 'Agrandir',
    maximizeOff: 'La fenêtre se redimensionne par ses bords ; le plein écran est désactivé.',
    close: 'Fermer la fenêtre (le limiteur reste actif dans la zone de notification)',
  },
  nav: {
    label: 'Navigation principale',
    dashboard: 'Tableau de bord',
    clicks: 'Clics',
    limiter: 'Limiteur',
    settings: 'Paramètres',
  },
  side: {
    off: { title: 'Désactivé', sub: 'Souris non filtrée' },
    idle: { title: 'En veille', sub: 'Minecraft non détecté' },
    starting: { title: 'Démarrage', sub: 'Installation du hook' },
    error: { title: 'Erreur', sub: 'Souris non filtrée' },
    degraded: { title: 'Réinstallation', sub: 'Hook réinstallé' },
    noFilter: { title: 'Sans filtrage', sub: 'No Debounce' },
    limiting: 'Limitation',
    active: 'Actif',
    smartSub: (limit: number) => `Smart · ${String(limit)} CPS max`,
    cps: 'CPS',
  },
  dashboard: {
    sessionClock: (duration: string) => `Session · ${duration}`,
    head: {
      off: 'Limiteur désactivé · la souris fonctionne normalement',
      starting: 'Démarrage du moteur…',
      error: "Le limiteur n'a pas pu démarrer · ta souris n'est pas filtrée",
      idle: "En attente de Minecraft · rien n'est filtré hors du jeu",
      unsupported: (version: string) =>
        `${version ? `Minecraft ${version}` : 'Cette version de Minecraft'} n'est pas prise en charge · rien n'est filtré`,
      degraded: 'Hook réinstallé · le filtrage reprend',
      global: 'Périmètre global',
      minecraft: (version: string) =>
        version ? `Minecraft ${version} au premier plan` : 'Minecraft au premier plan',
      smart: (limit: number) => `Smart CPS Limiter · ${String(limit)} CPS max`,
      noFilter: 'No Debounce · aucun filtrage',
    },
    cps: {
      title: 'CPS actuel · 1 s glissante',
      detected: 'détectés',
      passed: 'transmis',
      blocked: 'bloqués',
      yourLimit: (limit: number) => `Ta limite · ${String(limit)}`,
      server: 'Limite serveur · 20',
      summary: (detected: number, passed: number, blocked: number, pill: string) =>
        `Dernière seconde. Détectés : ${String(detected)}, transmis : ${String(passed)}, bloqués : ${String(blocked)}. ${pill}.`,
      note: {
        off: "Ta souris n'est ni observée ni filtrée. Active le limiteur pour retrouver la protection.",
        idle: 'Le filtrage démarre dès que Minecraft passe au premier plan.',
        unsupported:
          'Cette version lit la souris sans passer par Windows : le limiteur ne peut pas la filtrer. La V1 prend en charge la 1.8.9 et la 1.7.10.',
        starting: 'Installation du hook souris…',
        error: "Le hook souris n'a pas pu être installé : ta souris n'est pas filtrée.",
      },
      enable: 'Activer',
      scope: 'Changer de périmètre',
      retry: 'Réessayer',
    },
    pill: {
      off: 'Désactivé',
      idle: 'En veille',
      starting: 'Démarrage',
      error: 'Erreur',
      degraded: 'Réinstallation',
      over: 'Au-dessus de 20 CPS',
      noFilter: 'Aucun filtrage',
      limiting: 'Limitation en cours',
      under: 'Sous la limite',
      waiting: 'En attente de clics',
    },
    state: {
      title: 'État',
      minecraft: 'Minecraft',
      limiter: 'Limiteur',
      engine: 'Moteur',
      scope: 'Périmètre',
      notWatched: 'Non surveillé',
      detected: (version: string) => (version ? `Détecté · ${version}` : 'Détecté'),
      unsupported: (version: string) =>
        version ? `Non pris en charge · ${version}` : 'Non pris en charge',
      notDetected: 'Non détecté',
      off: 'Désactivé',
      idle: 'En veille',
      noFilter: 'Sans filtre',
      active: 'Actif',
      smart: (limit: number) => `Smart · ${String(limit)}`,
      running: 'Opérationnel',
      stopped: 'Arrêté',
      starting: 'Démarrage',
      error: 'Erreur',
      degraded: 'Réinstallation',
      admin: 'admin',
      minecraftOnly: 'Minecraft seul',
      global: 'Global',
      both: 'G + D',
      left: 'clic G',
      right: 'clic D',
      noButton: 'aucun bouton',
    },
    mode: {
      title: 'Mode',
      on: 'Activé',
      off: 'Désactivé',
      power: 'Limiteur activé',
      group: 'Mode de fonctionnement',
      smart: 'Smart CPS Limiter',
      noDebounce: 'No Debounce',
      smartHint: (limit: number) => `≤ ${String(limit)} CPS`,
      noDebounceHint: 'sans filtre',
      smartDesc: 'Plafond sur 1 s glissante. Aucun clic retardé, rejoué ni ajouté.',
      noDebounceDesc: 'Aucune protection : au-delà de 20 CPS, le serveur peut te sanctionner.',
    },
    limit: {
      title: 'Limite CPS',
      now: 'effet immédiat',
      inactive: 'inactive en No Debounce',
      max: 'CPS max',
      decrease: 'Diminuer la limite',
      increase: 'Augmenter la limite',
      range: 'Limite CPS, de 1 à 20',
      recommended: 'recommandé · 18',
    },
    session: {
      title: 'Session',
      reset: 'Réinitialiser',
      detected: 'Clics détectés',
      passed: 'Transmis',
      blocked: 'Bloqués',
      share: 'Part filtrée',
      fluidity: 'Fluidité (10 s)',
      fluidityHelp:
        'Part des ticks du jeu (50 ms) où tu as cliqué et où au moins un clic est passé, sur les 10 dernières secondes. Sous 90 %, des ticks ont perdu tous leurs clics.',
    },
    live: {
      title: 'Clics en direct · 6 s',
      hint: 'Survole une barre pour voir sa raison',
      detail: 'Voir le détail',
    },
  },
  timeline: {
    passed: 'Transmis',
    blocked: 'Bloqué',
    ignored: 'Ignoré',
    ignoredLegend: 'Ignoré (clic injecté)',
    now: 'maintenant',
    ago: (seconds: number) => `−${String(seconds)} s`,
    emptyOff: 'Limiteur désactivé : aucun clic observé.',
    emptyIdle: "En attente de Minecraft : rien n'est filtré ni enregistré hors du jeu.",
    empty: 'Aucun clic sur cette période.',
    summary: (seconds: number, passed: number, blocked: number, ignored: number) =>
      `Clics des ${String(seconds)} dernières secondes. Transmis : ${String(passed)}, bloqués : ${String(blocked)}, ignorés : ${String(ignored)}.`,
  },
  shortWhy: {
    passed: (transmitted: number, limit: number) =>
      `${String(transmitted)}/${String(limit)} sur 1 s`,
    unfiltered: 'sans filtre',
    limit: (limit: number) => `limite ${String(limit)} atteinte`,
    bounce: (debounce: string) => `rebond < ${debounce} ms`,
    sameTick: 'même tick',
    burst: 'lissage',
    injected: 'injecté',
  },
  tip: {
    click: (id: string) => `Clic #${id}`,
    gap: (ms: string) => `écart ${ms} ms`,
    release: 'Relâchement : toujours transmis',
  },
  why: {
    passed: (transmitted: number, limit: number) =>
      `Transmis : ${String(transmitted)} sur ${String(limit)} autorisés dans la dernière seconde.`,
    unfiltered: 'No Debounce : aucun filtrage, le clic passe tel quel.',
    limit: (limit: number) =>
      `Limite atteinte : ${String(limit)} clics déjà transmis dans la dernière seconde. Bloqué, pas retardé.`,
    bounce: (gap: string, debounce: string) =>
      `Debounce : ${gap} ms après l'appui ou le relâchement précédent, sous ton seuil de ${debounce} ms. Rebond probable, ignoré.`,
    sameTick: (gap: string) =>
      `Lissage : ${gap} ms après le dernier clic transmis, il tomberait sans doute dans le même tick (50 ms). Bloqué, pas retardé.`,
    burst: (every: number) =>
      `Lissage : rafale trop serrée pour le rythme permis (1 clic toutes les ${String(every)} ms en moyenne). Bloqué, pas retardé.`,
    injected: 'Clic injecté par un logiciel : jamais filtré ni compté comme physique.',
  },
  toast: {
    enabled: { title: 'Limiteur activé', sub: 'Le moteur reprend le filtrage.' },
    disabled: { title: 'Limiteur désactivé', sub: 'Hook retiré : ta souris est rendue à Windows.' },
    noDebounce: {
      title: 'No Debounce activé',
      sub: 'Plus aucune protection CPS : au-delà de 20, risque de sanction.',
    },
    smart: {
      title: 'Smart CPS Limiter activé',
      sub: (limit: number) => `Plafond à ${String(limit)} CPS, effet immédiat.`,
    },
    reset: {
      title: 'Statistiques réinitialisées',
      sub: "Le moteur garde sa fenêtre d'1 s : pas de rafale possible.",
    },
    refused: 'Réglage refusé',
    failed: "L'action a échoué",
  },
  pages: {
    dashboard: { title: 'Tableau de bord' },
    clicks: {
      title: 'Clics',
      subtitle: "Une barre = un appui physique. La pause fige l'affichage, pas le moteur.",
      span: 'Durée affichée',
      seconds: (s: number) => `${String(s)} s`,
      pause: 'Pause',
      resume: 'Reprendre',
      reset: 'Réinitialiser',
      kpi: {
        detected: 'Détectés',
        passed: 'Transmis',
        blocked: 'Bloqués',
        fluidity: 'Fluidité',
        regularity: 'Régularité',
        regularityHelp:
          'Écart type des intervalles entre clics transmis rapprochés (moins de 300 ms), sur 10 s. Plus il est bas, plus ton rythme est régulier.',
        peak: 'Pic session',
        cps: (n: number) => `${String(n)} CPS`,
        jitter: (ms: number) => `± ${String(ms)} ms`,
      },
      timeline: (span: string) => `Timeline détaillée · ${span}`,
      paused: 'En pause · le moteur filtre toujours',
      histogram: {
        title: 'Clics par seconde · 30 s',
        yourLimit: 'Ta limite',
        server: 'Serveur',
        summary: (peak: number, blockedSeconds: number) =>
          `Clics par seconde sur 30 s. Transmis au plus en une seconde : ${String(peak)}. Secondes avec des appuis bloqués : ${String(blockedSeconds)}.`,
        axis: ['−30 s', '−20 s', '−10 s', 'maintenant'],
      },
      journal: {
        title: 'Journal',
        filter: 'Filtre du journal',
        all: 'Tous',
        blocked: 'Bloqués',
        state: 'État',
        time: 'Heure',
        gap: 'Écart',
        reason: 'Raison',
        empty: 'Aucun clic à afficher.',
      },
    },
    limiter: {
      title: 'Limiteur',
      subtitle: "Chaque réglage s'applique tout de suite, même en pleine partie.",
    },
  },
  settings: {
    title: 'Paramètres',
    close: 'Fermer les paramètres',
    sections: 'Sections',
    tabs: {
      general: 'Général',
      behaviour: 'Comportement',
      stats: 'Statistiques',
      about: 'À propos',
    },
    theme: {
      label: 'Thème',
      desc: 'Sombre par défaut, comme le site.',
      dark: 'Sombre',
      light: 'Clair',
      system: 'Système',
    },
    about: {
      tagline: 'Garde tes clics sous la limite du serveur, en toute transparence.',
      version: 'Version',
      publisher: 'Éditeur',
      publisherValue: 'Wildya Network',
      website: 'Site officiel',
      websiteValue: 'www.wildya.fr',
    },
  },
} as const;

type Widen<T> = T extends string
  ? string
  : T extends (...args: infer A) => string
    ? (...args: A) => string
    : { readonly [K in keyof T]: Widen<T[K]> };

/** Forme d'un fichier de langue. */
export type Messages = Widen<typeof fr>;
