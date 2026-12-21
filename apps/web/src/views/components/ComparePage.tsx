import { useState } from 'react';
import { useCatalog } from '../../controllers/useCatalog';
import { useProductSearch } from '../../controllers/useProductSearch';
import { ProductCard } from './ProductCard';
import { Chip } from './ui/Chip';
import { EmptyState } from './ui/EmptyState';
import { Icon } from './ui/Icon';
import { Notice } from './ui/Notice';
import { SkeletonList } from './ui/Skeleton';

const toCents = (euros: string) => {
  const value = Number.parseFloat(euros.replace(',', '.'));
  return Number.isFinite(value) && value >= 0 ? Math.round(value * 100) : undefined;
};

/** Spec comparador/busqueda. */
export default function ComparePage() {
  const catalog = useCatalog();
  const [q, setQ] = useState('');
  const [category, setCategory] = useState<string | undefined>();
  const [store, setStore] = useState<string | undefined>();
  const [minPrice, setMinPrice] = useState('');
  const [maxPrice, setMaxPrice] = useState('');
  const results = useProductSearch({
    q,
    category,
    store,
    minPrice: toCents(minPrice),
    maxPrice: toCents(maxPrice),
  });

  const priceInput =
    'min-h-12 w-full rounded-2xl border-2 border-border bg-surface px-4 text-base outline-none focus:border-primary';

  return (
    <div className="flex flex-col gap-6">
      <div className="relative">
        <label htmlFor="buscar" className="sr-only">
          Buscar producto
        </label>
        <Icon
          name="search"
          size={22}
          className="text-fg-muted pointer-events-none absolute top-1/2 left-4 -translate-y-1/2"
        />
        <input
          id="buscar"
          type="search"
          value={q}
          onChange={(e) => setQ(e.target.value)}
          placeholder="Busca leche, huevos, arroz…"
          autoComplete="off"
          className="border-border bg-surface shadow-card focus:border-primary min-h-14 w-full rounded-2xl border-2 pr-4 pl-12 text-lg outline-none"
        />
      </div>

      {catalog && (
        <div className="flex flex-col gap-4">
          <fieldset className="flex flex-col gap-2">
            <legend className="mb-2 font-bold">Categoría</legend>
            <div className="flex flex-wrap gap-2">
              {catalog.categories.map((c) => (
                <Chip
                  key={c.id}
                  label={c.name}
                  icon={c.icon}
                  pressed={category === c.id}
                  onToggle={() => setCategory(category === c.id ? undefined : c.id)}
                />
              ))}
            </div>
          </fieldset>

          <div className="grid gap-4 sm:grid-cols-2">
            <fieldset>
              <legend className="mb-2 font-bold">Supermercado</legend>
              <div className="flex flex-wrap gap-2">
                {catalog.stores.map((s) => (
                  <Chip
                    key={s.id}
                    label={s.name}
                    icon="store"
                    pressed={store === s.id}
                    onToggle={() => setStore(store === s.id ? undefined : s.id)}
                  />
                ))}
              </div>
            </fieldset>
            <fieldset>
              <legend className="mb-2 font-bold">Precio (€)</legend>
              <div className="flex items-center gap-2">
                <input
                  aria-label="Precio mínimo en euros"
                  inputMode="decimal"
                  placeholder="Desde"
                  value={minPrice}
                  onChange={(e) => setMinPrice(e.target.value)}
                  className={priceInput}
                />
                <span aria-hidden className="text-fg-muted">
                  –
                </span>
                <input
                  aria-label="Precio máximo en euros"
                  inputMode="decimal"
                  placeholder="Hasta"
                  value={maxPrice}
                  onChange={(e) => setMaxPrice(e.target.value)}
                  className={priceInput}
                />
              </div>
            </fieldset>
          </div>
        </div>
      )}

      <section aria-live="polite" aria-busy={results.status === 'loading'}>
        <h2 className="sr-only">Resultados</h2>
        {results.status === 'loading' && <SkeletonList label="Buscando precios…" />}
        {results.status === 'error' && (
          <Notice tone="danger" icon="circle-alert">
            {results.message}
          </Notice>
        )}
        {results.status === 'ready' && results.data.length === 0 && (
          <EmptyState icon="search-x" title="No hemos encontrado nada">
            Prueba con otra palabra o quita algún filtro.
          </EmptyState>
        )}
        {results.status === 'ready' && results.data.length > 0 && (
          <>
            <p className="text-fg-muted mb-3">
              {results.data.length} {results.data.length === 1 ? 'producto' : 'productos'}
            </p>
            <div className="grid gap-4 md:grid-cols-2">
              {results.data.map((p) => (
                <ProductCard key={p.id} product={p} stores={catalog?.stores ?? []} />
              ))}
            </div>
          </>
        )}
      </section>
    </div>
  );
}
