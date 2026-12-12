/** Hexagone Wildya et son « W ». */
export function Logo({ size }: { size: number }) {
  return (
    <svg width={size} height={size} viewBox="0 0 512 512" aria-hidden="true" className="flex-none">
      <path d="M256 12 467 134 467 378 256 500 45 378 45 134Z" fill="#0068FF" />
      <path
        d="M165 165H213V248L250 172H262L300 248V165H348V352H300L256 260L213 352H165Z"
        fill="#FFFFFF"
      />
      <path d="M256 312 276 352H236Z" fill="#FFFFFF" />
    </svg>
  );
}
