// Spec planificador/plan-semanal — CA12; catalogo/productos-y-precios — CA4 (extremo a extremo, API simulada).
import { expect, test } from '@playwright/test';

const plan = {
  request: {
    budget_min_cents: 0,
    budget_max_cents: 6000,
    people: 2,
    days: 1,
    meals: ['comida'],
    diets: [],
    allergens: [],
    excluded_products: [],
    store_mode: 'multi',
    store: null,
  },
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
  total_cents: 179,
  per_person_day_cents: 89,
  budget_status: 'within',
  store_totals: [{ store_id: 'dia', total_cents: 179, missing: [] }],
  savings_cents: 0,
};

test('crea un plan con el asistente', async ({ page }) => {
  await page.route('**/api/stores', (r) =>
    r.fulfill({ json: [{ id: 'dia', name: 'Dia', color: 'rose' }] }),
  );
  await page.route('**/api/categories', (r) => r.fulfill({ json: [] }));
  await page.route('**/api/catalog/info', (r) => r.fulfill({ json: { demo: true } }));
  await page.route('**/api/plans', (r) => r.fulfill({ json: plan }));

  await page.goto('/planificar');
  await expect(page.getByText('Precios de ejemplo')).toBeVisible();
  await page.getByRole('button', { name: 'Siguiente' }).click();
  await page.getByRole('button', { name: 'Siguiente' }).click();
  await page.getByRole('button', { name: 'Crear mi plan' }).click();

  await expect(page.getByText('Dentro de tu presupuesto')).toBeVisible();
  await expect(page.getByRole('link', { name: /Lentejas estofadas/ })).toBeVisible();
  await page.getByRole('checkbox').first().check();
  await expect(page.getByRole('checkbox').first()).toBeChecked();
  await expect(page.getByText('Lentejas pardinas 1 kg').locator('..')).toHaveClass(/line-through/);
});
