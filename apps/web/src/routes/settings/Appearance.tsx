import { Line, Options } from "@web/routes/settings/fields";
import { ACCENTS, changeSettings, useSettings } from "@web/state/settings";
import type { FC } from "react";

export const AppearanceSettings: FC = () => {
  const { accent: chosen } = useSettings();
  return (
    <>
      <Line title="Theme">
        <Options name="theme" options={{ light: "Light", dark: "Dark", system: "Match System" }} />
      </Line>
      <Line title="Accent Color">
        <div className="flex items-center gap-2.5">
          {ACCENTS.map((accent) => {
            const name = accent.replace(/^./, (letter) => letter.toUpperCase());
            return (
              <button
                key={accent}
                type="button"
                data-accent={accent}
                aria-label={name}
                title={name}
                aria-pressed={chosen === accent}
                className="size-7 rounded-full bg-(--accent) ring-offset-2 ring-offset-panel outline-offset-4 aria-pressed:ring-2 aria-pressed:ring-(--accent)"
                onClick={() => changeSettings({ accent })}
              />
            );
          })}
        </div>
      </Line>
    </>
  );
};
