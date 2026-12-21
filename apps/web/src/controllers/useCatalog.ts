import { useEffect, useState } from 'react';
import {
  fetchCatalogInfo,
  fetchCategories,
  fetchStores,
  type CategoryView,
  type StoreView,
} from '../models/catalog';

export interface CatalogData {
  stores: StoreView[];
  categories: CategoryView[];
  demo: boolean;
}

let cache: Promise<CatalogData> | null = null;

function loadCatalog(): Promise<CatalogData> {
  cache ??= Promise.all([fetchStores(), fetchCategories(), fetchCatalogInfo()])
    .then(([stores, categories, info]) => ({ stores, categories, demo: info.demo }))
    .catch((error: unknown) => {
      cache = null;
      throw error;
    });
  return cache;
}

/** Datos de referencia (cadenas, categorías, si los precios son de ejemplo). Se cargan una vez. */
export function useCatalog(): CatalogData | null {
  const [data, setData] = useState<CatalogData | null>(null);
  useEffect(() => {
    let active = true;
    loadCatalog()
      .then((d) => active && setData(d))
      .catch(() => undefined);
    return () => {
      active = false;
    };
  }, []);
  return data;
}

export function resetCatalogCache() {
  cache = null;
}
