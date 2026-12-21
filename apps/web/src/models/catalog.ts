import { query, request } from './api';
import type { CatalogInfoView } from './generated/CatalogInfoView';
import type { CategoryView } from './generated/CategoryView';
import type { ProductComparisonView } from './generated/ProductComparisonView';
import type { StoreView } from './generated/StoreView';

export type { CatalogInfoView, CategoryView, ProductComparisonView, StoreView };

export interface ProductFilters {
  q?: string;
  category?: string;
  store?: string;
  minPrice?: number;
  maxPrice?: number;
}

export const fetchStores = () => request<StoreView[]>('/api/stores');
export const fetchCategories = () => request<CategoryView[]>('/api/categories');
export const fetchCatalogInfo = () => request<CatalogInfoView>('/api/catalog/info');

export function searchProducts(filters: ProductFilters): Promise<ProductComparisonView[]> {
  return request<ProductComparisonView[]>(
    `/api/products${query({
      q: filters.q,
      category: filters.category,
      store: filters.store,
      min_price: filters.minPrice,
      max_price: filters.maxPrice,
    })}`,
  );
}
