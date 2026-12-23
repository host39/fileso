import type { ShareAccess, SharedFolder, Sharing } from "@fileso/contracts";
import Button from "@web/components/Button/Button";
import { Icon } from "@web/components/Icon/Icon";
import { Info } from "@web/components/Popup/Info";
import { Menu } from "@web/components/Popup/Menu";
import { nameOf, type Place } from "@web/files/place";
import { attempt } from "@web/phone/attempt";
import { Card, CardRow, Online, Section } from "@web/phone/components/Card";
import { ConnectionSheet } from "@web/phone/components/ConnectionSheet";
import { FolderPicker } from "@web/phone/components/FolderPicker";
import { TopBar } from "@web/phone/components/TopBar";
import { phoneModel, useConnections, useNames, usePeers } from "@web/phone/connections";
import { changeSharing, useSharing } from "@web/phone/sharing";
import { Choice, Toggle } from "@web/routes/settings/fields";
import { type FC, useState } from "react";

const placeOf = ({ share, path }: SharedFolder): Place => ({ device: null, share, path });

const ACCESS = [
  ["read_only", "Read Only"],
  ["read_write", "Read Write"],
] as const;

/** Chooses which folders of this phone the owner's other devices can open. */
export const SharingPage: FC = () => {
  const { data: status } = useSharing();
  const { data: connections = [] } = useConnections();
  const peers = usePeers();
  const names = useNames();
  const [open, setOpen] = useState<"folder" | "connection" | null>(null);
  const [isBusy, setBusy] = useState(false);
  if (!status) return <TopBar title="Share From This Phone" />;

  const servers = connections.filter(({ kind, locked }) => kind === "fileso" && !locked);
  const { sharing } = status;
  const { enabled, folders } = sharing;
  const server = servers.find(({ id }) => id === sharing.connection) ?? servers[0];

  const change = async (next: Partial<Sharing>) => {
    setBusy(true);
    const fixed = { connection: server?.id ?? null, name: sharing.name || phoneModel() };
    await attempt(changeSharing({ ...sharing, ...fixed, ...next }).then(() => {}));
    setBusy(false);
  };
  const changeFolder = (index: number, access: ShareAccess | null) =>
    change({
      folders: folders.flatMap((folder, at) =>
        at === index ? (access ? [{ ...folder, access }] : []) : [folder]
      ),
    });

  return (
    <div className="flex h-full flex-col">
      <TopBar title="Share From This Phone" />
      <main className="min-h-0 flex-1 overflow-y-auto pb-6">
        <div className="mx-3 mt-1 flex items-center justify-between gap-3 rounded-2xl bg-panel px-4 py-4">
          <div className="min-w-0">
            <p className="flex items-center gap-1 text-[15px] font-medium">
              Share With My Devices
              <Info text="Your other devices see only the folders in the list below. Everything else on this phone stays private. While sharing is on, Fileso stays active in the background, which uses some battery." />
            </p>
            <p className="hint text-[13px]">
              {server ? `Through ${server.name}` : "Needs a connection to a Fileso server"}
            </p>
          </div>
          {server ? (
            <Toggle
              label="Share With My Devices"
              isOn={enabled}
              isDisabled={isBusy}
              onChange={(isOn) => change({ enabled: isOn })}
            />
          ) : (
            <Button className="h-10" icon="plus" onClick={() => setOpen("connection")}>
              Add Connection
            </Button>
          )}
        </div>
        {servers.length > 1 && (
          <div className="mx-3 mt-2.5 flex items-center justify-between gap-3 rounded-2xl bg-panel px-4 py-3 text-[15px] font-medium">
            Server
            <Choice
              label="Server"
              value={server?.id}
              options={servers.map(({ id, name }) => [id, name] as const)}
              onChange={(connection) => connection && void change({ connection })}
            />
          </div>
        )}

        <Section
          title="Shared Folders"
          end={
            <Button
              className="h-10"
              icon="plus"
              disabled={isBusy}
              onClick={() => setOpen("folder")}
            >
              Add Folder
            </Button>
          }
        >
          {folders.length > 0 ? (
            <Card>
              {folders.map((folder, index) => {
                const place = placeOf(folder);
                const name = folder.path ? nameOf(place) : names.share(place);
                return (
                  <CardRow
                    key={names.route(place)}
                    icon="folder"
                    title={name}
                    hint={names.route(place)}
                  >
                    <Menu
                      label={`Access to ${name}`}
                      disabled={isBusy}
                      className="btn px-3.5"
                      items={[
                        ...ACCESS.map(([access, label]) => ({
                          label,
                          isChosen: access === folder.access,
                          run: () => void changeFolder(index, access),
                        })),
                        {
                          label: "Stop Sharing",
                          isDanger: true,
                          run: () => void changeFolder(index, null),
                        },
                      ]}
                    >
                      {ACCESS.find(([access]) => access === folder.access)?.[1]}
                      <Icon name="down" size={14} />
                    </Menu>
                  </CardRow>
                );
              })}
            </Card>
          ) : (
            <p className="hint px-1">No folder is shared.</p>
          )}
        </Section>

        {peers.length > 0 && (
          <Section title="Your Devices">
            <Card>
              {peers.map(({ id, name, kind, online }) => (
                <CardRow key={id} icon={kind} title={name}>
                  <Online isOnline={online} />
                </CardRow>
              ))}
            </Card>
          </Section>
        )}
      </main>
      {open === "connection" && <ConnectionSheet connection={null} onClose={() => setOpen(null)} />}
      {open === "folder" && (
        <FolderPicker
          title="Share A Folder"
          onClose={() => setOpen(null)}
          onPick={({ share, path }) => {
            setOpen(null);
            const isKnown = folders.some((one) => one.share === share && one.path === path);
            const added: SharedFolder = { share, path, access: "read_only" };
            if (!isKnown) void change({ folders: [...folders, added] });
          }}
        />
      )}
    </div>
  );
};
