import { dietLabel } from '../../models/format';
import type { RecipeSummaryView } from '../../models/recipes';
import { Badge } from './ui/Badge';
import { Icon, IconBubble } from './ui/Icon';

export function RecipeCard({ recipe }: { recipe: RecipeSummaryView }) {
  return (
    <a
      href={`/receta?slug=${encodeURIComponent(recipe.id)}`}
      className="group rounded-card bg-surface shadow-card flex h-full flex-col gap-3 p-4 transition-transform duration-150 hover:-translate-y-0.5 motion-reduce:transition-none sm:p-6"
    >
      <div className="flex items-center gap-3">
        <IconBubble name={recipe.icon} />
        <h3 className="group-hover:text-primary text-lg font-bold">{recipe.name}</h3>
      </div>
      <p className="text-fg-muted">{recipe.description}</p>
      <div className="text-fg-muted mt-auto flex flex-wrap items-center gap-2 text-sm font-semibold">
        <span className="inline-flex items-center gap-1">
          <Icon name="clock" size={16} /> {recipe.minutes} min
        </span>
        <span aria-hidden>·</span>
        <span>{recipe.difficulty === 'facil' ? 'Fácil' : 'Media'}</span>
        {recipe.diets.map((d) => (
          <Badge key={d} tone="success" icon="leaf">
            {dietLabel(d)}
          </Badge>
        ))}
      </div>
    </a>
  );
}
