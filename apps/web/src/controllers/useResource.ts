import { useCallback, useEffect, useState } from 'react';
import { ApiError } from '../models/api';

export type Resource<T> =
  | { status: 'loading' }
  | { status: 'ready'; data: T }
  | { status: 'error'; message: string; code?: string };

export function errorMessage(error: unknown): string {
  if (error instanceof ApiError) {
    return error.status >= 500
      ? 'Algo ha fallado en nuestro lado. Inténtalo de nuevo en un momento.'
      : error.message;
  }
  return 'No hemos podido conectar. Revisa tu conexión y vuelve a intentarlo.';
}

export function toResourceError(error: unknown): Resource<never> {
  return {
    status: 'error',
    message: errorMessage(error),
    code: error instanceof ApiError ? error.code : undefined,
  };
}

/**
 * Carga datos de un modelo y expone un estado discriminado listo para la vista.
 * El resultado se asocia a la clave de dependencias: si cambian, vuelve a `loading` sin
 * tener que reiniciar el estado dentro del efecto.
 */
export function useResource<T>(
  load: () => Promise<T>,
  deps: unknown[],
): Resource<T> & { reload: () => void } {
  const [attempt, setAttempt] = useState(0);
  const key = JSON.stringify([deps, attempt]);
  const [result, setResult] = useState<{ key: string; value: Resource<T> } | null>(null);
  const reload = useCallback(() => setAttempt((n) => n + 1), []);

  useEffect(() => {
    let active = true;
    load()
      .then((data) => active && setResult({ key, value: { status: 'ready', data } }))
      .catch((error: unknown) => active && setResult({ key, value: toResourceError(error) }));
    return () => {
      active = false;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [key]);

  const state: Resource<T> = result?.key === key ? result.value : { status: 'loading' };
  return { ...state, reload };
}
