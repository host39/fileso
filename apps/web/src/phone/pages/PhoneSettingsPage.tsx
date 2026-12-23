import { TopBar } from "@web/phone/components/TopBar";
import { AppearanceSettings } from "@web/routes/settings/Appearance";
import { Group, Line, Switch } from "@web/routes/settings/fields";
import type { FC } from "react";

export const PhoneSettingsPage: FC = () => (
  <div className="flex h-full flex-col">
    <TopBar title="Settings" />
    <main className="min-h-0 flex-1 overflow-y-auto px-4 pt-2">
      <Group title="Appearance">
        <AppearanceSettings />
      </Group>
      <Group title="Files">
        <Line title="Show Hidden Files" info="Files whose names start with a dot.">
          <Switch name="showHidden" label="Show hidden files" />
        </Line>
      </Group>
    </main>
  </div>
);
