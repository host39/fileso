// The session is a bearer credential: whoever holds it acts as the owner until it expires or is
// revoked. It stays in the browser across restarts. The server's content security policy lets no
// foreign script run that could read it.

import { createStore, readItem, useStore, writeItem } from "@web/state/storage";

const KEY = "fileso.token";

const store = createStore(readItem(KEY));

export const getToken = store.get;

export function useToken(): string | null {
  return useStore(store);
}

export function setToken(token: string | null): void {
  writeItem(KEY, token);
  store.set(token);
}

/** Signing in or out in one tab counts for all of them. */
export function followOtherTabs(): void {
  addEventListener("storage", (event) => {
    if (event.key === KEY || event.key === null) store.set(readItem(KEY));
  });
}
