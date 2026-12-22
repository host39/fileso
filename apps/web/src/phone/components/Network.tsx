import type { ConnectionDto, ShareDto } from "@fileso/contracts";
import { Icon } from "@web/components/Icon/Icon";
import { count } from "@web/files/format";
import { folderUrl } from "@web/files/place";
import { ConnectionSheet } from "@web/phone/components/ConnectionSheet";
import { Tile } from "@web/phone/components/Tile";
import {
  KIND_NAMES,
  ONLY_SHARE,
  useConnections,
  usePeers,
  useServerStates,
} from "@web/phone/connections";
import paths from "@web/phone/paths";
import { useSharing } from "@web/phone/sharing";
import { type FC, type ReactNode, useState } from "react";
import { Link } from "react-router-dom";

/** Everything outside this phone, for the start screen. */
export const Network: FC = () => {
  const { data: connections = [] } = useConnections();
  const { data: status } = useSharing();
  const peers = usePeers().filter(({ id }) => !status?.device || !id.endsWith(status.device));
  const servers = connections.filter(({ kind, locked }) => kind === "fileso" && !locked);
  const states = useServerStates(servers);
  const [open, setOpen] = useState<ConnectionDto | "new" | null>(null);
  const online = peers.filter((peer) => peer.online).length;
  const shared = status?.sharing.enabled ? status.sharing.folders.length : 0;

  return (
    <section aria-label="Network">
      <div className="flex items-center justify-between pt-1 pr-4">
        <h2 className="list-heading">Network</h2>
        <button
          type="button"
          className="flex h-10 items-center gap-1.5 font-medium text-accent-ink"
          onClick={() => setOpen("new")}
        >
          <Icon name="plus" size={15} />
          Add Connection
        </button>
      </div>
      <div className="border-t border-line">
        {connections.map((connection) => (
          <ConnectionRow
            key={connection.id}
            connection={connection}
            state={states[servers.indexOf(connection)]}
            onUnlock={() => setOpen(connection)}
          />
        ))}
        {peers.length > 0 && (
          <Link to={paths.devices}>
            <Row
              icon="device"
              color="text-ink-soft"
              title="My Devices"
              hint={peers.map(({ name }) => name).join(", ")}
            >
              {online > 0 && <Dot>{online} Online</Dot>}
            </Row>
          </Link>
        )}
        <Link to={paths.sharing}>
          <Row
            icon="share"
            color="text-accent"
            title="Share From This Phone"
            hint={
              shared > 0
                ? `${count(shared, "folder")} shared with your devices`
                : "Open folders of this phone on your other devices"
            }
          >
            {status?.sharing.enabled && (
              <span className="pill bg-accent-soft text-accent-ink">On</span>
            )}
          </Row>
        </Link>
      </div>
      {open && (
        <ConnectionSheet connection={open === "new" ? null : open} onClose={() => setOpen(null)} />
      )}
    </section>
  );
};

type ConnectionRowProps = {
  connection: ConnectionDto;
  /** Only of a Fileso server. */
  state?: { data?: readonly ShareDto[]; error: Error | null };
  onUnlock: () => void;
};

const ConnectionRow: FC<ConnectionRowProps> = ({ connection, state, onUnlock }) => {
  const { id, kind, name, address, locked } = connection;
  const isFileso = kind === "fileso";
  const shares = state?.data && ` · ${count(state.data.length, "share")}`;
  const row = {
    icon: kind === "smb" ? "folder" : "server",
    color: kind === "smb" ? "text-folder" : "text-accent",
    title: name,
    hint: isFileso ? `Fileso${shares ?? ""}` : `${KIND_NAMES[kind]} · ${address}`,
  } as const;
  if (locked) {
    return (
      <button type="button" className="block w-full text-left" onClick={onUnlock}>
        <Row {...row}>
          <span className="pill bg-warn-soft text-warn">
            {isFileso ? "Sign In" : "Needs Password"}
          </span>
        </Row>
      </button>
    );
  }
  const root = folderUrl({ device: id, share: ONLY_SHARE, path: "" });
  return (
    <Link to={isFileso ? paths.deviceOf(id) : root}>
      <Row {...row}>
        {state?.data && !state.error && <Dot>Online</Dot>}
        {state?.error && <span className="hint text-xs">Offline</span>}
      </Row>
    </Link>
  );
};

type RowProps = {
  icon: "device" | "folder" | "server" | "share";
  color: string;
  title: string;
  hint: string;
  children?: ReactNode;
};

const Row: FC<RowProps> = ({ icon, color, title, hint, children }) => (
  <span className="list-row gap-3 bg-panel px-4 py-1.5 active:bg-panel-hover">
    <Tile icon={icon} color={color} />
    <span className="min-w-0 flex-1">
      <span className="block truncate font-medium">{title}</span>
      <span className="hint block truncate text-xs">{hint}</span>
    </span>
    {children}
  </span>
);

const Dot: FC<{ children: ReactNode }> = ({ children }) => (
  <span className="flex flex-none items-center gap-1.5 text-xs text-accent-ink">
    <span className="size-2 rounded-full bg-accent" />
    {children}
  </span>
);
