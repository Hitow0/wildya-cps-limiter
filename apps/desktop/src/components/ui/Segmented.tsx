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
}: {
  label: string;
  options: readonly SegmentOption<T>[];
  value: T;
  onChange: (value: T) => void;
}) {
  return (
    <div
      role="radiogroup"
      aria-label={label}
      className="grid auto-cols-fr grid-flow-col gap-[3px] rounded-[11px] border border-line bg-hollow p-[3px]"
    >
      {options.map((option) => {
        const on = option.value === value;
        return (
          <button
            key={option.value}
            type="button"
            role="radio"
            aria-checked={on}
            onClick={() => {
              onChange(option.value);
            }}
            className={`h-[30px] cursor-pointer rounded-[8px] px-3 text-[12.5px] border-0 leading-none font-semibold whitespace-nowrap ${on ? 'bg-blue text-white' : 'bg-transparent text-tx2 hover:bg-raise'}`}
          >
            {option.label}
          </button>
        );
      })}
    </div>
  );
}
