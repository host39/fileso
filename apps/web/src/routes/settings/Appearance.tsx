import { Line, Options } from "@web/routes/settings/fields";
import { ACCENTS, changeSettings, useSettings } from "@web/state/settings";
import type { FC } from "react";

export const AppearanceSettings: FC = () => {
  const settings = useSettings();
  return (
    <>
      <Line title="Theme">
        <Options name="theme" options={{ light: "Light", dark: "Dark", system: "Match System" }} />
      </Line>
      <Line title="Accent Color" hint="Used for buttons, selection and progress bars.">
        <div className="flex items-center gap-2.5">
          {ACCENTS.map(({ name, color }) => (
            <button
              key={color}
              type="button"
              aria-label={name}
              title={name}
              aria-pressed={settings.accent === color}
              className="size-[26px] rounded-full outline-offset-2 aria-pressed:outline-2 aria-pressed:outline-accent"
              style={{ backgroundColor: color }}
              onClick={() => changeSettings({ accent: color })}
            />
          ))}
          <input
            type="color"
            aria-label="Custom color"
            title="Custom color"
            className="h-8 w-12 rounded-md border border-line-strong bg-panel p-1"
            value={settings.accent}
            onChange={(event) => changeSettings({ accent: event.target.value })}
          />
        </div>
      </Line>
    </>
  );
};
