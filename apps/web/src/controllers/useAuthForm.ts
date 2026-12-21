import { useState } from 'react';
import { login, register } from '../models/auth';
import { errorMessage } from './useResource';

export type AuthMode = 'login' | 'register';

/** Controlador de los formularios de entrar y crear cuenta. */
export function useAuthForm(mode: AuthMode, onSuccess: () => void) {
  const [values, setValues] = useState({ name: '', email: '', password: '' });
  const [error, setError] = useState<string | null>(null);
  const [sending, setSending] = useState(false);

  const set = (field: keyof typeof values) => (value: string) =>
    setValues((v) => ({ ...v, [field]: value }));

  const submit = async () => {
    setError(null);
    if (mode === 'register' && values.password.length < 8) {
      setError('La contraseña debe tener al menos 8 caracteres');
      return;
    }
    setSending(true);
    try {
      if (mode === 'register') await register(values);
      else await login({ email: values.email, password: values.password });
      onSuccess();
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setSending(false);
    }
  };

  return { values, set, error, sending, submit };
}
