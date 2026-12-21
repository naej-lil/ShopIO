import { useState } from 'react';
import { useCatalog } from '../../controllers/useCatalog';
import { usePlanner } from '../../controllers/usePlanner';
import { useSession } from '../../controllers/useSession';
import { ALLERGENS, DIETS, MEALS } from '../../models/format';
import type { PlanRequestView } from '../../models/plans';
import { PlanMenu, PlanSummary, ShoppingList, StoreComparison } from './PlanResult';
import { Button, buttonClasses } from './ui/Button';
import { Card } from './ui/Card';
import { Chip } from './ui/Chip';
import { Icon } from './ui/Icon';
import { Notice } from './ui/Notice';
import { Stepper } from './ui/Stepper';
import { TextField } from './ui/TextField';

const toggle = <T,>(list: T[], value: T) =>
  list.includes(value) ? list.filter((v) => v !== value) : [...list, value];
const euros = (cents: number) => String(Math.round(cents / 100));

/** Spec planificador/plan-semanal CA12: asistente de 3 pasos + resultado. */
export default function PlannerWizard() {
  const catalog = useCatalog();
  const { user } = useSession();
  const { request, update, state, submit, edit, save, store } = usePlanner();
  const [step, setStep] = useState(1);
  const [planName, setPlanName] = useState('Mi semana');

  if (state.status === 'calculating') {
    return (
      <Card className="flex flex-col items-center gap-4 py-12 text-center" role="status">
        <Icon
          name="cooking-pot"
          size={48}
          className="text-primary animate-bounce motion-reduce:animate-none"
        />
        <p className="text-lg font-bold">Calculando tu plan…</p>
        <p className="text-fg-muted">Estamos comparando precios y eligiendo recetas.</p>
      </Card>
    );
  }

  if (state.status === 'done') {
    const plan = state.plan;
    return (
      <div className="flex flex-col gap-6">
        <PlanSummary plan={plan} />
        <div className="flex flex-wrap gap-3">
          <Button variant="secondary" icon="arrow-left" onClick={edit}>
            Cambiar datos
          </Button>
          <Button variant="ghost" icon="refresh-cw" onClick={submit}>
            Volver a calcular
          </Button>
        </div>
        {user ? (
          <Card className="flex flex-col gap-3 sm:flex-row sm:items-end">
            <TextField
              label="Nombre del plan"
              value={planName}
              onChange={(e) => setPlanName(e.target.value)}
              className="flex-1"
            />
            <Button
              icon="save"
              onClick={() => store(planName)}
              disabled={save.status === 'saving' || save.status === 'saved'}
            >
              {save.status === 'saved'
                ? 'Guardado'
                : save.status === 'saving'
                  ? 'Guardando…'
                  : 'Guardar plan'}
            </Button>
            {save.status === 'error' && (
              <p className="text-danger text-sm font-semibold">{save.message}</p>
            )}
          </Card>
        ) : (
          <Notice icon="user">
            <a href="/registro" className="underline">
              Crea una cuenta
            </a>{' '}
            para guardar tus planes y que ShopIO recuerde tus preferencias.
          </Notice>
        )}
        <PlanMenu plan={plan} />
        <ShoppingList plan={plan} catalog={catalog} />
        <StoreComparison plan={plan} catalog={catalog} />
      </div>
    );
  }

  const next = () => setStep((s) => Math.min(3, s + 1));
  const back = () => setStep((s) => Math.max(1, s - 1));

  return (
    <Card as="section" className="flex flex-col gap-6">
      <div className="flex flex-col gap-2">
        <p className="text-primary text-sm font-bold">Paso {step} de 3</p>
        <div className="grid grid-cols-3 gap-2" aria-hidden>
          {[1, 2, 3].map((n) => (
            <span
              key={n}
              className={`h-2 rounded-full ${n <= step ? 'bg-primary' : 'bg-surface-muted'}`}
            />
          ))}
        </div>
      </div>

      {step === 1 && (
        <div className="flex flex-col gap-6">
          <h2 className="text-xl font-bold">¿Cuánto quieres gastar y para quién?</h2>
          <div className="grid grid-cols-2 gap-4">
            <TextField
              label="Mínimo (€)"
              inputMode="numeric"
              value={euros(request.budget_min_cents)}
              onChange={(e) =>
                update({
                  budget_min_cents:
                    Math.max(0, Number.parseInt(e.target.value || '0', 10) || 0) * 100,
                })
              }
            />
            <TextField
              label="Máximo (€)"
              inputMode="numeric"
              value={euros(request.budget_max_cents)}
              onChange={(e) =>
                update({
                  budget_max_cents:
                    Math.max(0, Number.parseInt(e.target.value || '0', 10) || 0) * 100,
                })
              }
            />
          </div>
          <div className="flex flex-wrap gap-8">
            <Stepper
              label="Personas"
              value={request.people}
              min={1}
              max={12}
              onChange={(people) => update({ people })}
            />
            <Stepper
              label="Días"
              value={request.days}
              min={1}
              max={14}
              onChange={(days) => update({ days })}
            />
          </div>
        </div>
      )}

      {step === 2 && (
        <div className="flex flex-col gap-6">
          <h2 className="text-xl font-bold">¿Qué comidas y cómo comes?</h2>
          <fieldset className="flex flex-col gap-2">
            <legend className="mb-2 font-bold">Comidas que quieres planificar</legend>
            <div className="flex flex-wrap gap-2">
              {MEALS.map((m) => (
                <Chip
                  key={m.id}
                  label={m.label}
                  pressed={request.meals.includes(m.id)}
                  onToggle={() => update({ meals: toggle(request.meals, m.id) })}
                />
              ))}
            </div>
            {request.meals.length === 0 && (
              <p className="text-danger text-sm font-semibold">Elige al menos una comida.</p>
            )}
          </fieldset>
          <fieldset className="flex flex-col gap-2">
            <legend className="mb-2 font-bold">Dieta</legend>
            <div className="flex flex-wrap gap-2">
              {DIETS.map((d) => (
                <Chip
                  key={d.id}
                  label={d.label}
                  pressed={request.diets.includes(d.id)}
                  onToggle={() => update({ diets: toggle(request.diets, d.id) })}
                />
              ))}
            </div>
          </fieldset>
          <fieldset className="flex flex-col gap-2">
            <legend className="mb-2 font-bold">Alergias e intolerancias</legend>
            <div className="flex flex-wrap gap-2">
              {ALLERGENS.map((a) => (
                <Chip
                  key={a.id}
                  label={a.label}
                  pressed={request.allergens.includes(a.id)}
                  onToggle={() => update({ allergens: toggle(request.allergens, a.id) })}
                />
              ))}
            </div>
          </fieldset>
        </div>
      )}

      {step === 3 && (
        <div className="flex flex-col gap-6">
          <h2 className="text-xl font-bold">¿Dónde prefieres comprar?</h2>
          <div className="grid gap-3 sm:grid-cols-2">
            {(
              [
                {
                  mode: 'multi',
                  title: 'Donde sea más barato',
                  text: 'Cada producto en el súper que mejor precio tenga. Ahorras más.',
                  icon: 'piggy-bank',
                },
                {
                  mode: 'single',
                  title: 'En un solo súper',
                  text: 'Toda la compra en el mismo sitio. Un solo viaje.',
                  icon: 'store',
                },
              ] as const
            ).map((option) => (
              <button
                key={option.mode}
                type="button"
                aria-pressed={request.store_mode === option.mode}
                onClick={() =>
                  update({
                    store_mode: option.mode,
                    store:
                      option.mode === 'multi'
                        ? null
                        : (request.store ?? catalog?.stores[0]?.id ?? null),
                  } satisfies Partial<PlanRequestView>)
                }
                className={`rounded-card flex flex-col gap-2 border-2 p-4 text-left ${
                  request.store_mode === option.mode
                    ? 'border-primary bg-primary-soft'
                    : 'border-border bg-surface hover:border-primary'
                }`}
              >
                <Icon name={option.icon} size={28} className="text-primary" />
                <span className="text-lg font-bold">{option.title}</span>
                <span className="text-fg-muted">{option.text}</span>
              </button>
            ))}
          </div>
          {request.store_mode === 'single' && catalog && (
            <fieldset className="flex flex-col gap-2">
              <legend className="mb-2 font-bold">Elige el supermercado</legend>
              <div className="flex flex-wrap gap-2">
                {catalog.stores.map((s) => (
                  <Chip
                    key={s.id}
                    label={s.name}
                    icon="store"
                    pressed={request.store === s.id}
                    onToggle={() => update({ store: s.id })}
                  />
                ))}
              </div>
            </fieldset>
          )}
        </div>
      )}

      {state.status === 'error' && (
        <Notice tone="danger" icon="circle-alert">
          {state.message}
        </Notice>
      )}

      <div className="flex flex-wrap justify-between gap-3">
        {step > 1 ? (
          <Button variant="ghost" icon="arrow-left" onClick={back}>
            Atrás
          </Button>
        ) : (
          <a href="/" className={buttonClasses('ghost')}>
            Cancelar
          </a>
        )}
        {step < 3 ? (
          <Button onClick={next} disabled={step === 2 && request.meals.length === 0}>
            Siguiente
          </Button>
        ) : (
          <Button icon="sparkles" onClick={submit}>
            Crear mi plan
          </Button>
        )}
      </div>
    </Card>
  );
}
