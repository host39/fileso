import type { ShareAccess } from "@fileso/contracts";
import { useQuery } from "@tanstack/react-query";
import { serverQuery, sharesQuery, useDevices } from "@web/api/queries";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { useShell } from "@web/components/Shell/context";
import { folderUrl, type Place, titleOf } from "@web/files/place";
import { Folder } from "@web/routes/files/Folder";
import { changeSettings, getSettings } from "@web/state/settings";
import { type FC, useEffect, useMemo } from "react";
import { useParams } from "react-router-dom";

const FilesPage: FC = () => {
  const { device = null, share = "", "*": rest = "" } = useParams();
  const { user } = useShell();
  const path = rest.replace(/\/+$/, "");
  const place: Place = useMemo(() => ({ device, share, path }), [device, share, path]);
  const url = folderUrl(place);
  const shares = useQuery(sharesQuery(device));
  const server = useQuery(serverQuery);
  const devices = useDevices(user !== null);
  const access: ShareAccess =
    shares.data?.find(({ name }) => name === share)?.access ?? "read_only";
  const writable = shares.data?.find(({ access }) => access === "read_write");
  const machine =
    device === null
      ? (server.data?.name ?? "Server")
      : (devices.data?.find(({ id }) => id === device)?.name ?? "Device");

  useEffect(() => {
    if (getSettings().lastFolder !== url) changeSettings({ lastFolder: url });
  }, [url]);

  return (
    <>
      <PageTitle page={titleOf(place)} />
      <Folder
        key={url}
        place={place}
        machine={machine}
        access={access}
        isAccessKnown={shares.data !== undefined}
        writableShare={writable?.name ?? null}
      />
    </>
  );
};

export default FilesPage;
