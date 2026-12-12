import type { ReactNode } from 'react';

export type BannerTone = 'danger' | 'warn' | 'info' | 'neutral';

const TONE: Record<BannerTone, { box: string; glyph: string }> = {
  danger: {
    box: 'border-[rgba(255,77,94,.45)] bg-blktint',
    glyph: 'bg-[rgba(255,77,94,.2)] text-blkt',
  },
  warn: {
    box: 'border-[rgba(255,154,61,.45)] bg-warntint',
    glyph: 'bg-[rgba(255,154,61,.2)] text-warnt',
  },
  info: { box: 'border-[rgba(0,104,255,.45)] bg-btint', glyph: 'bg-[rgba(0,104,255,.2)] text-bt' },
  neutral: { box: 'border-line2 bg-card', glyph: 'bg-raise text-tx1' },
};

export interface BannerAction {
  label: string;
  run: () => void;
  primary?: boolean;
}

const BUTTON = 'h-8 cursor-pointer rounded-[8px] px-3 text-[12.5px] leading-none font-semibold';

/** Bandeau d'état système, en haut de la zone principale (design system : « États système »). */
export function Banner({
  tone,
  glyph,
  title,
  code,
  text,
  actions,
  alert = false,
  children,
}: {
  tone: BannerTone;
  glyph: string;
  title: string;
  /** Code court, pour le support. */
  code: string;
  text: string;
  actions: readonly BannerAction[];
  /** `role="alert"` : le filtrage ne fonctionne pas. */
  alert?: boolean;
  children?: ReactNode;
}) {
  const t = TONE[tone];
  return (
    <div
      role={alert ? 'alert' : 'status'}
      aria-label={title}
      className={`mb-4 flex items-start gap-3.5 rounded-[14px] border px-[18px] py-4 ${t.box}`}
    >
      <span
        aria-hidden
        className={`inline-flex size-8 flex-none items-center justify-center rounded-[9px] text-[16px] leading-none font-extrabold ${t.glyph}`}
      >
        {glyph}
      </span>
      <span className="flex min-w-0 flex-auto flex-col gap-1">
        <span className="flex items-center gap-2.5">
          <span className="text-[14.5px] leading-[1.3] font-bold text-tx">{title}</span>
          <span className="font-mono text-[11px] leading-none font-medium text-mut">{code}</span>
        </span>
        <span className="text-[13px] leading-normal text-tx2">{text}</span>
        {children}
        <span className="mt-2 flex gap-2">
          {actions.map((a) => (
            <button
              key={a.label}
              type="button"
              onClick={a.run}
              className={
                a.primary
                  ? `${BUTTON} border-0 bg-blue text-white hover:bg-blueh`
                  : `${BUTTON} border border-line2 bg-transparent text-tx1 hover:bg-raise`
              }
            >
              {a.label}
            </button>
          ))}
        </span>
      </span>
    </div>
  );
}
