import type { ReactNode } from 'react';

/** Ligne de réglage : libellé, explication, contrôle à droite. */
export function Row({
  label,
  desc,
  children,
}: {
  label: string;
  desc: string;
  children: ReactNode;
}) {
  return (
    <div className="flex items-center gap-4 border-b border-line py-[13px] last:border-b-0">
      <span className="flex flex-auto flex-col gap-1">
        <span className="text-[14px] leading-[1.3] font-semibold text-tx">{label}</span>
        <span className="text-[12.5px] text-mut">{desc}</span>
      </span>
      {children}
    </div>
  );
}

export const BUTTON =
  'inline-flex h-9 flex-none cursor-pointer items-center rounded-ctl border border-line2 bg-transparent px-3.5 text-[13px] leading-none font-semibold whitespace-nowrap text-tx hover:bg-raise disabled:cursor-not-allowed disabled:opacity-50';
