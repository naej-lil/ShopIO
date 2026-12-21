import type { HealthState } from '../../controllers/useHealth';

const styles: Record<HealthState['kind'], string> = {
  loading: 'bg-slate-100 text-slate-600',
  up: 'bg-emerald-100 text-emerald-800',
  down: 'bg-red-100 text-red-800',
};

/** Vista pura: solo pinta el estado que recibe. */
export function HealthBadge({ state }: { state: HealthState }) {
  const label =
    state.kind === 'up'
      ? `API operativa · v${state.version}`
      : state.kind === 'down'
        ? 'API no disponible'
        : 'Comprobando API…';

  return (
    <span
      role="status"
      className={`inline-flex rounded-full px-3 py-1 text-sm font-medium ${styles[state.kind]}`}
    >
      {label}
    </span>
  );
}
