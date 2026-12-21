// Spec comparador/busqueda — CA6
import { render, screen } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';
import * as catalog from '../../models/catalog';
import ComparePage from './ComparePage';

describe('ComparePage', () => {
  it('muestra un estado vacío con sugerencia cuando no hay resultados', async () => {
    vi.spyOn(catalog, 'fetchStores').mockResolvedValue([]);
    vi.spyOn(catalog, 'fetchCategories').mockResolvedValue([]);
    vi.spyOn(catalog, 'fetchCatalogInfo').mockResolvedValue({ demo: false });
    vi.spyOn(catalog, 'searchProducts').mockResolvedValue([]);
    render(<ComparePage />);
    expect(await screen.findByText('No hemos encontrado nada')).toBeInTheDocument();
    expect(screen.getByText(/Prueba con otra palabra/)).toBeInTheDocument();
  });
});
