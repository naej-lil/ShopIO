import { useHealth } from '../../controllers/useHealth';
import { HealthBadge } from './HealthBadge';

/** Isla de React: conecta el controlador con la vista. */
export default function HealthStatus() {
  return <HealthBadge state={useHealth()} />;
}
