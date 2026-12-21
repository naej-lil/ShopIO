import { renderHook, waitFor } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';
import * as model from '../models/health';
import { useHealth } from './useHealth';

describe('useHealth', () => {
  it('empieza en loading y pasa a up con la versión', async () => {
    vi.spyOn(model, 'fetchHealth').mockResolvedValue({ status: 'ok', version: '1.2.3' });
    const { result } = renderHook(() => useHealth());

    expect(result.current).toEqual({ kind: 'loading' });
    await waitFor(() => expect(result.current).toEqual({ kind: 'up', version: '1.2.3' }));
  });

  it('pasa a down si la API falla', async () => {
    vi.spyOn(model, 'fetchHealth').mockRejectedValue(new Error('network'));
    const { result } = renderHook(() => useHealth());

    await waitFor(() => expect(result.current).toEqual({ kind: 'down' }));
  });
});
