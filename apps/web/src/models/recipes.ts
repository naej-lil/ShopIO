import { query, request } from './api';
import type { Diet } from './generated/Diet';
import type { Meal } from './generated/Meal';
import type { RecipeDetailView } from './generated/RecipeDetailView';
import type { RecipeSummaryView } from './generated/RecipeSummaryView';

export type { RecipeDetailView, RecipeSummaryView };

export function fetchRecipes(filters: { q?: string; meal?: Meal; diet?: Diet } = {}) {
  return request<RecipeSummaryView[]>(`/api/recipes${query({ ...filters })}`);
}

export function fetchRecipe(slug: string, people?: number) {
  return request<RecipeDetailView>(`/api/recipes/${encodeURIComponent(slug)}${query({ people })}`);
}
