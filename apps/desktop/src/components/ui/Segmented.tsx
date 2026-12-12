export interface SegmentOption<T extends string> {
  value: T;
  label: string;
}

/** Choix exclusif en ligne : un `radiogroup` de boutons, l'option choisie en aplat bleu. */
export function Segmented<T extends string>({
  label,
  options,
  value,
  onChange,
  disabled = false,
  size = 'md',
  stretch = false,
}: {
  label: string;
  options: readonly SegmentOption<T>[];
  value: T;
  onChange: (value: T) => void;
  disabled?: boolean;
  size?: 'sm' | 'md' | 'lg';
  /** Options de même largeur sur toute la ligne. */
  stretch?: boolean;
}) {
  const height =
    size === 'sm'
      ? 'h-[26px] rounded-[7px] px-2.5 text-[12px]'
      : size === 'lg'
        ? 'h-8 rounded-[8px] px-3 text-[12.5px]'
        : 'h-[30px] rounded-[8px] px-3 text-[12.5px]';
  return (
    <div
      role="radiogroup"
      aria-label={label}
      className={`${stretch ? 'grid auto-cols-fr grid-flow-col' : 'inline-flex'} gap-[3px] rounded-[11px] border border-line bg-hollow p-[3px]`}
    >
      {options.map((option) => {
        const on = option.value === value;
        return (
          <button
            key={option.value}
            type="button"
            role="radio"
            aria-checked={on}
            disabled={disabled}
            onClick={() => {
              onChange(option.value);
            }}
            className={`${height} cursor-pointer border-0 leading-none font-semibold whitespace-nowrap disabled:cursor-not-allowed ${on ? 'bg-blue text-white' : 'bg-transparent text-tx2 hover:bg-raise'}`}
          >
            {option.label}
          </button>
        );
      })}
    </div>
  );
}
