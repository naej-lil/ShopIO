import { useEffect, useState } from 'react';
import { fetchHealth } from '../models/health';

export type HealthState = { kind: 'loading' } | { kind: 'up'; version: string } | { kind: 'down' };

/** Controlador: orquesta el modelo y expone un estado listo para la vista. */
export function useHealth(): HealthState {
  const [state, setState] = useState<HealthState>({ kind: 'loading' });

  useEffect(() => {
    let active = true;
    fetchHealth()
      .then((health) => {
        if (active) setState({ kind: 'up', version: health.version });
      })
      .catch(() => {
        if (active) setState({ kind: 'down' });
      });
    return () => {
      active = false;
    };
  }, []);

  return state;
}
