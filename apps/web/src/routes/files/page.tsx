import type { ShareAccess } from "@fileso/contracts";
import { useQuery } from "@tanstack/react-query";
import { sharesQuery, useDevices } from "@web/api/queries";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { useShell } from "@web/components/Shell/context";
import { folderUrl, nameOf, type Place } from "@web/files/place";
import { Folder } from "@web/routes/files/Folder";
import { changeSettings, getSettings } from "@web/state/settings";
import { type FC, useEffect } from "react";
import { useParams } from "react-router-dom";

const FilesPage: FC = () => {
  const { device = null, share = "", "*": rest = "" } = useParams();
  const { user } = useShell();
  const place: Place = { device, share, path: rest.replace(/\/+$/, "") };
  const url = folderUrl(place);
  const shares = useQuery(sharesQuery(device));
  const devices = useDevices(user !== null);
  const access: ShareAccess =
    shares.data?.find(({ name }) => name === share)?.access ?? "read_only";
  const machine =
    device === null ? "Server" : (devices.data?.find(({ id }) => id === device)?.name ?? "Device");

  useEffect(() => {
    if (getSettings().lastFolder !== url) changeSettings({ lastFolder: url });
  }, [url]);

  return (
    <>
      <PageTitle page={nameOf(place)} />
      <Folder
        key={url}
        place={place}
        machine={machine}
        access={access}
        isAccessKnown={shares.data !== undefined}
      />
    </>
  );
};

export default FilesPage;
