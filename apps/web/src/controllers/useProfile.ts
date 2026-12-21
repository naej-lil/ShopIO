import { useEffect, useState } from 'react';
import { logout } from '../models/auth';
import {
  fetchMe,
  listPlans,
  updateProfile,
  type MeView,
  type ProfileView,
  type SavedPlanView,
} from '../models/profile';
import { errorMessage, type Resource } from './useResource';

/** Controlador de la página de perfil: datos, preferencias y planes guardados. */
export function useProfile() {
  const [me, setMe] = useState<Resource<MeView>>({ status: 'loading' });
  const [plans, setPlans] = useState<SavedPlanView[]>([]);
  const [draft, setDraft] = useState<ProfileView | null>(null);
  const [saving, setSaving] = useState<'idle' | 'saving' | 'saved' | { error: string }>('idle');

  useEffect(() => {
    fetchMe()
      .then((data) => {
        setMe({ status: 'ready', data });
        setDraft(data.profile);
      })
      .catch((e: unknown) => setMe({ status: 'error', message: errorMessage(e) }));
    listPlans()
      .then(setPlans)
      .catch(() => undefined);
  }, []);

  const update = (patch: Partial<ProfileView>) => {
    setDraft((d) => (d ? { ...d, ...patch } : d));
    setSaving('idle');
  };

  const save = async () => {
    if (!draft) return;
    setSaving('saving');
    try {
      setDraft(await updateProfile(draft));
      setSaving('saved');
    } catch (e) {
      setSaving({ error: errorMessage(e) });
    }
  };

  return { me, draft, update, save, saving, plans, logout };
}
