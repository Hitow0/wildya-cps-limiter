import { PageHeader } from '../components/PageHeader';
import { useT } from '../i18n';

export function Limiter() {
  const t = useT();
  return (
    <div className="flex max-w-[1240px] flex-col gap-3">
      <PageHeader title={t.pages.limiter.title} subtitle={t.pages.limiter.subtitle} />
    </div>
  );
}
