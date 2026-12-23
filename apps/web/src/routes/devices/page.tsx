import type { DeviceDto, ShareDto } from "@fileso/contracts";
import { useQuery } from "@tanstack/react-query";
import { describe } from "@web/api/client";
import { queryClient, serverQuery, sharesQuery, useDevices } from "@web/api/queries";
import { removeDevice } from "@web/api/routes/devices";
import Button from "@web/components/Button/Button";
import { ConfirmDialog } from "@web/components/Dialog/ConfirmDialog";
import { Icon, type IconName } from "@web/components/Icon/Icon";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { OnlinePill } from "@web/components/OnlinePill";
import { Info } from "@web/components/Popup/Info";
import { Menu } from "@web/components/Popup/Menu";
import { useShell } from "@web/components/Shell/context";
import { formatMoment } from "@web/files/format";
import { folderUrl, shareTitle } from "@web/files/place";
import { AddDeviceDialog } from "@web/routes/devices/AddDeviceDialog";
import { KIND_NAMES } from "@web/routes/devices/kinds";
import path from "@web/routes/path";
import { type FC, type ReactNode, useEffect, useRef, useState } from "react";
import { Link, useNavigate, useParams } from "react-router-dom";

const DevicesPage: FC = () => {
  const { user } = useShell();
  const { device: id } = useParams();
  const { data: devices, error } = useDevices(user !== null);
  const server = useQuery(serverQuery);
  const shares = useQuery(sharesQuery(null));
  const [isAdding, setAdding] = useState(false);
  const chosen = devices?.find((device) => device.id === id);

  return (
    <div className="min-h-0 flex-1 overflow-y-auto px-6 pb-28">
      <PageTitle page={chosen?.name ?? "Devices"} />
      <header className="flex flex-wrap items-center gap-1 py-4.5">
        <h1 className="page-title">Manage Devices</h1>
        <Info text="Add a computer to reach chosen folders on it from anywhere, without opening a port at home. The folders are chosen on the device itself." />
        <Button
          icon="plus"
          variant="main"
          className="ml-auto"
          disabled={!user}
          onClick={() => setAdding(true)}
        >
          Add Device
        </Button>
      </header>
      {(error || !user) && (
        <p role="status" className="hint pb-4">
          {error ? describe(error) : "Sign in to use your devices."}
        </p>
      )}
      <ul className="grid grid-cols-[repeat(auto-fill,minmax(min(100%,320px),1fr))] gap-4">
        <Card
          icon="server"
          name={server.data?.name ?? "This Server"}
          detail="Server · Now"
          isOnline
        >
          <Shares device={null} shares={shares.data ?? []} />
        </Card>
        {devices?.map((device) => (
          <DeviceCard key={device.id} device={device} isChosen={device.id === id} />
        ))}
      </ul>
      {isAdding && <AddDeviceDialog onClose={() => setAdding(false)} />}
    </div>
  );
};

type CardProps = {
  icon: IconName;
  name: string;
  detail: string;
  isOnline: boolean;
  isChosen?: boolean;
  menu?: ReactNode;
  children: ReactNode;
};

const Card: FC<CardProps> = ({ icon, name, detail, isOnline, isChosen, menu, children }) => {
  const card = useRef<HTMLLIElement>(null);
  useEffect(() => {
    if (isChosen) card.current?.scrollIntoView({ block: "nearest" });
  }, [isChosen]);
  return (
    <li
      ref={card}
      aria-label={name}
      aria-current={isChosen || undefined}
      className="card flex flex-col gap-3 p-4 aria-current:border-accent"
    >
      <div className="flex items-center gap-3">
        <span className="flex size-11 flex-none items-center justify-center rounded-xl bg-panel">
          <Icon name={icon} size={20} />
        </span>
        <div className="min-w-0 flex-1">
          <h2 className="truncate text-base font-medium">{name}</h2>
          <p className="hint truncate text-[13px]">{detail}</p>
        </div>
        {menu}
      </div>
      <div>
        <OnlinePill isOnline={isOnline} />
      </div>
      {children}
    </li>
  );
};

type SharesProps = { device: string | null; shares: ShareDto[] };

const Shares: FC<SharesProps> = ({ device, shares }) =>
  shares.length === 0 ? (
    <p className="hint text-[13px]">No shared folders yet.</p>
  ) : (
    <ul className="flex flex-wrap gap-1.5">
      {shares.map(({ name, access }) => (
        <li key={name} className="min-w-0">
          <Link
            to={folderUrl({ device, share: name, path: "" })}
            className={`pill h-6 max-w-full hover:underline ${access === "read_only" ? "pill-locked" : "pill-on"}`}
          >
            <Icon name="folder" size={12} />
            <span className="truncate">
              {shareTitle(name)}
              {access === "read_only" && " · Read Only"}
            </span>
          </Link>
        </li>
      ))}
    </ul>
  );

type DeviceCardProps = { device: DeviceDto; isChosen: boolean };

const DeviceCard: FC<DeviceCardProps> = ({ device, isChosen }) => {
  const { id, name, kind, online, seenAt } = device;
  const navigate = useNavigate();
  const [isRemoving, setRemoving] = useState(false);
  const shares = useQuery({ ...sharesQuery(id), enabled: online });
  const seen = online ? "Now" : seenAt ? formatMoment(seenAt) : "Never connected";

  const remove = async () => {
    await removeDevice(id);
    if (isChosen) navigate(path.devices, { replace: true });
    await queryClient.invalidateQueries({ queryKey: ["devices"] });
  };

  return (
    <Card
      icon={kind}
      name={name}
      detail={`${KIND_NAMES[kind]} · ${seen}`}
      isOnline={online}
      isChosen={isChosen}
      menu={
        <Menu
          label={`Actions for ${name}`}
          className="btn-icon"
          items={[
            {
              label: "Remove Device",
              icon: "delete",
              isDanger: true,
              run: () => setRemoving(true),
            },
          ]}
        >
          <Icon name="more" />
        </Menu>
      }
    >
      {shares.data ? (
        <Shares device={id} shares={shares.data} />
      ) : (
        <p className="hint text-[13px]">
          {shares.error
            ? describe(shares.error)
            : online
              ? "Asking for its folders."
              : "Its folders open when it is online."}
        </p>
      )}
      {isRemoving && (
        <ConfirmDialog
          title={`Remove ${name}`}
          action="Remove"
          onClose={() => setRemoving(false)}
          onConfirm={remove}
        >
          <p>
            It is disconnected at once and its key stops working. The files on it stay where they
            are.
          </p>
        </ConfirmDialog>
      )}
    </Card>
  );
};

export default DevicesPage;
