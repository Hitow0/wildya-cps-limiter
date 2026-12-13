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
    update: {
      none: { title: 'Limiteur à jour', sub: 'Aucune version plus récente publiée.' },
      found: (version: string) => `Version ${version} trouvée`,
      ready: "Téléchargée, signature vérifiée : elle s'installera quand tu quitteras le limiteur.",
      portable: 'Copie portable : télécharge-la depuis sa page.',
    },
    applied: {
      limit: (n: number) => ({
        title: `Limite à ${String(n)} CPS`,
        sub: 'Effet immédiat, même en pleine partie.',
      }),
      smoothing: (label: string) => ({
        title: `Lissage : ${label}`,
        sub: "S'applique à l'appui suivant.",
      }),
      debounce: (ms: number) =>
        ms === 0
          ? { title: 'Debounce désactivé', sub: "Aucun appui n'est ignoré pour sa proximité." }
          : { title: `Debounce à ${String(ms)} ms`, sub: 'Les rebonds plus courts sont ignorés.' },
      scope: (label: string) => ({ title: `Périmètre : ${label}`, sub: 'Effet immédiat.' }),
      button: (label: string, on: boolean) => ({
        title: `${label} ${on ? 'limité' : 'libre'}`,
        sub: on ? 'Ses appuis passent par le limiteur.' : 'Ses appuis passent sans filtre.',
      }),
      defaults: (c: { mode: string; limit: number; scope: string }) => ({
        title: 'Réglages par défaut rétablis',
        sub: `${c.mode === 'smart' ? 'Smart' : 'No Debounce'} · ${String(c.limit)} CPS · lissage Standard · ${c.scope === 'global' ? 'Global' : 'Minecraft uniquement'}.`,
      }),
      preferences: (title: string) => ({ title, sub: 'Préférence enregistrée.' }),
      launchDefault: (title: string) => ({
        title,
        sub: 'Au prochain lancement, et pour « Réglages par défaut ».',
      }),
      onOff: (label: string, on: boolean) => `${label} : ${on ? 'activé' : 'désactivé'}`,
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
      defaults: 'Réglages par défaut',
      activation: {
        title: 'Activation et mode',
        recommended: 'Recommandé',
        smartDesc: "Bloque les appuis au-delà de ta limite. Rien n'est retardé ni ajouté.",
        noDebounceDesc: 'Aucun filtrage logiciel. Les statistiques restent visibles.',
        warning:
          'No Debounce ne filtre rien : au-delà de 20 CPS, le serveur peut te sanctionner. Repasse en Smart pour rester protégé.',
      },
      limit: {
        recommended: (n: number) => `Valeur recommandée · ${String(n)}`,
        margin: (m: number) =>
          m > 0
            ? `CPS max · marge de ${String(m)} sous le serveur`
            : 'CPS max · aucune marge sous le serveur',
        inactive: "Inactive en No Debounce : rien n'est filtré.",
      },
      smoothing: {
        title: 'Lissage',
        group: 'Lissage des rafales',
        off: 'Désactivé',
        standard: 'Standard',
        strong: 'Fort',
        offDesc:
          "Seule la limite sur 1 s compte : une rafale passe d'un coup, puis plus rien jusqu'à la seconde suivante.",
        standardDesc:
          'Pensé pour les 20 ticks par seconde du jeu : un clic par tick autant que possible, sans long trou. Un peu moins de CPS transmis.',
        strongDesc:
          'Rythme plus régulier et plus de marge sous la limite, au prix de quelques ticks sans clic.',
      },
      debounce: {
        title: 'Debounce',
        range: 'Debounce, de 0 à 10 ms',
        bounces: (n: number) =>
          n === 0
            ? 'aucun rebond ignoré sur 30 s'
            : n === 1
              ? '1 rebond ignoré sur 30 s'
              : `${String(n)} rebonds ignorés sur 30 s`,
        value: (ms: number) => `${String(ms)} ms`,
        help: (ms: number) =>
          ms === 0
            ? "Désactivé : aucun appui n'est ignoré parce qu'il suit de près le précédent. Monte à 2–4 ms si ta souris double-clique toute seule."
            : `Ignore un appui à moins de ${String(ms)} ms du précédent, souvent un rebond de la souris. Trop haut, il coupe aussi des appuis butterfly.`,
      },
      trial: {
        title: "Zone d'essai",
        aside: 'hors statistiques de session',
        cta: 'Clique ici pour tester ta limite',
        sub: 'Mêmes réglages que dans le jeu, sans lancer Minecraft.',
        summary: (passed: number, blocked: number, limit: string) =>
          `${String(passed)} transmis · ${String(blocked)} bloqués sur 3 s · ${limit}`,
        limit: (n: number) => `limite ${String(n)}`,
        unfiltered: 'sans filtre',
        note: "Un appui bloqué n'est jamais retardé ni rejoué. Le relâchement passe toujours.",
        failed: "La zone d'essai ne répond pas",
      },
      scope: {
        title: 'Périmètre et boutons',
        group: "Périmètre d'application",
        minecraft: 'Minecraft uniquement',
        global: 'Global',
        globalDesc: 'Tes clics sont limités dans toutes les applications, sauf dans cette fenêtre.',
        detected: (process: string, version: string | null) =>
          `${process} · Minecraft${version ? ` ${version}` : ''}`,
        detectedSub: 'Détecté au premier plan',
        unsupported: (process: string) => `${process} · version non prise en charge`,
        unsupportedSub: "Rien n'est filtré : la V1 prend en charge 1.7.10 et 1.8.9.",
        absent: 'Minecraft non détecté au premier plan',
        absentSub: "Le limiteur reconnaît ta partie dès qu'elle passe devant.",
        left: 'Clic gauche',
        leftDesc: 'Attaque · limité par défaut',
        right: 'Clic droit',
        rightDesc: 'Placement de blocs, ponts',
      },
    },
  },
  banners: {
    stopped: {
      title: 'Filtrage arrêté',
      code: 'HOOK_LOST',
      text: "Windows a coupé l'écoute de la souris et la relance a échoué. Tes clics ne sont plus filtrés.",
      action: 'Relancer le filtrage',
    },
    uipi: {
      title: 'Minecraft tourne en administrateur',
      code: 'UIPI',
      text: 'Windows empêche le limiteur de voir ses clics. Relance Minecraft sans les droits administrateur, ou ouvre le limiteur en administrateur.',
      action: 'Relancer en administrateur',
      why: 'Pourquoi ?',
      whyText:
        "Windows isole les programmes lancés en administrateur : un programme ordinaire ne voit pas leurs clics. C'est une protection de Windows (UIPI), pas un réglage du limiteur. Pour la relance, Windows te demandera ton accord.",
    },
    restored: {
      title: 'Écoute souris rétablie',
      code: 'HOOK_RESTORED',
      text: (n: number) =>
        n === 1
          ? "Windows avait coupé l'écoute de la souris ; le limiteur l'a relancée tout seul. Entre-temps, quelques clics ont pu passer sans filtre."
          : `Windows a coupé l'écoute de la souris ${String(n)} fois depuis l'activation ; le limiteur l'a relancée à chaque fois. Entre-temps, quelques clics ont pu passer sans filtre.`,
      hide: 'Masquer',
    },
    injected: {
      title: 'Un autre outil injecte des clics',
      code: 'INJECTED',
      text: (n: number) =>
        `${n === 1 ? '1 clic injecté' : `${String(n)} clics injectés`} par un logiciel depuis 10 s. Ils ne sont ni comptés ni filtrés : le serveur, lui, les voit.`,
      see: 'Voir dans Clics',
      hide: 'Masquer',
    },
    update: {
      code: 'UPDATE',
      readyTitle: (version: string) => `Mise à jour ${version} prête`,
      ready:
        "Téléchargée, signature vérifiée. Elle s'installe quand tu quittes le limiteur, jamais pendant une partie.",
      portableTitle: (version: string) => `Version ${version} disponible`,
      portable:
        'Copie portable : télécharge la nouvelle version depuis sa page, puis remplace ce fichier.',
      restart: 'Redémarrer maintenant',
      notes: 'Notes de version',
      hide: 'Masquer',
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
    general: {
      autostart: 'Lancer au démarrage de Windows',
      autostartDesc: 'Démarre avec ta session, sans ouvrir la fenêtre.',
      tray: 'Réduire dans la zone de notification',
      trayDesc: 'Fermer la fenêtre garde le limiteur actif.',
      trayOffDesc: 'Fermer la fenêtre quitte le limiteur.',
      minimized: 'Lancer minimisé',
      minimizedDesc: 'Ouvre directement dans la zone de notification.',
      updates: 'Rechercher les mises à jour',
      updatesDesc:
        "Lit la dernière version publiée sur GitHub au lancement, puis toutes les 6 h. Rien n'est envoyé.",
      language: 'Langue',
      languageDesc: "L'interface est prête pour d'autres langues.",
      french: 'Français',
    },
    behaviour: {
      filterOnLaunch: 'Activer le filtrage au lancement',
      filterOnLaunchDesc: 'Sinon, le limiteur démarre désactivé.',
      mode: 'Mode par défaut',
      modeDesc: 'Utilisé à chaque lancement.',
      limit: 'Limite CPS par défaut',
      limitDesc: 'Entre 1 et 20. Recommandé : 18.',
      decrease: 'Diminuer la limite par défaut',
      increase: 'Augmenter la limite par défaut',
      scope: "Périmètre d'application",
      scopeDesc: 'Minecraft : filtre seulement quand le jeu est au premier plan.',
      scopeGroup: 'Périmètre par défaut',
      minecraft: 'Minecraft',
      global: 'Global',
      smart: 'Smart',
      noDebounce: 'No Debounce',
    },
    stats: {
      showBlocked: 'Afficher les clics bloqués',
      showBlockedDesc: "Dans la timeline, l'histogramme et le journal.",
      keep: "Conservation de l'historique",
      keepDesc: 'Durée gardée en mémoire pour la timeline et le journal.',
      minutes: (n: number) => `${String(n)} min`,
      data: 'Données',
      dataDesc:
        'Tout reste sur ton PC, en mémoire : les compteurs repartent de zéro à chaque lancement. Aucune télémétrie.',
      resetNow: 'Réinitialiser maintenant',
    },
    about: {
      tagline: 'Garde tes clics sous la limite du serveur, en toute transparence.',
      version: 'Version',
      build: 'Build',
      publisher: 'Éditeur',
      publisherValue: 'Wildya Network',
      signature: 'Signature',
      signed: (signer: string | null) => `Authenticode · ${signer ?? 'signataire illisible'}`,
      unsigned: 'Non signé · préversion ou build de développement',
      invalid: 'Signature invalide : télécharge le limiteur depuis le site officiel',
      checking: 'Vérification…',
      website: 'Site officiel',
      websiteValue: 'www.wildya.fr',
      license: 'Licence',
      licenseValue: 'GPL-3.0 · logiciel libre',
      openWebsite: 'Site officiel',
      checkUpdates: 'Vérifier les mises à jour',
      checkingUpdates: 'Vérification…',
      releaseNotes: 'Notes de version',
    },
  },
} as const;

type Widen<T> = T extends string
  ? string
  : T extends (...args: infer A) => infer R
    ? (...args: A) => Widen<R>
    : { readonly [K in keyof T]: Widen<T[K]> };

/** Forme d'un fichier de langue. */
export type Messages = Widen<typeof fr>;
