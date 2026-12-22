import { useQuery } from "@tanstack/react-query";
import { sharesQuery } from "@web/api/queries";
import { useSignOut } from "@web/auth/session";
import { AccessPill } from "@web/components/AccessPill";
import Button from "@web/components/Button/Button";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { useShell } from "@web/components/Shell/context";
import { AccessTokens } from "@web/routes/settings/AccessTokens";
import { AppearanceSettings } from "@web/routes/settings/Appearance";
import { Group, Line, Options, Switch } from "@web/routes/settings/fields";
import { changeSettings, useSettings } from "@web/state/settings";
import type { FC } from "react";

const SettingsPage: FC = () => {
  const { user } = useShell();
  const settings = useSettings();
  const signOut = useSignOut();
  const shares = useQuery(sharesQuery(null));

  return (
    <>
      <PageTitle page="Settings" />
      <header className="page-head">
        <div>
          <h1 className="page-title">Settings</h1>
          <p className="hint mt-1">For this browser and your account on this server.</p>
        </div>
      </header>
      <div className="flex w-full max-w-[860px] flex-col gap-4 p-4 sm:p-6">
        <Group title="Appearance">
          <AppearanceSettings />
          <Line title="Density">
            <Options name="density" options={{ compact: "Compact", comfortable: "Comfortable" }} />
          </Line>
          <Line title="Open on Start">
            <Options name="openOnStart" options={{ last: "Last Folder", first: "First Share" }} />
          </Line>
        </Group>

        <Group title="Transfers">
          <Line
            title="Resume Interrupted Transfers Automatically"
            hint="When the connection comes back, go on from where it stopped."
          >
            <Switch name="autoResume" label="Resume interrupted transfers automatically" />
          </Line>
          <Line title="Transfers at Once">
            <select
              aria-label="Transfers at once"
              className="field w-20"
              value={settings.uploadsAtOnce}
              onChange={(event) => changeSettings({ uploadsAtOnce: Number(event.target.value) })}
            >
              {[1, 2, 3, 4].map((number) => (
                <option key={number}>{number}</option>
              ))}
            </select>
          </Line>
          <Line
            title="Ask Before Replacing a File"
            hint="Otherwise a new file replaces one with the same name."
          >
            <Switch name="askBeforeReplacing" label="Ask before replacing a file" />
          </Line>
        </Group>

        {user && (
          <Group title="Account">
            <Line title="Signed In As" hint={`${user.displayName} (${user.username})`}>
              <Button icon="signOut" onClick={signOut}>
                Sign Out
              </Button>
            </Line>
          </Group>
        )}
        {user && (
          <Group title="Access Tokens">
            <AccessTokens />
          </Group>
        )}

        <Group title="Server Shares">
          {shares.data?.map(({ name, access }) => (
            <Line key={name} title={name}>
              <AccessPill access={access} />
            </Line>
          ))}
          <p className="hint px-4 py-3">
            Shares are listed in a file on the server. To add one or change its access, edit the
            file and restart the server.
          </p>
        </Group>
      </div>
    </>
  );
};

export default SettingsPage;
