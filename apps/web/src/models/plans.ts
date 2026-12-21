import { request } from './api';
import type { PlanRequestView } from './generated/PlanRequestView';
import type { PlanView } from './generated/PlanView';

export type { PlanRequestView, PlanView };

export const DEFAULT_PLAN_REQUEST: PlanRequestView = {
  budget_min_cents: 0,
  budget_max_cents: 6000,
  people: 2,
  days: 7,
  meals: ['comida', 'cena'],
  diets: [],
  allergens: [],
  excluded_products: [],
  store_mode: 'multi',
  store: null,
};

export function createPlan(data: PlanRequestView): Promise<PlanView> {
  return request<PlanView>('/api/plans', { method: 'POST', body: JSON.stringify(data) });
}
