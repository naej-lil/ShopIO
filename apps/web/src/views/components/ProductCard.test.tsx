// Spec comparador/busqueda — CA2, CA8
import { render, screen, within } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import type { ProductComparisonView } from '../../models/catalog';
import { ProductCard } from './ProductCard';

const stores = [
  { id: 'mercadona', name: 'Mercadona', color: 'teal' },
  { id: 'carrefour', name: 'Carrefour', color: 'blue' },
];

const product: ProductComparisonView = {
  id: 'patata',
  name: 'Patatas',
  icon: 'leaf',
  category_id: 'frutas-verduras',
  unit: 'kg',
  offers: [
    {
      store_id: 'mercadona',
      item_name: 'Patatas malla 3 kg',
      package_size: 3,
      price_cents: 349,
      unit_price_cents: 116,
      is_cheapest: true,
    },
    {
      store_id: 'carrefour',
      item_name: 'Patatas malla 2 kg',
      package_size: 2,
      price_cents: 260,
      unit_price_cents: 130,
      is_cheapest: false,
    },
  ],
};

describe('ProductCard', () => {
  it('lista las ofertas en orden y destaca la más barata', () => {
    render(<ProductCard product={product} stores={stores} />);
    const rows = screen.getAllByRole('listitem');
    expect(within(rows[0] as HTMLElement).getByText('Mercadona')).toBeInTheDocument();
    expect(within(rows[0] as HTMLElement).getByText('Más barato')).toBeInTheDocument();
    expect(within(rows[1] as HTMLElement).queryByText('Más barato')).not.toBeInTheDocument();
  });

  it('muestra precio de envase y precio por kilo (CA8)', () => {
    render(<ProductCard product={product} stores={stores} />);
    expect(screen.getByText(/3,49/)).toBeInTheDocument();
    expect(screen.getByText(/1,16\s€\/kg/)).toBeInTheDocument();
  });
});
