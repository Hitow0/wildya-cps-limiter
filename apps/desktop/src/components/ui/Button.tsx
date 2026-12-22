import type { ReactNode } from 'react';

/** Bouton texte, plein (`primary`) ou bordé. */
export function Button({
  children,
  onClick,
  primary = false,
  disabled = false,
}: {
  children: ReactNode;
  onClick: () => void;
  primary?: boolean;
  disabled?: boolean;
}) {
  const look = primary
    ? 'border-transparent bg-blue text-white hover:bg-blueh'
    : 'border-line2 bg-transparent text-tx1 hover:bg-raise';
  return (
    <button
      type="button"
      disabled={disabled}
      onClick={onClick}
      className={`h-8 cursor-pointer rounded-[8px] border px-3 text-[12.5px] leading-none font-semibold whitespace-nowrap disabled:cursor-default disabled:opacity-50 ${look}`}
    >
      {children}
    </button>
  );
}
