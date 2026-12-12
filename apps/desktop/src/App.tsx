import { Hexagon } from 'lucide-react';

/** Écran provisoire : les vrais écrans arrivent avec la phase 3 (WCL-022 et suivants). */
export function App() {
  return (
    <main className="flex h-full flex-col items-center justify-center gap-5 bg-bg">
      <Hexagon aria-hidden className="size-10 text-blue" strokeWidth={2.2} />
      <h1 className="font-display text-2xl font-bold text-tx">Wildya CPS Limiter</h1>
      <p className="max-w-md text-center text-tx2">
        Squelette de l'interface. Les écrans de la maquette arrivent avec la phase 3.
      </p>
      <div className="flex gap-2 font-mono text-[11px] font-medium tracking-[0.14em] uppercase">
        <span className="rounded-chip bg-ok px-2 py-1 text-white">Transmis</span>
        <span className="rounded-chip bg-blk px-2 py-1 text-white">Bloqué</span>
        <span className="rounded-chip bg-ign px-2 py-1 text-white">Ignoré</span>
      </div>
    </main>
  );
}
