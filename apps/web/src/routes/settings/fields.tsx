import { Icon } from "@web/components/Icon/Icon";
import { Info } from "@web/components/Popup/Info";
import { Menu } from "@web/components/Popup/Menu";
import { changeSettings, type Settings, useSettings } from "@web/state/settings";
import type { FC, ReactNode } from "react";

type GroupProps = {
  /** For links to it. */
  id?: string;
  title: string;
  /** Explains the group. */
  info?: string;
  children: ReactNode;
};

export const Group: FC<GroupProps> = ({ id, title, info, children }) => (
  <section id={id} aria-label={title} className="scroll-mt-4 pb-7">
    <h2 className="flex h-9 items-center gap-1 text-lg font-medium">
      {title}
      {info && <Info text={info} />}
    </h2>
    {children}
  </section>
);

type LineProps = {
  title: string;
  /** Explains the setting. */
  info?: string;
  /** What is set, below the title. */
  detail?: string;
  children: ReactNode;
};

export const Line: FC<LineProps> = ({ title, info, detail, children }) => (
  <div className="flex min-h-16 flex-wrap items-center justify-between gap-3 border-b border-line py-3">
    <div className="min-w-0 flex-[1_1_100px]">
      <p className="flex items-center gap-1 font-medium wrap-anywhere">
        {title}
        {info && <Info text={info} />}
      </p>
      {detail && <p className="hint mt-0.5 wrap-anywhere">{detail}</p>}
    </div>
    {children}
  </div>
);

type OptionsProps = {
  name: "theme" | "density";
  options: Record<string, string>;
};

export const Options: FC<OptionsProps> = ({ name, options }) => {
  const chosen = useSettings()[name];
  return (
    <div className="segments">
      {Object.entries(options).map(([value, label]) => (
        <button
          key={value}
          type="button"
          aria-pressed={chosen === value}
          onClick={() => changeSettings({ [name]: value } as Partial<Settings>)}
        >
          {label}
        </button>
      ))}
    </div>
  );
};

type ChoiceProps<T> = {
  label: string;
  value: T;
  options: readonly (readonly [T, string])[];
  onChange: (value: T) => void;
};

/** One of several, behind a menu. */
export function Choice<T>({ label, value, options, onChange }: ChoiceProps<T>): ReactNode {
  const chosen = options.find(([option]) => option === value)?.[1];
  return (
    <Menu
      label={`${label}: ${chosen}`}
      className="flex h-9 w-37.5 items-center justify-between rounded-lg border border-line bg-panel px-4 font-medium hover:bg-quiet"
      items={options.map(([option, name]) => ({
        label: name,
        isChosen: option === value,
        run: () => onChange(option),
      }))}
    >
      {chosen}
      <Icon name="down" size={14} />
    </Menu>
  );
}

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
    className={`flex h-6 w-11 flex-none items-center rounded-full p-0.5 transition disabled:opacity-50 ${isOn ? "justify-end bg-accent" : "bg-line-strong"}`}
    onClick={() => onChange(!isOn)}
  >
    <span className={`size-5 rounded-full ${isOn ? "bg-accent-label" : "bg-white"}`} />
  </button>
);
