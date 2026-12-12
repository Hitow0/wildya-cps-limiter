import { PageHeader } from '../components/PageHeader';
import { useT } from '../i18n';

export function Clicks() {
  const t = useT();
  return (
    <div className="flex max-w-[1240px] flex-col gap-3.5">
      <PageHeader title={t.pages.clicks.title} subtitle={t.pages.clicks.subtitle} />
    </div>
  );
}
