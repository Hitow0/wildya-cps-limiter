import type { EngineState, Platform, Reason } from './types/contract';

/** Tous les textes de l'interface. */
export const t = {
  name: 'CPS Limiter',
  loading: 'Chargement…',
  window: { minimize: 'Réduire', close: 'Fermer', settings: 'Paramètres' },

  power: 'Limiteur',
  engine: {
    stopped: 'Désactivé',
    starting: 'Démarrage…',
    needsPermission: 'Autorisation requise',
    idle: 'En attente de Minecraft',
    degraded: 'Écoute de la souris rétablie',
    error: 'Souris non filtrée',
  } satisfies Record<Exclude<EngineState, 'active'>, string>,
  activeEverywhere: 'Actif partout',
  activeOn: (version: string | null) => `Actif sur Minecraft${version ? ` ${version}` : ''}`,
  unsupported: (version: string | null) =>
    `${version ? `Minecraft ${version}` : 'Cette version de Minecraft'} n'est pas filtrée`,

  cps: 'CPS',
  clicked: (n: number) => `${String(n)} ${n > 1 ? 'cliqués' : 'cliqué'}`,
  removed: (n: number) => `${String(n)} ${n > 1 ? 'retirés' : 'retiré'}`,

  graph: {
    hint: 'Clique ici pour essayer',
    passed: 'Transmis',
    removed: 'Retiré',
    summary: (seconds: number, passed: number, removed: number) =>
      `Clics des ${String(seconds)} dernières secondes : ${String(passed)} transmis, ${String(removed)} retirés. Zone d'essai.`,
  },
  reason: {
    passed: 'Transmis.',
    keptSwinging: "Transmis pour ne pas arrêter l'épée.",
    limit: 'Retiré : limite atteinte.',
    sameTick: 'Retiré : au-dessus de la limite et collé au clic précédent.',
    spread: 'Retiré : en trop dans une rafale au-dessus de la limite.',
    bounce: 'Retiré : trop proche du clic précédent.',
    injected: "Transmis sans être compté : clic d'un logiciel.",
  } satisfies Record<Reason, string>,

  mode: { label: 'Mode', smart: 'Smart CPS', debounce: 'Debounce' },
  limit: {
    label: 'Limite',
    value: (n: number) => `${String(n)} CPS`,
    help: "Retire seulement les clics au-dessus de la limite. L'épée ne s'arrête jamais.",
    tight: "Trop près des 20 CPS du serveur : à très haute cadence, l'épée peut marquer un arrêt.",
  },
  debounce: {
    label: 'Écart minimal entre deux clics',
    value: (ms: number) => `${String(ms)} ms`,
    help: 'Retire les clics trop rapprochés. Ne plafonne pas les CPS.',
    none: '0 ms : aucun clic n’est retiré.',
    over: 'Plus de 20 CPS transmis : le serveur peut te sanctionner.',
  },

  banner: {
    hide: 'Masquer',
    problem: 'Action impossible',
    error: {
      title: "Ta souris n'est plus filtrée",
      text: "L'écoute de la souris n'a pas pu démarrer.",
      action: 'Réessayer',
    },
    permission: {
      title: 'Autorise le limiteur',
      text: {
        windows: 'Windows doit autoriser le limiteur à filtrer ta souris.',
        linux:
          'Linux doit autoriser le limiteur à lire ta souris. Ton mot de passe est demandé une seule fois.',
        macOs:
          'Active Wildya CPS Limiter dans Réglages Système → Confidentialité et sécurité → Accessibilité.',
      } satisfies Record<Platform, string>,
      action: 'Autoriser',
    },
    unreachable: {
      title: 'Minecraft tourne en administrateur',
      text: 'Windows cache ses clics au limiteur. Relance-le aussi en administrateur.',
      action: 'Relancer en administrateur',
    },
    update: {
      title: (version: string) => `Version ${version} disponible`,
      ready: "Elle s'installe quand tu quittes le limiteur.",
      manual: 'Télécharge-la depuis sa page.',
      restart: 'Redémarrer',
      notes: 'Voir la version',
    },
  },

  settings: {
    title: 'Paramètres',
    back: 'Retour',
    scope: 'Filtrer',
    minecraft: 'Minecraft',
    global: 'Partout',
    left: 'Clic gauche',
    right: 'Clic droit',
    autostart: "Lancer au démarrage de l'ordinateur",
    startMinimized: 'Démarrer sans ouvrir la fenêtre',
    closeToTray: 'Rester actif quand je ferme la fenêtre',
    checkUpdates: 'Chercher les mises à jour',
    theme: 'Thème',
    dark: 'Sombre',
    light: 'Clair',
    system: 'Système',
    checkNow: 'Vérifier les mises à jour',
    checking: 'Vérification…',
    upToDate: 'À jour',
    found: (version: string) => `Version ${version} trouvée`,
    notes: 'Notes de version',
    website: 'wildya.fr',
    signature: {
      signed: (signer: string | null) => `Signé par ${signer ?? 'un éditeur inconnu'}`,
      unsigned: 'Version non signée',
      invalid: 'Signature invalide : télécharge le limiteur depuis le site officiel',
    },
  },
} as const;
