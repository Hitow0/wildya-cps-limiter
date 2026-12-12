import { PageHeader } from '../components/PageHeader';
import { useT } from '../i18n';

export function Dashboard() {
  const t = useT();
  return (
    <div className="flex max-w-[1240px] flex-col gap-3.5">
      <PageHeader title={t.pages.dashboard.title} subtitle="" />
    </div>
  );
}
