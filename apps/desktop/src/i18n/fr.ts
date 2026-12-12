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
  pages: {
    dashboard: { title: 'Tableau de bord' },
    clicks: {
      title: 'Clics',
      subtitle: "Une barre = un appui physique. La pause fige l'affichage, pas le moteur.",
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
