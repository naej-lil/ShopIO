import type { SessionView } from './generated/SessionView';
import type { UserView } from './generated/UserView';

const KEY = 'shopio.session';
const EVENT = 'shopio:session';
const API: string = import.meta.env.PUBLIC_API_URL ?? 'http://localhost:8080';

export type Session = SessionView;

export function getSession(): Session | null {
  if (typeof localStorage === 'undefined') return null;
  try {
    const raw = localStorage.getItem(KEY);
    return raw ? (JSON.parse(raw) as Session) : null;
  } catch {
    return null;
  }
}

export function saveSession(session: Session): void {
  localStorage.setItem(KEY, JSON.stringify(session));
  window.dispatchEvent(new Event(EVENT));
}

export function clearSession(): void {
  localStorage.removeItem(KEY);
  window.dispatchEvent(new Event(EVENT));
}

export function currentUser(): UserView | null {
  return getSession()?.user ?? null;
}

export function onSessionChange(listener: () => void): () => void {
  window.addEventListener(EVENT, listener);
  window.addEventListener('storage', listener);
  return () => {
    window.removeEventListener(EVENT, listener);
    window.removeEventListener('storage', listener);
  };
}

let pending: Promise<Session | null> | null = null;

/** Renueva el par de tokens (de un solo uso). Las llamadas simultáneas comparten la renovación. */
export function refreshSession(): Promise<Session | null> {
  const current = getSession();
  if (!current) return Promise.resolve(null);
  pending ??= fetch(`${API}/api/auth/refresh`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ refresh_token: current.refresh_token }),
  })
    .then(async (response) => {
      if (!response.ok) return null;
      const renewed = (await response.json()) as Session;
      saveSession(renewed);
      return renewed;
    })
    .catch(() => null)
    .finally(() => {
      pending = null;
    });
  return pending;
}
