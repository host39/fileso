import { changeSettings, type Settings, useSettings } from "@web/state/settings";
import type { FC, ReactNode } from "react";

export const Group: FC<{ title: string; children: ReactNode }> = ({ title, children }) => (
  <section aria-label={title} className="card divide-y divide-line">
    <h2 className="px-4 py-2.5 text-[15px] font-semibold">{title}</h2>
    {children}
  </section>
);

type LineProps = { title: string; hint?: string; children: ReactNode };

export const Line: FC<LineProps> = ({ title, hint, children }) => (
  <div className="flex flex-wrap items-center justify-between gap-3 px-4 py-3">
    <div>
      <p className="font-medium">{title}</p>
      {hint && <p className="hint mt-0.5">{hint}</p>}
    </div>
    {children}
  </div>
);

type OptionsProps = {
  name: "theme" | "density" | "openOnStart";
  options: Record<string, string>;
};

export const Options: FC<OptionsProps> = ({ name, options }) => {
  const chosen = useSettings()[name];
  return (
    <div className="inline-flex divide-x divide-line-strong overflow-hidden rounded-md border border-line-strong">
      {Object.entries(options).map(([value, label]) => (
        <button
          key={value}
          type="button"
          aria-pressed={chosen === value}
          className="h-[30px] bg-panel px-3 font-medium hover:bg-panel-hover aria-pressed:bg-accent-soft aria-pressed:text-accent-ink"
          onClick={() => changeSettings({ [name]: value } as Partial<Settings>)}
        >
          {label}
        </button>
      ))}
    </div>
  );
};

type SwitchProps = { name: "autoResume" | "askBeforeReplacing" | "showHidden"; label: string };

export const Switch: FC<SwitchProps> = ({ name, label }) => (
  <Toggle
    isOn={useSettings()[name]}
    label={label}
    onChange={(isOn) => changeSettings({ [name]: isOn })}
  />
);

type ToggleProps = {
  isOn: boolean;
  label: string;
  onChange: (isOn: boolean) => void;
  isDisabled?: boolean;
};

export const Toggle: FC<ToggleProps> = ({ isOn, label, onChange, isDisabled }) => (
  <button
    type="button"
    role="switch"
    aria-checked={isOn}
    aria-label={label}
    disabled={isDisabled}
    className={`flex h-[22px] w-[38px] flex-none items-center rounded-full p-0.5 transition disabled:opacity-50 ${isOn ? "justify-end bg-accent" : "bg-line-strong"}`}
    onClick={() => onChange(!isOn)}
  >
    <span className="size-[18px] rounded-full bg-white" />
  </button>
);
