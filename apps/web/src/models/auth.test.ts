// Spec usuarios/cuenta — CA9
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { request } from './api';
import { login, logout } from './auth';
import { getSession, saveSession } from './session';

const session = (access: string, refresh: string) => ({
  access_token: access,
  refresh_token: refresh,
  user: { id: '1', email: 'ana@ejemplo.es', name: 'Ana' },
});

beforeEach(() => localStorage.clear());

describe('sesión', () => {
  it('guarda la sesión al iniciar sesión', async () => {
    vi.spyOn(globalThis, 'fetch').mockResolvedValue(Response.json(session('a1', 'r1')));
    await login({ email: 'ana@ejemplo.es', password: 'patatas123' });
    expect(getSession()?.user.name).toBe('Ana');
  });

  it('renueva el token tras un 401 y repite la petición', async () => {
    saveSession(session('caducado', 'r1'));
    const fetchMock = vi
      .spyOn(globalThis, 'fetch')
      .mockResolvedValueOnce(
        Response.json({ error: 'unauthorized', message: 'x' }, { status: 401 }),
      )
      .mockResolvedValueOnce(Response.json(session('nuevo', 'r2')))
      .mockResolvedValueOnce(Response.json({ ok: true }));

    await expect(request('/api/me', { auth: true })).resolves.toEqual({ ok: true });

    const lastCall = fetchMock.mock.calls.at(2)?.[1] as RequestInit;
    expect((lastCall.headers as Record<string, string>).Authorization).toBe('Bearer nuevo');
    expect(getSession()?.refresh_token).toBe('r2');
  });

  it('cierra la sesión si la renovación falla', async () => {
    saveSession(session('caducado', 'r1'));
    vi.spyOn(globalThis, 'fetch')
      .mockResolvedValueOnce(
        Response.json({ error: 'unauthorized', message: 'x' }, { status: 401 }),
      )
      .mockResolvedValueOnce(
        Response.json({ error: 'unauthorized', message: 'x' }, { status: 401 }),
      );

    await expect(request('/api/me', { auth: true })).rejects.toMatchObject({ status: 401 });
    expect(getSession()).toBeNull();
  });

  it('logout borra la sesión local y revoca el refresh token', async () => {
    saveSession(session('a1', 'r1'));
    const fetchMock = vi
      .spyOn(globalThis, 'fetch')
      .mockResolvedValue(new Response(null, { status: 204 }));
    await logout();
    expect(getSession()).toBeNull();
    expect(fetchMock).toHaveBeenCalledWith(
      expect.stringMatching(/\/api\/auth\/logout$/),
      expect.anything(),
    );
  });
});
