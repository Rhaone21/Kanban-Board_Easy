import { writable, derived } from 'svelte/store';
import type { User } from './api';

const TOKEN_KEY = 'token';

function createAuthStore() {
  const token = writable<string | null>(
    typeof localStorage !== 'undefined' ? localStorage.getItem(TOKEN_KEY) : null
  );
  const user = writable<User | null>(null);

  token.subscribe((t) => {
    if (typeof localStorage !== 'undefined') {
      if (t) localStorage.setItem(TOKEN_KEY, t);
      else localStorage.removeItem(TOKEN_KEY);
    }
  });

  const isAuthenticated = derived(token, ($t) => !!$t);

  function setAuth(newToken: string, newUser: User) {
    token.set(newToken);
    user.set(newUser);
  }

  function logout() {
    token.set(null);
    user.set(null);
  }

  return { token, user, isAuthenticated, setAuth, logout };
}

export const auth = createAuthStore();
