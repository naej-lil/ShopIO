import type { ErrorView } from './generated/ErrorView';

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

/** Cliente HTTP base. Todos los modelos llaman a la API a través de aquí. */
export async function request<T>(path: string, init: RequestInit = {}): Promise<T> {
  const response = await fetch(`${API_URL}${path}`, {
    ...init,
    headers: { 'Content-Type': 'application/json', ...init.headers },
  });

  if (!response.ok) {
    const body = (await response.json().catch(() => null)) as ErrorView | null;
    throw new ApiError(
      response.status,
      body?.error ?? 'unknown',
      body?.message ?? response.statusText,
    );
  }
  return (await response.json()) as T;
}
