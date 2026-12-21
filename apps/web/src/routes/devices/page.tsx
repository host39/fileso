import type { DeviceDto } from "@fileso/contracts";
import { useQuery } from "@tanstack/react-query";
import { describe } from "@web/api/client";
import { queryClient, sharesQuery, useDevices } from "@web/api/queries";
import { removeDevice } from "@web/api/routes/devices";
import { AccessPill } from "@web/components/AccessPill";
import Button from "@web/components/Button/Button";
import { ConfirmDialog } from "@web/components/Dialog/ConfirmDialog";
import { Icon } from "@web/components/Icon/Icon";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { useShell } from "@web/components/Shell/context";
import { formatMoment } from "@web/files/format";
import { folderUrl } from "@web/files/place";
import { AddDeviceDialog } from "@web/routes/devices/AddDeviceDialog";
import path from "@web/routes/path";
import { type FC, useState } from "react";
import { Link, useNavigate, useParams } from "react-router-dom";

const DevicesPage: FC = () => {
  const { user } = useShell();
  const { device: id } = useParams();
  const { data: devices, error } = useDevices(user !== null);
  const [isAdding, setAdding] = useState(false);
  const chosen = devices?.find((device) => device.id === id);

  return (
    <>
      <PageTitle page={chosen?.name ?? "Devices"} />
      <header className="page-head">
        <div>
          <h1 className="page-title">My Devices</h1>
          <p className="hint mt-1">Each device offers only the folders chosen on it.</p>
        </div>
        <Button icon="plus" variant="main" disabled={!user} onClick={() => setAdding(true)}>
          Add Device
        </Button>
      </header>
      <div className="flex flex-wrap items-start gap-4 p-4 sm:p-6">
        <div className="card min-w-0 flex-[999_1_480px] overflow-hidden">
          {error || !user ? (
            <p className="hint p-6">{error ? describe(error) : "Sign in to use your devices."}</p>
          ) : devices?.length === 0 ? (
            <p className="hint p-6">
              No devices yet. Add a computer to reach chosen folders on it from anywhere, without
              opening a port at home.
            </p>
          ) : (
            <table className="w-full border-collapse">
              <thead>
                <tr>
                  <th className="cell-head">Device</th>
                  <th className="cell-head">Status</th>
                  <th className="cell-head hidden sm:table-cell">Last Seen</th>
                </tr>
              </thead>
              <tbody>
                {devices?.map((device) => (
                  <DeviceRow key={device.id} device={device} isChosen={device.id === id} />
                ))}
              </tbody>
            </table>
          )}
        </div>
        {chosen && <DeviceCard key={chosen.id} device={chosen} />}
      </div>
      {isAdding && <AddDeviceDialog onClose={() => setAdding(false)} />}
    </>
  );
};

const DeviceRow: FC<{ device: DeviceDto; isChosen: boolean }> = ({ device, isChosen }) => (
  <tr className={isChosen ? "bg-accent-soft" : "hover:bg-panel-soft"}>
    <td className="cell">
      <Link
        to={path.device(device.id)}
        aria-current={isChosen ? "page" : undefined}
        className="flex items-center gap-2 font-medium hover:underline"
      >
        <Icon name="device" />
        <span className="wrap-anywhere">{device.name}</span>
      </Link>
    </td>
    <td className="cell">
      <StatusPill isOnline={device.online} />
    </td>
    <td className="cell hint hidden sm:table-cell">{lastSeen(device)}</td>
  </tr>
);

const StatusPill: FC<{ isOnline: boolean }> = ({ isOnline }) => (
  <span className={`pill ${isOnline ? "bg-accent-soft text-accent-ink" : "hint bg-panel-hover"}`}>
    {isOnline && <span className="size-1.5 rounded-full bg-accent" />}
    {isOnline ? "Online" : "Offline"}
  </span>
);

function lastSeen({ online, seenAt }: DeviceDto): string {
  if (online) return "Now";
  return seenAt ? formatMoment(seenAt) : "Never connected";
}

const DeviceCard: FC<{ device: DeviceDto }> = ({ device }) => {
  const navigate = useNavigate();
  const [isRemoving, setRemoving] = useState(false);
  const shares = useQuery({ ...sharesQuery(device.id), enabled: device.online });

  const remove = async () => {
    await removeDevice(device.id);
    navigate(path.devices, { replace: true });
    await queryClient.invalidateQueries({ queryKey: ["devices"] });
  };

  return (
    <section aria-label={device.name} className="card min-w-0 flex-[1_1_300px] p-4">
      <h2 className="text-base font-semibold wrap-anywhere">{device.name}</h2>
      <p className="hint">
        {device.online ? "Online now" : `Offline. Last seen: ${lastSeen(device)}`}
      </p>
      <h3 className="mt-4 mb-1.5 font-semibold">Shared Folders</h3>
      {!device.online ? (
        <p className="hint">You can open them when the device is online.</p>
      ) : shares.error ? (
        <p className="hint">{describe(shares.error)}</p>
      ) : (
        <ul>
          {shares.data?.map(({ name, access }) => (
            <li key={name} className="flex items-center gap-2 border-t border-line py-2">
              <Icon name="folder" className="text-folder" />
              <Link
                to={folderUrl({ device: device.id, share: name, path: "" })}
                className="min-w-0 flex-1 truncate font-medium hover:underline"
              >
                {name}
              </Link>
              <AccessPill access={access} />
            </li>
          ))}
          {shares.data?.length === 0 && <li className="hint">None yet.</li>}
        </ul>
      )}
      <p className="hint my-3">Folders are chosen on {device.name} itself.</p>
      <Button icon="close" variant="danger" onClick={() => setRemoving(true)}>
        Remove Device
      </Button>
      {isRemoving && (
        <ConfirmDialog
          title={`Remove ${device.name}`}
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
    </section>
  );
};

export default DevicesPage;
