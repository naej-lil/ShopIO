import type { HealthState } from '../../controllers/useHealth';

const styles: Record<HealthState['kind'], string> = {
  loading: 'bg-neutral-soft text-neutral',
  up: 'bg-success-soft text-success',
  down: 'bg-danger-soft text-danger',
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
