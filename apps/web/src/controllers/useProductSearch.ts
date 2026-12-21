import { useEffect, useState } from 'react';
import { searchProducts, type ProductComparisonView, type ProductFilters } from '../models/catalog';
import { toResourceError, type Resource } from './useResource';

/** Busca con debounce de 300 ms (spec comparador/busqueda). */
export function useProductSearch(
  filters: ProductFilters,
  delay = 300,
): Resource<ProductComparisonView[]> {
  const key = JSON.stringify(filters);
  const [result, setResult] = useState<{
    key: string;
    value: Resource<ProductComparisonView[]>;
  } | null>(null);

  useEffect(() => {
    let active = true;
    const timer = setTimeout(() => {
      searchProducts(JSON.parse(key) as ProductFilters)
        .then((data) => active && setResult({ key, value: { status: 'ready', data } }))
        .catch((error: unknown) => active && setResult({ key, value: toResourceError(error) }));
    }, delay);
    return () => {
      active = false;
      clearTimeout(timer);
    };
  }, [key, delay]);

  return result?.key === key ? result.value : { status: 'loading' };
}
