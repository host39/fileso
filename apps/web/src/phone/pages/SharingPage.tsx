import type { ShareAccess, SharedFolder, Sharing } from "@fileso/contracts";
import Button from "@web/components/Button/Button";
import { Icon } from "@web/components/Icon/Icon";
import { OnlinePill } from "@web/components/OnlinePill";
import { nameOf, type Place } from "@web/files/place";
import { attempt } from "@web/phone/attempt";
import { ConnectionSheet } from "@web/phone/components/ConnectionSheet";
import { FolderPicker } from "@web/phone/components/FolderPicker";
import { Tile } from "@web/phone/components/Tile";
import { TopBar } from "@web/phone/components/TopBar";
import { phoneModel, useConnections, useNames, usePeers } from "@web/phone/connections";
import { changeSharing, useSharing } from "@web/phone/sharing";
import { Toggle } from "@web/routes/settings/fields";
import { type FC, useState } from "react";

const placeOf = ({ share, path }: SharedFolder): Place => ({ device: null, share, path });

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
        <div className="mt-2 flex items-center justify-between gap-3 border-y border-line bg-panel px-4 py-4">
          <span>
            <b className="block text-[15px] font-semibold">Share With My Devices</b>
            <span className="hint text-xs">
              {server ? `Through ${server.name}` : "Needs a connection to a Fileso server"}
            </span>
          </span>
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
          <label className="flex items-center justify-between gap-3 border-b border-line bg-panel px-4 py-2.5">
            Server
            <select
              className="field h-10 w-auto"
              disabled={isBusy}
              value={server?.id}
              onChange={(event) => change({ connection: event.target.value })}
            >
              {servers.map(({ id, name }) => (
                <option key={id} value={id}>
                  {name}
                </option>
              ))}
            </select>
          </label>
        )}

        <div className="flex items-center justify-between pt-3 pr-4 pb-1.5">
          <h2 className="list-heading">Shared Folders</h2>
          <Button className="h-9" icon="plus" disabled={isBusy} onClick={() => setOpen("folder")}>
            Add Folder
          </Button>
        </div>
        <ul className="border-t border-line empty:hidden">
          {folders.map((folder, index) => {
            const place = placeOf(folder);
            const name = folder.path ? nameOf(place) : names.share(place);
            return (
              <li key={names.route(place)} className="list-row gap-3 bg-panel px-4 py-1.5">
                <Tile icon="folder" color="text-folder" />
                <span className="min-w-0 flex-1">
                  <span className="block truncate font-medium">{name}</span>
                  <span className="hint block truncate text-xs">{names.route(place)}</span>
                </span>
                <select
                  aria-label={`Access to ${name}`}
                  className="field h-9 w-auto"
                  disabled={isBusy}
                  value={folder.access}
                  onChange={(event) => changeFolder(index, event.target.value as ShareAccess)}
                >
                  <option value="read_only">Read Only</option>
                  <option value="read_write">Read Write</option>
                </select>
                <button
                  type="button"
                  aria-label={`Stop sharing ${name}`}
                  disabled={isBusy}
                  className="hint -mr-2 flex size-10 items-center justify-center"
                  onClick={() => changeFolder(index, null)}
                >
                  <Icon name="close" size={17} />
                </button>
              </li>
            );
          })}
        </ul>
        <p className="hint px-4 py-3">
          {folders.length === 0
            ? "No folder is shared. "
            : "Your other devices see only the folders in this list. "}
          Everything else on this phone stays private. While sharing is on, Fileso stays active in
          the background, which uses some battery.
        </p>

        {peers.length > 0 && (
          <>
            <h2 className="list-heading">Your Devices</h2>
            <ul className="border-t border-line">
              {peers.map(({ id, name, online }) => (
                <li key={id} className="list-row gap-3 bg-panel px-4">
                  <Tile
                    icon={status.device && id.endsWith(status.device) ? "phone" : "device"}
                    color="text-ink-soft"
                  />
                  <span className="min-w-0 flex-1 truncate">{name}</span>
                  <OnlinePill isOnline={online} />
                </li>
              ))}
            </ul>
          </>
        )}
      </main>
      {open === "connection" && <ConnectionSheet connection={null} onClose={() => setOpen(null)} />}
      {open === "folder" && (
        <FolderPicker
          title="Share a Folder"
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
