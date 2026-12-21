// Spec plataforma/salud-api — CA3/CA4 extremo a extremo (la API se simula a nivel de red).
import { expect, test } from '@playwright/test';

test('muestra la versión cuando la API responde', async ({ page }) => {
  await page.route('**/api/health', (route) =>
    route.fulfill({ json: { status: 'ok', version: '9.9.9' } }),
  );
  await page.goto('/estado');
  await expect(page.getByRole('status').filter({ hasText: 'API' })).toHaveText(
    'API operativa · v9.9.9',
  );
});

test('avisa cuando la API no está disponible', async ({ page }) => {
  await page.route('**/api/health', (route) => route.abort());
  await page.goto('/estado');
  await expect(page.getByRole('status').filter({ hasText: 'API' })).toHaveText('API no disponible');
});

test('la portada lleva al planificador y al comparador', async ({ page }) => {
  await page.route('**/api/**', (route) => route.abort());
  await page.goto('/');
  await expect(page.getByRole('heading', { level: 1 })).toContainText('gastando menos');
  await expect(page.getByRole('link', { name: /Planificar mi semana/ })).toHaveAttribute(
    'href',
    '/planificar',
  );
  await expect(page.getByRole('link', { name: /Comparar precios/ })).toHaveAttribute(
    'href',
    '/comparar',
  );
});
