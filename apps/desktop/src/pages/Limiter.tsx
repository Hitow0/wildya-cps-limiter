import { RotateCcw } from 'lucide-react';
import { PageHeader } from '../components/PageHeader';
import { useT } from '../i18n';
import { useHostSelect } from '../state/HostContext';
import { isDefaultConfig } from '../state/derive';
import { useActions } from '../state/useActions';
import { ActivationCard } from './limiter/ActivationCard';
import { LimitCard } from './limiter/LimitCard';
import { ScopeCard } from './limiter/ScopeCard';
import { TrialZone } from './limiter/TrialZone';

/** Limiteur : chaque réglage, avec une zone d'essai pour en voir l'effet. */
export function Limiter() {
  const l = useT().pages.limiter;
  const actions = useActions();
  const isDefault = useHostSelect((v) => isDefaultConfig(v.config, v.preferences), true);
  return (
    <div className="flex max-w-[1240px] flex-col gap-3.5">
      <PageHeader title={l.title} subtitle={l.subtitle}>
        <button
          type="button"
          disabled={isDefault}
          onClick={() => void actions.restoreDefaults()}
          className="inline-flex h-[38px] cursor-pointer items-center gap-[7px] rounded-[11px] border border-line2 bg-transparent px-3.5 text-[13px] leading-none font-semibold text-tx hover:bg-raise disabled:cursor-default disabled:opacity-50 disabled:hover:bg-transparent"
        >
          <RotateCcw size={14} strokeWidth={2.2} aria-hidden />
          {l.defaults}
        </button>
      </PageHeader>
      <div className="grid grid-cols-[minmax(0,1.12fr)_minmax(0,1fr)] items-start gap-3.5">
        <div className="flex flex-col gap-3.5">
          <ActivationCard />
          <LimitCard />
        </div>
        <div className="flex flex-col gap-3.5">
          <TrialZone />
          <ScopeCard />
        </div>
      </div>
    </div>
  );
}
