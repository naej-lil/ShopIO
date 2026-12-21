import { request } from './api';
import type { LoginRequest } from './generated/LoginRequest';
import type { RegisterRequest } from './generated/RegisterRequest';
import type { SessionView } from './generated/SessionView';
import { clearSession, getSession, saveSession } from './session';

export async function register(data: RegisterRequest): Promise<SessionView> {
  const session = await request<SessionView>('/api/auth/register', {
    method: 'POST',
    body: JSON.stringify(data),
  });
  saveSession(session);
  return session;
}

export async function login(data: LoginRequest): Promise<SessionView> {
  const session = await request<SessionView>('/api/auth/login', {
    method: 'POST',
    body: JSON.stringify(data),
  });
  saveSession(session);
  return session;
}

export async function logout(): Promise<void> {
  const session = getSession();
  clearSession();
  if (session) {
    await request<undefined>('/api/auth/logout', {
      method: 'POST',
      body: JSON.stringify({ refresh_token: session.refresh_token }),
    }).catch(() => undefined);
  }
}
