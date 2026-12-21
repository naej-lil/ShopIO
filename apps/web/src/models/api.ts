import type { ErrorView } from './generated/ErrorView';
import { clearSession, getSession, refreshSession } from './session';

export const API_URL: string = import.meta.env.PUBLIC_API_URL ?? 'http://localhost:8080';

export class ApiError extends Error {
  constructor(
    readonly status: number,
    readonly code: string,
    message: string,
  ) {
    super(message);
    this.name = 'ApiError';
  }
}

interface RequestOptions extends RequestInit {
  /** Añade el token de acceso y lo renueva si caduca (spec usuarios/cuenta CA9). */
  auth?: boolean;
}

async function send(path: string, init: RequestOptions, token?: string): Promise<Response> {
  const { auth, ...rest } = init;
  void auth;
  return fetch(`${API_URL}${path}`, {
    ...rest,
    headers: {
      'Content-Type': 'application/json',
      ...(token ? { Authorization: `Bearer ${token}` } : {}),
      ...init.headers,
    },
  });
}

async function toError(response: Response): Promise<ApiError> {
  const body = (await response.json().catch(() => null)) as ErrorView | null;
  return new ApiError(
    response.status,
    body?.error ?? 'unknown',
    body?.message ?? 'No hemos podido completar la acción. Inténtalo de nuevo.',
  );
}

/** Cliente HTTP base. Todos los modelos llaman a la API a través de aquí. */
export async function request<T>(path: string, init: RequestOptions = {}): Promise<T> {
  let response = await send(path, init, init.auth ? getSession()?.access_token : undefined);

  if (response.status === 401 && init.auth && getSession()) {
    const renewed = await refreshSession();
    if (renewed) {
      response = await send(path, init, renewed.access_token);
    } else {
      clearSession();
    }
  }

  if (!response.ok) throw await toError(response);
  if (response.status === 204) return undefined as T;
  return (await response.json()) as T;
}

export function query(params: Record<string, string | number | undefined | null>): string {
  const search = new URLSearchParams();
  for (const [key, value] of Object.entries(params)) {
    if (value !== undefined && value !== null && value !== '') search.set(key, String(value));
  }
  const text = search.toString();
  return text ? `?${text}` : '';
}
