import { useQuery } from "@tanstack/react-query";
import { serverQuery, sharesQuery } from "@web/api/queries";
import { useSignOut } from "@web/auth/session";
import { AccessPill } from "@web/components/AccessPill";
import Button from "@web/components/Button/Button";
import { Icon } from "@web/components/Icon/Icon";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { useShell } from "@web/components/Shell/context";
import { count } from "@web/files/format";
import { shareTitle } from "@web/files/place";
import { AccessTokens } from "@web/routes/settings/AccessTokens";
import { AppearanceSettings } from "@web/routes/settings/Appearance";
import { Choice, Group, Line, Options, Switch } from "@web/routes/settings/fields";
import { changeSettings, useSettings } from "@web/state/settings";
import type { FC } from "react";
import { useLocation } from "react-router-dom";

const STARTS = [
  ["last", "Last Folder"],
  ["first", "First Share"],
] as const;

const AT_ONCE = [1, 2, 3, 4].map((number) => [number, String(number)] as const);

const SettingsPage: FC = () => {
  const { user } = useShell();
  const settings = useSettings();
  const signOut = useSignOut();
  const server = useQuery(serverQuery);
  const shares = useQuery(sharesQuery(null));
  const setups = new Map(server.data?.shares.map((share) => [share.name, share]));
  const open = server.data?.shares.filter(({ networks }) => networks.length > 0) ?? [];
  const current = useLocation().hash.slice(1) || "appearance";
  const groups = [
    ["appearance", "Appearance"],
    ["transfers", "Transfers"],
    ...(user ? [["account", "Account And Access"]] : []),
    ["shares", "Server Shares"],
  ];

  return (
    <div className="min-h-0 flex-1 overflow-y-auto px-6 pb-28">
      <PageTitle page="Settings" />
      <h1 className="page-title py-4.5">Settings</h1>
      <div className="flex gap-8">
        <nav
          aria-label="Settings"
          className="sticky top-4 hidden w-52 flex-none flex-col gap-0.5 self-start lg:flex"
        >
          {groups.map(([id, title]) => (
            <a
              key={id}
              href={`#${id}`}
              aria-current={id === current ? "page" : undefined}
              className="nav-link"
            >
              {title}
            </a>
          ))}
        </nav>
        <div className="min-w-0 max-w-[780px] flex-1">
          <Group id="appearance" title="Appearance">
            <AppearanceSettings />
            <Line title="Density">
              <Options
                name="density"
                options={{ compact: "Compact", comfortable: "Comfortable" }}
              />
            </Line>
            <Line title="Open On Start">
              <Choice
                label="Open On Start"
                value={settings.openOnStart}
                options={STARTS}
                onChange={(openOnStart) => changeSettings({ openOnStart })}
              />
            </Line>
          </Group>

          <Group id="transfers" title="Transfers">
            <Line
              title="Resume Interrupted Transfers Automatically"
              info="When the connection comes back, transfers go on from where they stopped."
            >
              <Switch name="autoResume" label="Resume interrupted transfers automatically" />
            </Line>
            {server.data && (
              <Line
                title="Keep Partly Uploaded Files For"
                info="The server deletes the parts of an unfinished upload after this time. The time is fixed."
              >
                <Fixed text={count(server.data.uploadsKeptDays, "Day")} />
              </Line>
            )}
            <Line title="Uploads At Once">
              <Choice
                label="Uploads At Once"
                value={settings.uploadsAtOnce}
                options={AT_ONCE}
                onChange={(uploadsAtOnce) => changeSettings({ uploadsAtOnce })}
              />
            </Line>
            <Line
              title="Ask Before Replacing A File"
              info="When this is off, a new file replaces one with the same name."
            >
              <Switch name="askBeforeReplacing" label="Ask before replacing a file" />
            </Line>
          </Group>

          {user && (
            <Group id="account" title="Account And Access">
              <Line title={`Signed In As ${user.displayName}`}>
                <Button icon="signOut" onClick={signOut}>
                  Sign Out
                </Button>
              </Line>
              <Line
                title="Sign-In On Your Home Network"
                info={
                  open.length > 0
                    ? `The server's config opens these shares to nearby devices without an account: ${open.map(({ name, networks }) => `${shareTitle(name)} (${networks.join(", ")})`).join("; ")}.`
                    : "The server's config can open a share to the networks it lists."
                }
              >
                <Fixed text={open.length > 0 ? "Not Required" : "Required"} />
              </Line>
              <Line
                title="Sign-In From Outside"
                info="Everyone who is not on a listed network needs an account."
              >
                <Fixed text="Always Required" />
              </Line>
              <AccessTokens />
            </Group>
          )}

          <Group
            id="shares"
            title="Server Shares"
            info="Shares are listed in a file on the server. To add one or change its access, edit the file and restart the server."
          >
            <ul>
              {shares.data?.map(({ name, access }) => (
                <li
                  key={name}
                  className="flex min-h-13 flex-wrap items-center gap-x-3.5 border-b border-line py-2"
                >
                  <Icon name="folder" className="text-ink-soft" />
                  <span className="w-28 truncate font-medium">{shareTitle(name)}</span>
                  <span className="measure min-w-0 flex-1 wrap-anywhere">
                    {setups.get(name)?.folder}
                  </span>
                  <AccessPill access={access} />
                </li>
              ))}
            </ul>
          </Group>
        </div>
      </div>
    </div>
  );
};

/** What only the server's config changes, or nothing. */
const Fixed: FC<{ text: string }> = ({ text }) => (
  <span className="pill">
    <Icon name="lock" size={12} />
    {text}
  </span>
);

export default SettingsPage;
