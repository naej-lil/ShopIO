import { useAuthForm, type AuthMode } from '../../controllers/useAuthForm';
import { Button } from './ui/Button';
import { Card } from './ui/Card';
import { Notice } from './ui/Notice';
import { TextField } from './ui/TextField';

/** Spec usuarios/cuenta: entrar y crear cuenta. */
export default function AuthForm({ mode }: { mode: AuthMode }) {
  const goTo = () => {
    const next = new URLSearchParams(window.location.search).get('next');
    window.location.href = next?.startsWith('/') ? next : '/perfil';
  };
  const { values, set, error, sending, submit } = useAuthForm(mode, goTo);
  const isRegister = mode === 'register';

  return (
    <Card as="section" className="mx-auto flex w-full max-w-md flex-col gap-5">
      <form
        className="flex flex-col gap-4"
        onSubmit={(e) => {
          e.preventDefault();
          void submit();
        }}
      >
        {isRegister && (
          <TextField
            label="Tu nombre"
            autoComplete="given-name"
            required
            value={values.name}
            onChange={(e) => set('name')(e.target.value)}
          />
        )}
        <TextField
          label="Email"
          type="email"
          autoComplete="email"
          required
          value={values.email}
          onChange={(e) => set('email')(e.target.value)}
        />
        <TextField
          label="Contraseña"
          type="password"
          autoComplete={isRegister ? 'new-password' : 'current-password'}
          required
          hint={isRegister ? 'Al menos 8 caracteres' : undefined}
          value={values.password}
          onChange={(e) => set('password')(e.target.value)}
        />
        {error && (
          <Notice tone="danger" icon="circle-alert">
            {error}
          </Notice>
        )}
        <Button type="submit" full disabled={sending}>
          {sending ? 'Un momento…' : isRegister ? 'Crear mi cuenta' : 'Entrar'}
        </Button>
      </form>
      <p className="text-fg-muted text-center">
        {isRegister ? (
          <>
            ¿Ya tienes cuenta?{' '}
            <a href="/entrar" className="text-primary font-bold underline">
              Entra
            </a>
          </>
        ) : (
          <>
            ¿Es tu primera vez?{' '}
            <a href="/registro" className="text-primary font-bold underline">
              Crea tu cuenta gratis
            </a>
          </>
        )}
      </p>
    </Card>
  );
}
