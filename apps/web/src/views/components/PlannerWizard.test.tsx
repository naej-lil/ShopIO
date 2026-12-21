// Spec planificador/plan-semanal — CA12; usuarios/perfil-y-preferencias — CA6
import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import * as catalog from '../../models/catalog';
import * as plans from '../../models/plans';
import type { PlanView } from '../../models/plans';
import * as profile from '../../models/profile';
import { saveSession } from '../../models/session';
import PlannerWizard from './PlannerWizard';

const plan: PlanView = {
  request: plans.DEFAULT_PLAN_REQUEST,
  days: [
    {
      day: 1,
      meals: [
        {
          meal: 'comida',
          recipe: {
            id: 'lentejas-estofadas',
            name: 'Lentejas estofadas',
            icon: 'cooking-pot',
            minutes: 50,
          },
        },
        {
          meal: 'cena',
          recipe: { id: 'crema-de-calabaza', name: 'Crema de calabaza', icon: 'soup', minutes: 30 },
        },
      ],
    },
  ],
  items: [
    {
      product_id: 'lentejas',
      name: 'Lentejas',
      icon: 'bean',
      unit: 'kg',
      quantity: 0.2,
      store_id: 'dia',
      item_name: 'Lentejas pardinas 1 kg',
      package_size: 1,
      packages: 1,
      price_cents: 179,
      total_cents: 179,
    },
  ],
  pantry: [{ product_id: 'sal', name: 'Sal', icon: 'package' }],
  total_cents: 4210,
  per_person_day_cents: 301,
  budget_status: 'within',
  store_totals: [
    { store_id: 'mercadona', total_cents: 4590, missing: [] },
    { store_id: 'dia', total_cents: null, missing: ['salmon'] },
  ],
  savings_cents: 380,
};

beforeEach(() => {
  localStorage.clear();
  vi.spyOn(catalog, 'fetchStores').mockResolvedValue([
    { id: 'mercadona', name: 'Mercadona', color: 'teal' },
    { id: 'dia', name: 'Dia', color: 'rose' },
  ]);
  vi.spyOn(catalog, 'fetchCategories').mockResolvedValue([]);
  vi.spyOn(catalog, 'fetchCatalogInfo').mockResolvedValue({ demo: true });
});

describe('PlannerWizard', () => {
  it('guía en 3 pasos y muestra el resultado (CA12)', async () => {
    const user = userEvent.setup();
    const create = vi.spyOn(plans, 'createPlan').mockResolvedValue(plan);
    render(<PlannerWizard />);

    expect(screen.getByText('Paso 1 de 3')).toBeInTheDocument();
    await user.click(screen.getByRole('button', { name: 'Más personas' }));
    await user.click(screen.getByRole('button', { name: 'Siguiente' }));

    expect(screen.getByText('Paso 2 de 3')).toBeInTheDocument();
    await user.click(screen.getByRole('button', { name: 'Vegetariana' }));
    await user.click(screen.getByRole('button', { name: 'Siguiente' }));

    expect(screen.getByText('Paso 3 de 3')).toBeInTheDocument();
    await user.click(screen.getByRole('button', { name: 'Crear mi plan' }));

    expect(create).toHaveBeenCalledWith(
      expect.objectContaining({ people: 3, diets: ['vegetariana'] }),
    );
    expect(await screen.findByText('Lentejas estofadas')).toBeInTheDocument();
    expect(screen.getByText('Dentro de tu presupuesto')).toBeInTheDocument();
    expect(screen.getByText(/Ahorras/)).toBeInTheDocument();
    expect(screen.getByText('Lentejas pardinas 1 kg')).toBeInTheDocument();
    expect(screen.getByText(/Le falta: salmon/)).toBeInTheDocument();
  });

  it('sale relleno con el perfil si hay sesión (perfil CA6)', async () => {
    saveSession({
      access_token: 'a',
      refresh_token: 'r',
      user: { id: '1', email: 'a@b.es', name: 'Ana' },
    });
    vi.spyOn(profile, 'fetchMe').mockResolvedValue({
      user: { id: '1', email: 'a@b.es', name: 'Ana' },
      profile: {
        household_size: 5,
        postal_code: '',
        preferred_store: '',
        meals: ['cena'],
        diets: [],
        allergens: [],
        excluded_products: [],
      },
    });
    render(<PlannerWizard />);
    expect(await screen.findByText('5')).toBeInTheDocument();
  });
});
