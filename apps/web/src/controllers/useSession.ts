import { useEffect, useState } from 'react';
import type { UserView } from '../models/generated/UserView';
import { currentUser, onSessionChange } from '../models/session';

/** Usuario con sesión iniciada (o null). Se actualiza al entrar o salir en cualquier pestaña. */
export function useSession(): { user: UserView | null; ready: boolean } {
  const [state, setState] = useState<{ user: UserView | null; ready: boolean }>({
    user: null,
    ready: false,
  });
  useEffect(() => {
    const update = () => setState({ user: currentUser(), ready: true });
    update();
    return onSessionChange(update);
  }, []);
  return state;
}
