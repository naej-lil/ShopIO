import { useEffect, useState } from 'react';
import {
  createPlan,
  DEFAULT_PLAN_REQUEST,
  type PlanRequestView,
  type PlanView,
} from '../models/plans';
import { fetchMe, savePlan } from '../models/profile';
import { getSession } from '../models/session';
import { errorMessage } from './useResource';

export type PlannerState =
  | { status: 'editing' }
  | { status: 'calculating' }
  | { status: 'done'; plan: PlanView }
  | { status: 'error'; message: string };

export type SaveState =
  | { status: 'idle' }
  | { status: 'saving' }
  | { status: 'saved'; id: string }
  | { status: 'error'; message: string };

/** Controlador del asistente del planificador (spec planificador/plan-semanal CA12, perfil CA6). */
export function usePlanner() {
  const [request, setRequest] = useState<PlanRequestView>(DEFAULT_PLAN_REQUEST);
  const [state, setState] = useState<PlannerState>({ status: 'editing' });
  const [save, setSave] = useState<SaveState>({ status: 'idle' });

  // CA6: con sesión, el asistente sale relleno con el perfil.
  useEffect(() => {
    if (!getSession()) return;
    fetchMe()
      .then(({ profile }) =>
        setRequest((r) => ({
          ...r,
          people: profile.household_size,
          meals: profile.meals as PlanRequestView['meals'],
          diets: profile.diets as PlanRequestView['diets'],
          allergens: profile.allergens,
          excluded_products: profile.excluded_products,
          store_mode: profile.preferred_store ? 'single' : r.store_mode,
          store: profile.preferred_store || r.store,
        })),
      )
      .catch(() => undefined);
  }, []);

  const update = (patch: Partial<PlanRequestView>) => setRequest((r) => ({ ...r, ...patch }));

  const submit = async () => {
    setState({ status: 'calculating' });
    setSave({ status: 'idle' });
    try {
      setState({ status: 'done', plan: await createPlan(request) });
    } catch (error) {
      setState({ status: 'error', message: errorMessage(error) });
    }
  };

  const store = async (name: string) => {
    setSave({ status: 'saving' });
    try {
      const saved = await savePlan(name, request);
      setSave({ status: 'saved', id: saved.id });
    } catch (error) {
      setSave({ status: 'error', message: errorMessage(error) });
    }
  };

  const edit = () => setState({ status: 'editing' });

  return { request, update, state, submit, edit, save, store };
}
