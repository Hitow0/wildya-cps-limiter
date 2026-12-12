const INT = new Intl.NumberFormat('fr-FR', { maximumFractionDigits: 0 });
const ONE = new Intl.NumberFormat('fr-FR', { minimumFractionDigits: 1, maximumFractionDigits: 1 });

/** Entier avec séparateur de milliers français (« 2 705 »). */
export function fmtInt(n: number): string {
  return INT.format(n);
}

/** Pourcentage à une décimale (« 2,0 % »). */
export function fmtPercent(part: number, total: number): string {
  return total > 0 ? `${ONE.format((part / total) * 100)} %` : '0 %';
}

/** Écart en millisecondes : une décimale sous 10 ms (« 2,5 »), entier au-delà. */
export function fmtMs(ms: number): string {
  return ms < 10 ? ONE.format(ms) : INT.format(Math.round(ms));
}

/** Durée « mm:ss », ou « h:mm:ss » au-delà d'une heure. */
export function fmtDuration(ms: number): string {
  const s = Math.max(0, Math.floor(ms / 1000));
  const pad = (n: number) => String(n).padStart(2, '0');
  const h = Math.floor(s / 3600);
  const rest = `${pad(Math.floor(s / 60) % 60)}:${pad(s % 60)}`;
  return h > 0 ? `${String(h)}:${rest}` : rest;
}

/** Heure locale à la milliseconde (« 14:03:27.415 »). */
export function fmtClock(epochMs: number): string {
  const d = new Date(epochMs);
  const pad = (n: number, l = 2) => String(n).padStart(l, '0');
  return `${pad(d.getHours())}:${pad(d.getMinutes())}:${pad(d.getSeconds())}.${pad(d.getMilliseconds(), 3)}`;
}
