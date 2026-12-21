import { useState } from 'react';
import { useResource } from '../../controllers/useResource';
import type { Diet } from '../../models/generated/Diet';
import type { Meal } from '../../models/generated/Meal';
import { DIETS, MEALS } from '../../models/format';
import { fetchRecipes } from '../../models/recipes';
import { RecipeCard } from './RecipeCard';
import { Chip } from './ui/Chip';
import { EmptyState } from './ui/EmptyState';
import { Icon } from './ui/Icon';
import { Notice } from './ui/Notice';
import { SkeletonList } from './ui/Skeleton';

/** Spec recetas/recetario CA1. */
export default function RecipesPage() {
  const [q, setQ] = useState('');
  const [meal, setMeal] = useState<Meal | undefined>();
  const [diet, setDiet] = useState<Diet | undefined>();
  const recipes = useResource(() => fetchRecipes({ q, meal, diet }), [q, meal, diet]);

  return (
    <div className="flex flex-col gap-6">
      <div className="relative">
        <label htmlFor="buscar-receta" className="sr-only">
          Buscar receta
        </label>
        <Icon
          name="search"
          size={22}
          className="text-fg-muted pointer-events-none absolute top-1/2 left-4 -translate-y-1/2"
        />
        <input
          id="buscar-receta"
          type="search"
          value={q}
          onChange={(e) => setQ(e.target.value)}
          placeholder="Busca tortilla, lentejas, crema…"
          className="border-border bg-surface shadow-card focus:border-primary min-h-14 w-full rounded-2xl border-2 pr-4 pl-12 text-lg outline-none"
        />
      </div>
      <div className="flex flex-col gap-3">
        <div className="flex flex-wrap gap-2" role="group" aria-label="Comida del día">
          {MEALS.map((m) => (
            <Chip
              key={m.id}
              label={m.label}
              pressed={meal === m.id}
              onToggle={() => setMeal(meal === m.id ? undefined : m.id)}
            />
          ))}
        </div>
        <div className="flex flex-wrap gap-2" role="group" aria-label="Dieta">
          {DIETS.map((d) => (
            <Chip
              key={d.id}
              label={d.label}
              icon="leaf"
              pressed={diet === d.id}
              onToggle={() => setDiet(diet === d.id ? undefined : d.id)}
            />
          ))}
        </div>
      </div>

      <section aria-live="polite">
        <h2 className="sr-only">Recetas</h2>
        {recipes.status === 'loading' && <SkeletonList label="Cargando recetas…" />}
        {recipes.status === 'error' && (
          <Notice tone="danger" icon="circle-alert">
            {recipes.message}
          </Notice>
        )}
        {recipes.status === 'ready' && recipes.data.length === 0 && (
          <EmptyState icon="chef-hat" title="No hay recetas con esos filtros">
            Prueba a quitar alguno.
          </EmptyState>
        )}
        {recipes.status === 'ready' && recipes.data.length > 0 && (
          <ul className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
            {recipes.data.map((r) => (
              <li key={r.id}>
                <RecipeCard recipe={r} />
              </li>
            ))}
          </ul>
        )}
      </section>
    </div>
  );
}
