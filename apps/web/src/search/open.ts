import { createStore, useStore } from "@web/state/storage";

const isShown = createStore(false);

export const showSearch = () => isShown.set(true);
export const hideSearch = () => isShown.set(false);

export function useSearchShown(): boolean {
  return useStore(isShown);
}
