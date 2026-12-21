import { useSession } from '../../controllers/useSession';
import { buttonClasses } from './ui/Button';
import { Icon } from './ui/Icon';

export default function UserMenu() {
  const { user, ready } = useSession();
  if (!ready) return <span className="h-11 w-24" aria-hidden />;
  if (!user) {
    return (
      <a href="/entrar" className={buttonClasses('secondary')}>
        Entrar
      </a>
    );
  }
  return (
    <a
      href="/perfil"
      className="hover:bg-surface-muted inline-flex min-h-11 items-center gap-2 rounded-2xl px-3 font-bold"
    >
      <span className="bg-primary text-on-primary inline-flex size-9 items-center justify-center rounded-full">
        {user.name.charAt(0).toUpperCase()}
      </span>
      <span className="hidden sm:inline">{user.name}</span>
      <Icon name="user" size={18} className="sm:hidden" label="Mi perfil" />
    </a>
  );
}
