import type { ConnectionDto } from "@fileso/contracts";
import { useQueries, useQuery } from "@tanstack/react-query";
import { describe } from "@web/api/client";
import { sharesQuery } from "@web/api/queries";
import { IconButton } from "@web/components/Button/IconButton";
import { Icon } from "@web/components/Icon/Icon";
import { count } from "@web/files/format";
import { folderUrl, shareTitle } from "@web/files/place";
import { Banner, Card, CardRow, Online, Section } from "@web/phone/components/Card";
import { ConnectionMenu } from "@web/phone/components/ConnectionMenu";
import { ConnectionSheet } from "@web/phone/components/ConnectionSheet";
import { PasteBar } from "@web/phone/components/PasteBar";
import { Shares } from "@web/phone/components/Shares";
import { SearchBar } from "@web/phone/components/TopBar";
import { KIND_NAMES, ONLY_SHARE, useConnections, usePeers } from "@web/phone/connections";
import paths from "@web/phone/paths";
import { useSharing } from "@web/phone/sharing";
import { KIND_NAMES as DEVICE_NAMES } from "@web/routes/devices/kinds";
import { type FC, useState } from "react";

/** Everything outside this phone. */
export const NetworkPage: FC = () => {
  const { data: connections = [] } = useConnections();
  const { data: status } = useSharing();
  const [open, setOpen] = useState<ConnectionDto | "new" | null>(null);
  const isOpenServer = ({ kind, locked }: ConnectionDto) => kind === "fileso" && !locked;
  const others = connections.filter((connection) => !isOpenServer(connection));
  const shared = status?.sharing.enabled ? status.sharing.folders.length : 0;

  return (
    <div className="flex h-full flex-col">
      <SearchBar />
      <main className="min-h-0 flex-1 overflow-y-auto pb-5">
        {connections.filter(isOpenServer).map((server) => (
          <Server key={server.id} server={server} />
        ))}
        <Devices own={status?.device ?? null} />
        <Section
          title="Connections"
          end={
            <button
              type="button"
              className="flex h-11 items-center gap-1.5 font-medium text-accent-ink"
              onClick={() => setOpen("new")}
            >
              <Icon name="plus" size={16} />
              Add Connection
            </button>
          }
        >
          {others.length > 0 ? (
            <Card>
              {others.map((connection) => (
                <Connection
                  key={connection.id}
                  connection={connection}
                  onUnlock={() => setOpen(connection)}
                />
              ))}
            </Card>
          ) : (
            <p className="hint px-1">
              {connections.length > 0
                ? "No other servers yet."
                : "Connect a Fileso server, a network drive or a WebDAV server to see its files here."}
            </p>
          )}
        </Section>
        <Banner
          icon="share"
          title="Share From This Phone"
          hint={
            shared > 0
              ? `${count(shared, "folder")} shared with your devices`
              : "Open folders of this phone on your other devices"
          }
          to={paths.sharing}
          className="mt-4 bg-accent-soft text-accent-ink"
        />
      </main>
      <PasteBar folder={null} present={[]} />
      {open && (
        <ConnectionSheet connection={open === "new" ? null : open} onClose={() => setOpen(null)} />
      )}
    </div>
  );
};

const Server: FC<{ server: ConnectionDto }> = ({ server }) => {
  const { id, name } = server;
  const {
    data = [],
    error,
    isPending,
  } = useQuery({
    ...sharesQuery(id),
    refetchInterval: 30_000,
  });
  const [isOpen, setOpen] = useState(false);
  return (
    <Section
      title={name}
      end={
        <span className="-mr-2 flex items-center">
          {!isPending && <Online isOnline={!error} />}
          <IconButton
            icon="more"
            label={`More Options for ${name}`}
            className="size-11"
            onClick={() => setOpen(true)}
          />
        </span>
      }
    >
      {data.length > 0 && !error ? (
        <Card>
          <Shares device={id} shares={data} />
        </Card>
      ) : (
        <p className="hint px-1">
          {error ? describe(error) : isPending ? "Asking for the shares." : "Nothing is shared."}
        </p>
      )}
      {isOpen && <ConnectionMenu connection={server} onClose={() => setOpen(false)} />}
    </Section>
  );
};

/** The computers and phones of the owner, reached through a Fileso server. */
const Devices: FC<{ own: string | null }> = ({ own }) => {
  const peers = usePeers().filter(({ id }) => !own || !id.endsWith(own));
  const shares = useQueries({
    queries: peers.map(({ id, online }) => ({ ...sharesQuery(id), enabled: online })),
  });
  if (peers.length === 0) return null;
  return (
    <Section title="My Devices">
      <Card>
        {peers.map(({ id, name, kind, online }, index) => (
          <CardRow
            key={id}
            icon={kind}
            title={name}
            hint={
              shares[index]?.data?.map((share) => shareTitle(share.name)).join(", ") ||
              DEVICE_NAMES[kind]
            }
            to={online ? paths.deviceOf(id) : undefined}
          >
            <Online isOnline={online} />
          </CardRow>
        ))}
      </Card>
    </Section>
  );
};

type ConnectionProps = { connection: ConnectionDto; onUnlock: () => void };

const Connection: FC<ConnectionProps> = ({ connection, onUnlock }) => {
  const { id, kind, name, address, locked } = connection;
  const row = {
    icon: kind === "smb" ? "folder" : "server",
    title: name,
    hint: `${KIND_NAMES[kind]} · ${address}`,
  } as const;
  if (!locked) {
    return <CardRow {...row} to={folderUrl({ device: id, share: ONLY_SHARE, path: "" })} />;
  }
  return (
    <CardRow {...row} onClick={onUnlock}>
      <span className="pill pill-locked">{kind === "fileso" ? "Sign In" : "Needs Password"}</span>
    </CardRow>
  );
};
