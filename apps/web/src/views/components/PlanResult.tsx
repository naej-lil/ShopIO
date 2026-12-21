import { useState } from 'react';
import type { CatalogData } from '../../controllers/useCatalog';
import { formatPrice, formatQuantity, mealLabel } from '../../models/format';
import type { PlanView } from '../../models/plans';
import { Badge, type Tone } from './ui/Badge';
import { Card } from './ui/Card';
import { Icon, IconBubble } from './ui/Icon';
import { Price } from './ui/Price';
import { StoreTag } from './ui/StoreTag';

const budget: Record<PlanView['budget_status'], { tone: Tone; label: string; icon: string }> = {
  within: { tone: 'success', label: 'Dentro de tu presupuesto', icon: 'circle-check' },
  under: { tone: 'success', label: 'Por debajo de tu presupuesto', icon: 'piggy-bank' },
  over: { tone: 'danger', label: 'Se pasa de tu presupuesto', icon: 'circle-alert' },
};

/** DESIGN.md · PlanSummary. */
export function PlanSummary({ plan }: { plan: PlanView }) {
  const status = budget[plan.budget_status];
  const over = plan.total_cents - plan.request.budget_max_cents;
  return (
    <Card className="bg-primary text-on-primary flex flex-col gap-4">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <p className="font-semibold opacity-90">Total de la compra</p>
          <Price cents={plan.total_cents} size="xl" />
        </div>
        <span className="bg-surface rounded-full">
          <Badge tone={status.tone} icon={status.icon}>
            {status.label}
          </Badge>
        </span>
      </div>
      <p className="font-semibold">
        {formatPrice(plan.per_person_day_cents)} por persona y día · {plan.request.people}{' '}
        {plan.request.people === 1 ? 'persona' : 'personas'} · {plan.request.days}{' '}
        {plan.request.days === 1 ? 'día' : 'días'}
      </p>
      {plan.savings_cents > 0 && (
        <p className="bg-accent text-on-accent inline-flex items-center gap-2 self-start rounded-2xl px-4 py-2 font-extrabold">
          <Icon name="piggy-bank" size={22} /> ¡Ahorras {formatPrice(plan.savings_cents)} frente al
          súper más caro!
        </p>
      )}
      {plan.budget_status === 'over' && (
        <p className="bg-surface text-danger rounded-2xl p-3 font-semibold">
          Te faltan {formatPrice(over)}. Prueba con menos días, quita alguna comida o compra en
          varios supermercados.
        </p>
      )}
    </Card>
  );
}

export function PlanMenu({ plan }: { plan: PlanView }) {
  return (
    <section className="flex flex-col gap-3">
      <h2 className="text-xl font-bold">Tu menú</h2>
      <ol className="grid gap-3 sm:grid-cols-2">
        {plan.days.map((day) => (
          <Card as="li" key={day.day} className="flex flex-col gap-3">
            <h3 className="text-lg font-bold">Día {day.day}</h3>
            <ul className="flex flex-col gap-2">
              {day.meals.map((m) => (
                <li key={m.meal}>
                  <a
                    href={`/receta?slug=${encodeURIComponent(m.recipe.id)}&people=${plan.request.people}`}
                    className="hover:bg-primary-soft flex items-center gap-3 rounded-2xl p-2"
                  >
                    <IconBubble name={m.recipe.icon} />
                    <span className="flex flex-col">
                      <span className="text-fg-muted text-sm font-bold">{mealLabel(m.meal)}</span>
                      <span className="font-bold">{m.recipe.name}</span>
                      <span className="text-fg-muted text-sm">{m.recipe.minutes} min</span>
                    </span>
                  </a>
                </li>
              ))}
            </ul>
          </Card>
        ))}
      </ol>
    </section>
  );
}

/** DESIGN.md · ShoppingList: agrupada por supermercado, con casillas. */
export function ShoppingList({ plan, catalog }: { plan: PlanView; catalog: CatalogData | null }) {
  const [checked, setChecked] = useState<Set<string>>(new Set());
  const storeName = (id: string) => catalog?.stores.find((s) => s.id === id)?.name ?? id;
  const groups = [...new Set(plan.items.map((i) => i.store_id))];
  const toggle = (id: string) =>
    setChecked((current) => {
      const next = new Set(current);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });

  return (
    <section className="flex flex-col gap-3">
      <h2 className="text-xl font-bold">Lista de la compra</h2>
      {groups.map((store) => {
        const items = plan.items.filter((i) => i.store_id === store);
        const total = items.reduce((sum, i) => sum + i.total_cents, 0);
        return (
          <Card key={store} className="flex flex-col gap-3">
            <div className="flex items-center justify-between">
              <StoreTag id={store} name={storeName(store)} />
              <Price cents={total} />
            </div>
            <ul className="divide-border flex flex-col divide-y">
              {items.map((item) => (
                <li key={item.product_id}>
                  <label className="flex min-h-12 cursor-pointer items-center gap-3 py-2">
                    <input
                      type="checkbox"
                      className="size-6 accent-(--color-primary)"
                      checked={checked.has(item.product_id)}
                      onChange={() => toggle(item.product_id)}
                    />
                    <Icon name={item.icon} size={20} className="text-primary" />
                    <span
                      className={`flex flex-1 flex-col ${checked.has(item.product_id) ? 'text-fg-muted line-through' : ''}`}
                    >
                      <span className="font-bold">
                        {item.packages > 1 ? `${item.packages} × ` : ''}
                        {item.item_name}
                      </span>
                      <span className="text-fg-muted text-sm">
                        Necesitas {formatQuantity(item.quantity, item.unit)}
                      </span>
                    </span>
                    <Price cents={item.total_cents} size="sm" />
                  </label>
                </li>
              ))}
            </ul>
          </Card>
        );
      })}
      {plan.pantry.length > 0 && (
        <Card className="flex flex-col gap-2">
          <h3 className="font-bold">Lo que necesitas tener en casa</h3>
          <p className="flex flex-wrap gap-2">
            {plan.pantry.map((p) => (
              <Badge key={p.product_id} icon={p.icon}>
                {p.name}
              </Badge>
            ))}
          </p>
        </Card>
      )}
    </section>
  );
}

export function StoreComparison({
  plan,
  catalog,
}: {
  plan: PlanView;
  catalog: CatalogData | null;
}) {
  const storeName = (id: string) => catalog?.stores.find((s) => s.id === id)?.name ?? id;
  return (
    <section className="flex flex-col gap-3">
      <h2 className="text-xl font-bold">¿Y si lo compras todo en un solo súper?</h2>
      <Card>
        <ul className="divide-border flex flex-col divide-y">
          {plan.store_totals.map((s) => (
            <li key={s.store_id} className="flex min-h-12 items-center justify-between gap-3 py-2">
              <StoreTag id={s.store_id} name={storeName(s.store_id)} />
              {s.total_cents === null ? (
                <span className="text-fg-muted text-sm">Le falta: {s.missing.join(', ')}</span>
              ) : (
                <Price cents={s.total_cents} />
              )}
            </li>
          ))}
        </ul>
      </Card>
    </section>
  );
}
