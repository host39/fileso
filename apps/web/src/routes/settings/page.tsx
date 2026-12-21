import { useQuery } from "@tanstack/react-query";
import { sharesQuery } from "@web/api/queries";
import { useSignOut } from "@web/auth/session";
import { AccessPill } from "@web/components/AccessPill";
import Button from "@web/components/Button/Button";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { useShell } from "@web/components/Shell/context";
import { AccessTokens } from "@web/routes/settings/AccessTokens";
import { ACCENTS, changeSettings, type Settings, useSettings } from "@web/state/settings";
import type { FC, ReactNode } from "react";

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
          <Line title="Theme">
            <Options
              name="theme"
              options={{ light: "Light", dark: "Dark", system: "Match System" }}
            />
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

const Group: FC<{ title: string; children: ReactNode }> = ({ title, children }) => (
  <section aria-label={title} className="card divide-y divide-line">
    <h2 className="px-4 py-2.5 text-[15px] font-semibold">{title}</h2>
    {children}
  </section>
);

type LineProps = { title: string; hint?: string; children: ReactNode };

const Line: FC<LineProps> = ({ title, hint, children }) => (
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

const Options: FC<OptionsProps> = ({ name, options }) => {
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

type SwitchProps = { name: "autoResume" | "askBeforeReplacing"; label: string };

const Switch: FC<SwitchProps> = ({ name, label }) => {
  const isOn = useSettings()[name];
  return (
    <button
      type="button"
      role="switch"
      aria-checked={isOn}
      aria-label={label}
      className={`flex h-[22px] w-[38px] items-center rounded-full p-0.5 transition ${isOn ? "justify-end bg-accent" : "bg-line-strong"}`}
      onClick={() => changeSettings({ [name]: !isOn })}
    >
      <span className="size-[18px] rounded-full bg-white" />
    </button>
  );
};

export default SettingsPage;
