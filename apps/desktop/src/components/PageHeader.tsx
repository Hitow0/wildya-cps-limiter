import type { ReactNode } from 'react';

/** En-tête de page : titre Unbounded 22 px, ligne d'état, actions à droite. */
export function PageHeader({
  title,
  subtitle,
  children,
}: {
  title: string;
  subtitle: ReactNode;
  children?: ReactNode;
}) {
  return (
    <header className="flex flex-wrap items-end justify-between gap-4">
      <div className="flex min-w-0 flex-col gap-[7px]">
        <h1 className="m-0 font-display text-[22px] leading-[1.1] font-bold tracking-[-0.01em] text-tx">
          {title}
        </h1>
        <span className="text-[13px] text-tx2">{subtitle}</span>
      </div>
      {children}
    </header>
  );
}
