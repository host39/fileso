import type { DeviceDto, ShareDto, UserResponse } from "@fileso/contracts";
import { useQuery } from "@tanstack/react-query";
import { disksQuery, serverQuery, sharesQuery, useDevices } from "@web/api/queries";
import { Icon, type IconName } from "@web/components/Icon/Icon";
import { Menu, type MenuItem } from "@web/components/Popup/Menu";
import { useFolderCommands } from "@web/components/Shell/commands";
import { count, formatSize } from "@web/files/format";
import { folderUrl, shareTitle } from "@web/files/place";
import path from "@web/routes/path";
import { useClipboard } from "@web/transfers/clipboard";
import { needsAttention, useTransfers } from "@web/transfers/queue";
import type { FC, ReactNode } from "react";
import { Link, NavLink, useLocation, useMatch } from "react-router-dom";

type SidebarProps = {
  user: UserResponse | null;
  onNavigate: () => void;
};

export const Sidebar: FC<SidebarProps> = ({ user, onNavigate }) => {
  const server = useQuery(serverQuery);
  const shares = useQuery(sharesQuery(null));
  const devices = useDevices(user !== null);
  const waiting = useTransfers().filter((transfer) => transfer.state !== "finished");
  const isStuck = waiting.some(needsAttention);

  return (
    <div className="flex w-64 flex-none flex-col overflow-y-auto bg-page p-3 pt-1">
      <NewButton />
      <nav aria-label="Places" className="-mx-1 flex flex-col gap-0.5">
        <h2 className="nav-heading pt-7">Shares on {server.data?.name ?? "This Server"}</h2>
        {shares.data?.map((share) => (
          <ShareLink key={share.name} share={share} onNavigate={onNavigate} />
        ))}
        {shares.data?.length === 0 && (
          <p className="hint px-4">Nothing is shared in the server's config yet.</p>
        )}

        {user && devices.data && devices.data.length > 0 && (
          <>
            <h2 className="nav-heading">My Devices</h2>
            {devices.data.map((device) => (
              <DeviceLink key={device.id} device={device} onNavigate={onNavigate} />
            ))}
          </>
        )}

        <div className="h-2.5 flex-none" />
        <PageLink to={path.transfers} icon="transfers" onNavigate={onNavigate}>
          Transfers
          {waiting.length > 0 && (
            <span
              className={`pill ml-auto min-w-[22px] justify-center ${isStuck ? "bg-problem-soft text-problem-ink" : "pill-on"}`}
            >
              {waiting.length}
            </span>
          )}
        </PageLink>
        {user && (
          <PageLink to={path.devices} icon="server" onNavigate={onNavigate}>
            Manage Devices
          </PageLink>
        )}
      </nav>
      <StorageBar name={server.data?.name ?? "the server"} />
    </div>
  );
};

const NewButton: FC = () => {
  const commands = useFolderCommands();
  const copied = useClipboard().length;
  const items: MenuItem[] = commands
    ? [
        {
          label: "New Folder",
          icon: "newFolder",
          keys: ["Alt", "N"],
          run: commands.newFolder,
        },
        { label: "Upload Files", icon: "upload", keys: ["Ctrl", "U"], run: commands.upload },
        ...(copied > 0
          ? [
              {
                label: `Paste ${count(copied, "Item")}`,
                icon: "paste" as const,
                keys: ["Ctrl", "V"],
                run: commands.paste,
              },
            ]
          : []),
      ]
    : [];
  return (
    <Menu
      label="New"
      items={items}
      disabled={!commands}
      className="flex h-14 w-full flex-none items-center justify-center gap-2.5 rounded-[18px] bg-panel text-base font-medium shadow-[0_1px_3px_rgb(0_0_0/0.22)] hover:bg-quiet disabled:text-ink-soft disabled:shadow-none disabled:ring disabled:ring-line"
    >
      <Icon name="plus" />
      New
    </Menu>
  );
};

type PageLinkProps = {
  to: string;
  icon: IconName;
  children: ReactNode;
  onNavigate: () => void;
};

const PageLink: FC<PageLinkProps> = ({ to, icon, children, onNavigate }) => (
  <NavLink to={to} end className="nav-link" onClick={onNavigate}>
    <Icon name={icon} />
    {children}
  </NavLink>
);

const ShareLink: FC<{ share: ShareDto; onNavigate: () => void }> = ({ share, onNavigate }) => {
  const url = folderUrl({ device: null, share: share.name, path: "" });
  const isCurrent = useMatch(`${url}/*`) !== null;
  return (
    <Link
      to={url}
      aria-current={isCurrent ? "page" : undefined}
      className="nav-link"
      onClick={onNavigate}
    >
      <Icon name="folder" />
      <span className="truncate">{shareTitle(share.name)}</span>
      {share.access === "read_only" && (
        <span role="img" aria-label="Read only" title="Read Only" className="ml-auto">
          <Icon name="lock" size={14} />
        </span>
      )}
    </Link>
  );
};

const DeviceLink: FC<{ device: DeviceDto; onNavigate: () => void }> = ({ device, onNavigate }) => {
  const { pathname } = useLocation();
  const state = device.online ? "Online" : "Offline";
  return (
    <Link
      to={path.device(device.id)}
      aria-current={pathname.startsWith(path.device(device.id)) ? "page" : undefined}
      className={`nav-link ${device.online ? "" : "text-ink-soft"}`}
      onClick={onNavigate}
    >
      <Icon name={device.kind} />
      <span className="truncate">{device.name}</span>
      <span
        role="img"
        aria-label={state}
        title={state}
        className={`ml-auto size-2 flex-none rounded-full ${device.online ? "bg-online" : "bg-line"}`}
      />
    </Link>
  );
};

/** How full the disk of the open share is, or else the first one. */
const StorageBar: FC<{ name: string }> = ({ name }) => {
  const { data: disks = [] } = useQuery(disksQuery(null));
  const share = useMatch(path.files)?.params.share ?? "";
  const disk = disks.find(({ shares }) => shares.includes(share)) ?? disks[0];
  if (!disk) return null;
  const used = disk.size - disk.free;
  const where = disks.length > 1 ? disk.shares.map(shareTitle).join(", ") : name;
  return (
    <div className="px-3 pt-6 pb-3">
      <meter
        aria-label={`Storage used on ${where}`}
        min={0}
        max={disk.size}
        value={used}
        className="sr-only"
      />
      <div className="h-1 overflow-hidden rounded-full bg-quiet-strong">
        <div
          className={`h-full rounded-full ${disk.free < disk.size / 20 ? "bg-problem" : "bg-accent"}`}
          style={{ width: `${(100 * used) / disk.size}%` }}
        />
      </div>
      <p className="hint mt-2 text-[13px] leading-snug">
        {formatSize(used)} of {formatSize(disk.size)} used on {where}
      </p>
    </div>
  );
};
