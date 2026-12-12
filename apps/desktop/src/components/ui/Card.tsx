import type { ReactNode } from 'react';

/** Titre de carte : mono, capitales espacées, discret. */
export function CardLabel({
  children,
  className = '',
}: {
  children: ReactNode;
  className?: string;
}) {
  return (
    <h2
      className={`m-0 font-mono text-[11px] leading-none font-medium tracking-[0.14em] text-mut uppercase ${className}`}
    >
      {children}
    </h2>
  );
}

/** Carte à plat, bordure 1 px, rayon 18 px. */
export function Card({
  label,
  children,
  className = '',
}: {
  /** Nom accessible de la section. */
  label: string;
  children: ReactNode;
  className?: string;
}) {
  return (
    <section aria-label={label} className={`rounded-card border border-line bg-card ${className}`}>
      {children}
    </section>
  );
}
