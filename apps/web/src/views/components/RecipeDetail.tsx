import { useEffect, useState } from 'react';
import { useResource } from '../../controllers/useResource';
import { allergenLabel, dietLabel, formatQuantity, mealLabel } from '../../models/format';
import { fetchRecipe, type RecipeDetailView } from '../../models/recipes';
import { Badge } from './ui/Badge';
import { buttonClasses } from './ui/Button';
import { Card } from './ui/Card';
import { Icon, IconBubble } from './ui/Icon';
import { Notice } from './ui/Notice';
import { Price } from './ui/Price';
import { SkeletonList } from './ui/Skeleton';
import { Stepper } from './ui/Stepper';

export function RecipeView({
  recipe,
  people,
  onPeople,
}: {
  recipe: RecipeDetailView;
  people: number;
  onPeople: (n: number) => void;
}) {
  return (
    <article className="flex flex-col gap-6">
      <header className="flex flex-col gap-3">
        <a href="/recetas" className="text-primary inline-flex items-center gap-1 font-bold">
          <Icon name="arrow-left" size={18} /> Todas las recetas
        </a>
        <div className="flex items-center gap-4">
          <IconBubble name={recipe.icon} size="lg" />
          <div>
            <h1 className="text-2xl font-extrabold sm:text-3xl">{recipe.name}</h1>
            <p className="text-fg-muted">{recipe.description}</p>
          </div>
        </div>
        <div className="flex flex-wrap items-center gap-2 text-sm font-semibold">
          <Badge icon="clock">{recipe.minutes} min</Badge>
          <Badge>{recipe.difficulty === 'facil' ? 'Fácil' : 'Media'}</Badge>
          {recipe.meals.map((m) => (
            <Badge key={m}>{mealLabel(m)}</Badge>
          ))}
          {recipe.diets.map((d) => (
            <Badge key={d} tone="success" icon="leaf">
              {dietLabel(d)}
            </Badge>
          ))}
        </div>
      </header>

      <div className="grid gap-6 md:grid-cols-[1fr_1.4fr]">
        <Card className="flex flex-col gap-4 self-start">
          <Stepper label="Personas" value={people} min={1} max={12} onChange={onPeople} />
          <p className="flex items-baseline justify-between gap-2">
            <span className="font-bold">Coste aproximado</span>
            <Price cents={recipe.estimated_cost_cents} size="lg" className="text-primary" />
          </p>
          <h2 className="text-xl font-bold">Ingredientes</h2>
          <ul className="flex flex-col gap-2">
            {recipe.ingredients.map((i) => (
              <li key={i.product_id} className="flex items-center gap-3">
                <Icon name={i.icon} size={20} className="text-primary" />
                <span className="flex-1">
                  {i.name}
                  {i.note && <span className="text-fg-muted"> ({i.note})</span>}
                </span>
                {i.pantry ? (
                  <Badge>En casa</Badge>
                ) : (
                  <span className="font-bold tabular-nums">
                    {formatQuantity(i.quantity, i.unit)}
                  </span>
                )}
              </li>
            ))}
          </ul>
          {recipe.allergens.length > 0 && (
            <div className="flex flex-col gap-2">
              <h3 className="font-bold">Alérgenos</h3>
              <div className="flex flex-wrap gap-2">
                {recipe.allergens.map((a) => (
                  <Badge key={a} tone="warning" icon="triangle-alert">
                    {allergenLabel(a)}
                  </Badge>
                ))}
              </div>
              <p className="text-fg-muted text-sm">
                Revisa siempre el etiquetado de los productos que compres.
              </p>
            </div>
          )}
        </Card>

        <Card className="flex flex-col gap-4">
          <h2 className="text-xl font-bold">Paso a paso</h2>
          <ol className="flex flex-col gap-4">
            {recipe.steps.map((step, index) => (
              <li key={step} className="flex gap-3">
                <span className="bg-primary text-on-primary inline-flex size-9 shrink-0 items-center justify-center rounded-full font-extrabold">
                  {index + 1}
                </span>
                <p className="pt-1.5">{step}</p>
              </li>
            ))}
          </ol>
          <a href="/planificar" className={buttonClasses('secondary')}>
            <Icon name="calendar-days" size={20} /> Planificar mi semana
          </a>
        </Card>
      </div>

      <p className="text-fg-muted text-sm">
        Receta de {recipe.author} · Licencia {recipe.license}
        {recipe.source_url && (
          <>
            {' · '}
            <a href={recipe.source_url} className="underline" rel="noopener noreferrer">
              Fuente original
            </a>
          </>
        )}
      </p>
    </article>
  );
}

/** Spec recetas/recetario CA2: ficha con raciones ajustables. Lee `?slug=` y `?people=` de la URL (página client:only). */
export default function RecipeDetail() {
  const [params] = useState(() => new URLSearchParams(window.location.search));
  const slug = params.get('slug') ?? '';
  const [people, setPeople] = useState<number | undefined>(() => {
    const fromUrl = Number.parseInt(params.get('people') ?? '', 10);
    return fromUrl >= 1 && fromUrl <= 12 ? fromUrl : undefined;
  });
  const recipe = useResource(
    () => (slug ? fetchRecipe(slug, people) : Promise.reject(new Error('sin receta'))),
    [slug, people],
  );

  useEffect(() => {
    if (recipe.status === 'ready') document.title = `${recipe.data.name} · ShopIO`;
  }, [recipe]);

  if (recipe.status === 'loading') return <SkeletonList count={2} label="Cargando receta…" />;
  if (recipe.status === 'error') {
    return (
      <Notice tone="danger" icon="circle-alert">
        {recipe.code === 'not_found' || !slug ? 'No encontramos esa receta.' : recipe.message}{' '}
        <a href="/recetas" className="underline">
          Ver todas las recetas
        </a>
      </Notice>
    );
  }
  return (
    <RecipeView recipe={recipe.data} people={people ?? recipe.data.people} onPeople={setPeople} />
  );
}
