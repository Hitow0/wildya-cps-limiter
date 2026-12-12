/**
 * Curseur : un `input range` natif, invisible, posé sur une piste dessinée. Le clavier, la souris
 * et les lecteurs d'écran passent par l'input ; le contour de focus est dessiné sur le bouton
 * (`.wy-rng:focus-visible + * .wy-knob`).
 */
export function RangeSlider({
  value,
  min,
  max,
  label,
  onChange,
  disabled = false,
  marker,
  valueText,
}: {
  value: number;
  min: number;
  max: number;
  label: string;
  onChange: (value: number) => void;
  disabled?: boolean;
  /** Repère fixe sur la piste (valeur recommandée). */
  marker?: number;
  /** Valeur lue par les lecteurs d'écran, avec son unité. */
  valueText?: string;
}) {
  const at = (v: number) => `${String(((v - min) / (max - min)) * 100)}%`;
  return (
    <div className="relative flex h-[22px] items-center">
      <input
        type="range"
        min={min}
        max={max}
        step={1}
        value={value}
        disabled={disabled}
        aria-label={label}
        aria-valuetext={valueText}
        onChange={(e) => {
          onChange(Number(e.target.value));
        }}
        className="wy-rng"
      />
      <div className="relative h-1.5 flex-auto rounded-full bg-raise" aria-hidden="true">
        <div
          className="absolute inset-y-0 left-0 rounded-full bg-blue"
          style={{ width: at(value) }}
        />
        {marker !== undefined && (
          <span
            className="absolute -top-[5px] -ml-px h-4 w-0.5 rounded-[2px] bg-mut"
            style={{ left: at(marker) }}
          />
        )}
        <span
          className="wy-knob absolute top-1/2 -mt-2.5 -ml-2.5 size-5 rounded-full border-4 border-blue bg-white"
          style={{ left: at(value) }}
        />
      </div>
    </div>
  );
}

/** Graduations sous un curseur, chacune à sa place sur la piste ; les extrêmes collés aux bords. */
export function RangeTicks({
  min,
  max,
  values,
  format = String,
}: {
  min: number;
  max: number;
  values: readonly number[];
  format?: (value: number) => string;
}) {
  return (
    <div
      className="relative h-[11px] font-mono text-[11px] leading-none font-medium text-mut"
      aria-hidden="true"
    >
      {values.map((v) => {
        const pos = ((v - min) / (max - min)) * 100;
        const shift =
          v === min ? 'translate-x-0' : v === max ? '-translate-x-full' : '-translate-x-1/2';
        return (
          <span
            key={v}
            className={`absolute top-0 whitespace-nowrap ${shift}`}
            style={{ left: `${String(pos)}%` }}
          >
            {format(v)}
          </span>
        );
      })}
    </div>
  );
}
