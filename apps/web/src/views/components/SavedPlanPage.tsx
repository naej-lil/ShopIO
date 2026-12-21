import { useEffect, useState } from 'react';
import { useCatalog } from '../../controllers/useCatalog';
import { useResource } from '../../controllers/useResource';
import { fetchSavedPlan } from '../../models/profile';
import { getSession } from '../../models/session';
import { PlanMenu, PlanSummary, ShoppingList, StoreComparison } from './PlanResult';
import { Icon } from './ui/Icon';
import { Notice } from './ui/Notice';
import { SkeletonList } from './ui/Skeleton';

/** Spec usuarios/perfil-y-preferencias CA4: ver un plan guardado (`/plan?id=`). */
export default function SavedPlanPage() {
  const catalog = useCatalog();
  const [id] = useState(() =>
    getSession() ? (new URLSearchParams(window.location.search).get('id') ?? '') : null,
  );
  useEffect(() => {
    if (id === null) {
      window.location.replace(
        `/entrar?next=${encodeURIComponent(window.location.pathname + window.location.search)}`,
      );
    }
  }, [id]);
  const saved = useResource(
    () => (id ? fetchSavedPlan(id) : new Promise<never>(() => undefined)),
    [id],
  );

  if (saved.status === 'loading') return <SkeletonList label="Cargando plan…" />;
  if (saved.status === 'error') {
    return (
      <Notice tone="danger" icon="circle-alert">
        {saved.code === 'not_found' ? 'No encontramos ese plan.' : saved.message}
      </Notice>
    );
  }
  const { plan, name } = saved.data;
  return (
    <div className="flex flex-col gap-6">
      <a href="/perfil" className="text-primary inline-flex items-center gap-1 font-bold">
        <Icon name="arrow-left" size={18} /> Mis planes
      </a>
      <h1 className="text-2xl font-extrabold sm:text-3xl">{name}</h1>
      <PlanSummary plan={plan} />
      <PlanMenu plan={plan} />
      <ShoppingList plan={plan} catalog={catalog} />
      <StoreComparison plan={plan} catalog={catalog} />
    </div>
  );
}
