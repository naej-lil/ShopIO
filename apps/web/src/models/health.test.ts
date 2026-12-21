import { describe, expect, it, vi } from 'vitest';
import { fetchHealth } from './health';

describe('fetchHealth', () => {
  it('devuelve el HealthView de GET /api/health', async () => {
    const fetchMock = vi
      .spyOn(globalThis, 'fetch')
      .mockResolvedValue(Response.json({ status: 'ok', version: '0.1.0' }));

    await expect(fetchHealth()).resolves.toEqual({ status: 'ok', version: '0.1.0' });
    expect(fetchMock).toHaveBeenCalledWith(
      expect.stringMatching(/\/api\/health$/),
      expect.anything(),
    );
  });

  it('lanza ApiError con el ErrorView si la respuesta no es OK', async () => {
    vi.spyOn(globalThis, 'fetch').mockResolvedValue(
      Response.json({ error: 'internal', message: 'error interno' }, { status: 500 }),
    );

    await expect(fetchHealth()).rejects.toMatchObject({ status: 500, code: 'internal' });
  });
});
