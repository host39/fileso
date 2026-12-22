import { TopBar } from "@web/phone/components/TopBar";
import { AppearanceSettings } from "@web/routes/settings/Appearance";
import { Group, Line, Switch } from "@web/routes/settings/fields";
import type { FC } from "react";

export const PhoneSettingsPage: FC = () => (
  <div className="flex h-full flex-col">
    <TopBar title="Settings" />
    <main className="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto p-3">
      <Group title="Appearance">
        <AppearanceSettings />
      </Group>
      <Group title="Files">
        <Line title="Show Hidden Files" hint="Names that start with a dot.">
          <Switch name="showHidden" label="Show hidden files" />
        </Line>
      </Group>
    </main>
  </div>
);
