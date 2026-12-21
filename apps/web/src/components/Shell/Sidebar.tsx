import type { DeviceDto, ShareDto, UserResponse } from "@fileso/contracts";
import { useQuery } from "@tanstack/react-query";
import { sharesQuery, useDevices } from "@web/api/queries";
import { useSignOut } from "@web/auth/session";
import { Icon, type IconName } from "@web/components/Icon/Icon";
import { Logo } from "@web/components/Icon/Logo";
import { showShortcuts } from "@web/components/Shell/Shortcuts";
import { folderUrl } from "@web/files/place";
import path from "@web/routes/path";
import { needsAttention, useTransfers } from "@web/transfers/queue";
import type { FC, ReactNode } from "react";
import { Link, NavLink, useLocation, useMatch } from "react-router-dom";

type SidebarProps = {
  user: UserResponse | null;
  onNavigate: () => void;
};

export const Sidebar: FC<SidebarProps> = ({ user, onNavigate }) => {
  const shares = useQuery(sharesQuery(null));
  const devices = useDevices(user !== null);
  const waiting = useTransfers().filter((transfer) => transfer.state !== "finished");
  const isStuck = waiting.some(needsAttention);

  return (
    <nav
      aria-label="Places"
      className="flex w-[228px] flex-col gap-px overflow-y-auto bg-side p-2.5 pt-3.5"
    >
      <Link to={path.home} className="hidden items-center gap-2 px-2 pb-3 md:flex">
        <Logo />
        <span className="text-lg font-bold text-white">Fileso</span>
      </Link>

      <h2 className="side-heading">Shares on This Server</h2>
      {shares.data?.map((share) => (
        <ShareLink key={share.name} share={share} onNavigate={onNavigate} />
      ))}
      {shares.data?.length === 0 && (
        <p className="px-2.5 text-[#a3afb6]">
          None yet. Folders are shared in the server's configuration.
        </p>
      )}

      {user && devices.data && devices.data.length > 0 && (
        <>
          <h2 className="side-heading">My Devices</h2>
          {devices.data.map((device) => (
            <DeviceLink key={device.id} device={device} onNavigate={onNavigate} />
          ))}
        </>
      )}

      <div className="h-2.5" />
      <PageLink to={path.transfers} icon="transfers" onNavigate={onNavigate}>
        Transfers
        {waiting.length > 0 && (
          <span
            className={`ml-auto rounded-full px-1.5 font-mono text-[11px] text-side ${isStuck ? "bg-[#e6b866]" : "bg-[#7fd6c6]"}`}
          >
            {waiting.length}
          </span>
        )}
      </PageLink>
      {user && (
        <PageLink to={path.devices} icon="server" onNavigate={onNavigate}>
          Devices
        </PageLink>
      )}
      <PageLink to={path.settings} icon="settings" onNavigate={onNavigate}>
        Settings
      </PageLink>
      <button type="button" className="side-link" onClick={showShortcuts}>
        <Icon name="help" />
        Keyboard Shortcuts
      </button>
      <Account user={user} onNavigate={onNavigate} />
    </nav>
  );
};

type PageLinkProps = {
  to: string;
  icon: IconName;
  children: ReactNode;
  onNavigate: () => void;
};

const PageLink: FC<PageLinkProps> = ({ to, icon, children, onNavigate }) => (
  <NavLink to={to} end className="side-link" onClick={onNavigate}>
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
      className="side-link"
      onClick={onNavigate}
    >
      <Icon name="folder" />
      <span className="truncate">{share.name}</span>
      {share.access === "read_only" && (
        <span
          role="img"
          aria-label="Read only"
          title="Read only"
          className="ml-auto text-[#e6b866]"
        >
          <Icon name="lock" size={13} />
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
      className={`side-link ${device.online ? "" : "opacity-70"}`}
      onClick={onNavigate}
    >
      <Icon name="device" />
      <span className="truncate">{device.name}</span>
      <span
        role="img"
        aria-label={state}
        title={state}
        className={`ml-auto size-[7px] shrink-0 rounded-full ${device.online ? "bg-[#3fbf9f]" : "bg-[#7d8a92]"}`}
      />
    </Link>
  );
};

const Account: FC<SidebarProps> = ({ user, onNavigate }) => {
  const signOut = useSignOut();
  return (
    <div className="mt-auto border-t border-side-on pt-2.5">
      {user ? (
        <div className="flex items-center gap-2 pl-2">
          <span className="flex size-7 shrink-0 items-center justify-center rounded-full bg-accent text-[11px] font-semibold text-white uppercase">
            {user.displayName.slice(0, 2)}
          </span>
          <span className="min-w-0 flex-1 truncate font-medium text-white">{user.displayName}</span>
          <button
            type="button"
            aria-label="Sign Out"
            title="Sign Out"
            className="flex size-8 items-center justify-center rounded-md text-[#dbe2e6] hover:bg-side-hover"
            onClick={signOut}
          >
            <Icon name="signOut" />
          </button>
        </div>
      ) : (
        <Link to={path.signIn} className="side-link" onClick={onNavigate}>
          <Icon name="signOut" />
          Sign In for Everything
        </Link>
      )}
    </div>
  );
};
