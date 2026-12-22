import { createStore, readItem, useStore, writeItem } from "@web/state/storage";
import { z } from "zod";

const KEY = "fileso.settings";

export const ACCENTS = [
  { name: "Teal", color: "#0e7c72" },
  { name: "Blue", color: "#2b5fb8" },
  { name: "Purple", color: "#7344b8" },
  { name: "Orange", color: "#a8540a" },
  { name: "Slate", color: "#38484f" },
] as const;

const settingsSchema = z.object({
  theme: z.enum(["light", "dark", "system"]).catch("system"),
  accent: z
    .string()
    .regex(/^#[0-9a-f]{6}$/i)
    .catch(ACCENTS[0].color),
  density: z.enum(["compact", "comfortable"]).catch("compact"),
  view: z.enum(["details", "icons"]).catch("details"),
  openOnStart: z.enum(["last", "first"]).catch("last"),
  lastFolder: z.string().startsWith("/").nullable().catch(null),
  autoResume: z.boolean().catch(true),
  uploadsAtOnce: z.number().int().min(1).max(4).catch(2),
  askBeforeReplacing: z.boolean().catch(true),
  showHidden: z.boolean().catch(false),
});

export type Settings = z.infer<typeof settingsSchema>;

function read(): Settings {
  try {
    return settingsSchema.parse(JSON.parse(readItem(KEY) ?? "{}"));
  } catch {
    return settingsSchema.parse({});
  }
}

const store = createStore(read());

export const getSettings = store.get;

export function useSettings(): Settings {
  return useStore(store);
}

export function changeSettings(change: Partial<Settings>): void {
  const settings = { ...store.get(), ...change };
  writeItem(KEY, JSON.stringify(settings));
  store.set(settings);
}

/** Keeps the page in the chosen colors, also when the system switches between light and dark. */
export function applyAppearance(): void {
  const dark = matchMedia("(prefers-color-scheme: dark)");
  const apply = () => {
    const { theme, accent, density } = store.get();
    const root = document.documentElement;
    root.dataset.theme = theme === "system" ? (dark.matches ? "dark" : "light") : theme;
    root.dataset.density = density;
    root.style.setProperty("--accent", accent);
  };
  dark.addEventListener("change", apply);
  store.subscribe(apply);
  apply();
}
