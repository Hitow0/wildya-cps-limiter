/** Interrupteur 42 × 24 ; le libellé accessible est obligatoire. */
export function SwitchTrack({ on }: { on: boolean }) {
  return (
    <span
      className={`relative inline-block h-6 w-[42px] flex-none rounded-full transition-colors duration-150 ${on ? 'bg-blue' : 'bg-line2'}`}
    >
      <span
        className={`absolute top-[3px] size-[18px] rounded-full transition-[left] duration-150 ${on ? 'left-[21px] bg-white' : 'left-[3px] bg-knob'}`}
      />
    </span>
  );
}

export function Switch({
  on,
  label,
  onToggle,
  disabled = false,
}: {
  on: boolean;
  label: string;
  onToggle: () => void;
  disabled?: boolean;
}) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={on}
      aria-label={label}
      disabled={disabled}
      onClick={onToggle}
      className="flex-none cursor-pointer rounded-full border-0 bg-transparent p-0 disabled:cursor-not-allowed disabled:opacity-50"
    >
      <SwitchTrack on={on} />
    </button>
  );
}
