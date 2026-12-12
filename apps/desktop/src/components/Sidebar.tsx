import {
  Activity,
  LayoutDashboard,
  Settings,
  SlidersHorizontal,
  type LucideIcon,
} from 'lucide-react';
import { useT } from '../i18n';
import { useHostView } from '../state/HostContext';
import { isOverServer, phaseOf, type Phase } from '../state/derive';
import { Logo } from './ui/Logo';

export type Screen = 'dashboard' | 'clicks' | 'limiter';

const ITEM =
  'flex h-10 cursor-pointer items-center gap-[11px] rounded-[11px] border-0 px-3 text-left text-[13.5px] leading-none font-semibold hover:bg-raise';

function NavItem({
  icon: Icon,
  label,
  current,
  onClick,
}: {
  icon: LucideIcon;
  label: string;
  current: boolean;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      aria-current={current ? 'page' : undefined}
      onClick={onClick}
      className={`${ITEM} ${current ? 'bg-btint text-tx' : 'bg-transparent text-tx2'}`}
    >
      <Icon size={18} strokeWidth={2} aria-hidden />
      {label}
    </button>
  );
}

const DOT: Record<Phase, string> = {
  off: 'bg-off',
  starting: 'bg-mut',
  error: 'bg-blk',
  idle: 'bg-warn',
  degraded: 'bg-warn',
  noFilter: 'bg-warn',
  limiting: 'bg-blk',
  active: 'bg-ok',
};

/** Carte d'état en bas de la barre latérale : phase, CPS détectés, réglage. */
function StatusCard() {
  const t = useT();
  const view = useHostView();
  if (!view) {
    return null;
  }
  const { status, config, cps } = view;
  const phase = phaseOf(status, config, cps);
  const live = phase === 'noFilter' || phase === 'limiting' || phase === 'active';
  const s = t.side;
  const title = phase === 'limiting' ? s.limiting : phase === 'active' ? s.active : s[phase].title;
  const sub = phase === 'limiting' || phase === 'active' ? s.smartSub(config.limit) : s[phase].sub;
  const value = phase === 'off' || phase === 'error' ? '—' : live ? String(cps.detected) : '0';
  const valueColor =
    phase === 'off' || phase === 'error'
      ? 'text-off'
      : !live
        ? 'text-tx2'
        : isOverServer(config, cps)
          ? 'text-blkt'
          : 'text-tx';
  return (
    <div className="mb-2 flex flex-col gap-[9px] rounded-[14px] border border-line bg-card p-3.5">
      {/* Seul le titre est annoncé : le chiffre change jusqu'à 30 fois par seconde. */}
      <span
        aria-live="polite"
        className="flex items-center gap-2 text-[13px] leading-none font-semibold text-tx"
      >
        <span className={`size-2 rounded-full ${DOT[phase]}`} />
        {title}
      </span>
      <span className="flex items-baseline gap-1.5">
        <span className={`font-mono text-[24px] leading-none font-bold tabular-nums ${valueColor}`}>
          {value}
        </span>
        <span className="text-[12px] text-mut">{s.cps}</span>
      </span>
      <span className="text-[12px] text-tx2">{sub}</span>
    </div>
  );
}

/** Barre latérale : logo, navigation, état du limiteur, paramètres. */
export function Sidebar({
  screen,
  onNavigate,
  onOpenSettings,
}: {
  screen: Screen;
  onNavigate: (screen: Screen) => void;
  onOpenSettings: () => void;
}) {
  const t = useT();
  return (
    <nav
      aria-label={t.nav.label}
      className="flex w-[220px] flex-none flex-col gap-1 border-r border-line bg-side px-3 pt-[18px] pb-3.5"
    >
      <div className="flex items-center gap-[11px] px-2 pt-0.5 pb-[18px]">
        <Logo size={32} />
        <span className="flex flex-col gap-[5px]">
          <span className="font-display text-[15px] leading-none font-extrabold tracking-[0.08em] text-tx">
            {t.app.brand}
          </span>
          <span className="font-mono text-[10.5px] leading-none font-medium tracking-[0.18em] text-bt">
            {t.app.product}
          </span>
        </span>
      </div>
      <NavItem
        icon={LayoutDashboard}
        label={t.nav.dashboard}
        current={screen === 'dashboard'}
        onClick={() => {
          onNavigate('dashboard');
        }}
      />
      <NavItem
        icon={Activity}
        label={t.nav.clicks}
        current={screen === 'clicks'}
        onClick={() => {
          onNavigate('clicks');
        }}
      />
      <NavItem
        icon={SlidersHorizontal}
        label={t.nav.limiter}
        current={screen === 'limiter'}
        onClick={() => {
          onNavigate('limiter');
        }}
      />
      <span className="flex-auto" />
      <StatusCard />
      <button type="button" onClick={onOpenSettings} className={`${ITEM} bg-transparent text-tx2`}>
        <Settings size={18} strokeWidth={2} aria-hidden />
        {t.nav.settings}
      </button>
    </nav>
  );
}
