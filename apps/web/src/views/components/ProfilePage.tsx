import { useEffect } from 'react';
import { useCatalog } from '../../controllers/useCatalog';
import { useProfile } from '../../controllers/useProfile';
import { ALLERGENS, DIETS, MEALS, formatPrice } from '../../models/format';
import { getSession } from '../../models/session';
import { Button } from './ui/Button';
import { Card } from './ui/Card';
import { Chip } from './ui/Chip';
import { EmptyState } from './ui/EmptyState';
import { Icon } from './ui/Icon';
import { Notice } from './ui/Notice';
import { SkeletonList } from './ui/Skeleton';
import { Stepper } from './ui/Stepper';
import { TextField } from './ui/TextField';

const toggle = (list: string[], value: string) =>
  list.includes(value) ? list.filter((v) => v !== value) : [...list, value];

function ProfileContent() {
  const catalog = useCatalog();
  const { me, draft, update, save, saving, plans, logout } = useProfile();

  if (me.status === 'loading' || !draft) {
    return me.status === 'error' ? (
      <Notice tone="danger" icon="circle-alert">
        {me.message}
      </Notice>
    ) : (
      <SkeletonList label="Cargando tu perfil…" />
    );
  }
  const user = me.status === 'ready' ? me.data.user : null;

  return (
    <div className="flex flex-col gap-6">
      <header className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h1 className="text-2xl font-extrabold sm:text-3xl">Hola, {user?.name}</h1>
          <p className="text-fg-muted">{user?.email}</p>
        </div>
        <Button
          variant="ghost"
          icon="log-out"
          onClick={() => {
            void logout().then(() => (window.location.href = '/'));
          }}
        >
          Salir
        </Button>
      </header>

      <Card as="section" className="flex flex-col gap-6">
        <h2 className="text-xl font-bold">Tu casa y tus preferencias</h2>
        <p className="text-fg-muted -mt-4">Las usamos para rellenar el planificador por ti.</p>
        <div className="flex flex-wrap items-end gap-6">
          <Stepper
            label="Personas en casa"
            value={draft.household_size}
            min={1}
            max={12}
            onChange={(household_size) => update({ household_size })}
          />
          <TextField
            label="Código postal"
            inputMode="numeric"
            maxLength={5}
            autoComplete="postal-code"
            hint="Para mostrarte los precios de tu zona"
            value={draft.postal_code}
            onChange={(e) => update({ postal_code: e.target.value.replace(/\D/g, '') })}
          />
        </div>
        <fieldset className="flex flex-col gap-2">
          <legend className="mb-2 font-bold">Supermercado preferido</legend>
          <div className="flex flex-wrap gap-2">
            <Chip
              label="Donde sea más barato"
              pressed={draft.preferred_store === ''}
              onToggle={() => update({ preferred_store: '' })}
            />
            {catalog?.stores.map((s) => (
              <Chip
                key={s.id}
                label={s.name}
                icon="store"
                pressed={draft.preferred_store === s.id}
                onToggle={() => update({ preferred_store: s.id })}
              />
            ))}
          </div>
        </fieldset>
        <fieldset className="flex flex-col gap-2">
          <legend className="mb-2 font-bold">Comidas que sueles planificar</legend>
          <div className="flex flex-wrap gap-2">
            {MEALS.map((m) => (
              <Chip
                key={m.id}
                label={m.label}
                pressed={draft.meals.includes(m.id)}
                onToggle={() => update({ meals: toggle(draft.meals, m.id) })}
              />
            ))}
          </div>
        </fieldset>
        <fieldset className="flex flex-col gap-2">
          <legend className="mb-2 font-bold">Dieta</legend>
          <div className="flex flex-wrap gap-2">
            {DIETS.map((d) => (
              <Chip
                key={d.id}
                label={d.label}
                pressed={draft.diets.includes(d.id)}
                onToggle={() => update({ diets: toggle(draft.diets, d.id) })}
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
                pressed={draft.allergens.includes(a.id)}
                onToggle={() => update({ allergens: toggle(draft.allergens, a.id) })}
              />
            ))}
          </div>
        </fieldset>
        {typeof saving === 'object' && (
          <Notice tone="danger" icon="circle-alert">
            {saving.error}
          </Notice>
        )}
        <div className="flex items-center gap-3">
          <Button icon="save" onClick={() => void save()} disabled={saving === 'saving'}>
            {saving === 'saving' ? 'Guardando…' : 'Guardar preferencias'}
          </Button>
          {saving === 'saved' && (
            <span role="status" className="text-success inline-flex items-center gap-1 font-bold">
              <Icon name="circle-check" size={20} /> Guardado
            </span>
          )}
        </div>
      </Card>

      <section className="flex flex-col gap-3">
        <h2 className="text-xl font-bold">Tus planes guardados</h2>
        {plans.length === 0 ? (
          <EmptyState icon="calendar-days" title="Todavía no has guardado ningún plan">
            <a href="/planificar" className="text-primary font-bold underline">
              Crea tu primer plan
            </a>
          </EmptyState>
        ) : (
          <ul className="grid gap-3 sm:grid-cols-2">
            {plans.map((p) => (
              <li key={p.id}>
                <a
                  href={`/plan?id=${encodeURIComponent(p.id)}`}
                  className="rounded-card bg-surface shadow-card hover:ring-primary flex items-center justify-between gap-3 p-4 hover:ring-2"
                >
                  <span className="flex flex-col">
                    <span className="font-bold">{p.name}</span>
                    <span className="text-fg-muted text-sm">
                      {new Date(p.created_at).toLocaleDateString('es-ES', {
                        day: 'numeric',
                        month: 'long',
                      })}{' '}
                      · {p.plan.request.days} días · {p.plan.request.people} personas
                    </span>
                  </span>
                  <span className="font-extrabold tabular-nums">
                    {formatPrice(p.plan.total_cents)}
                  </span>
                </a>
              </li>
            ))}
          </ul>
        )}
      </section>
    </div>
  );
}

/** Spec usuarios/perfil-y-preferencias. Sin sesión, redirige a entrar. */
export default function ProfilePage() {
  const hasSession = typeof window !== 'undefined' && getSession() !== null;
  useEffect(() => {
    if (!getSession()) window.location.replace('/entrar?next=/perfil');
  }, []);
  if (!hasSession) return <SkeletonList count={1} />;
  return <ProfileContent />;
}
