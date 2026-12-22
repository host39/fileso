import { useQuery } from "@tanstack/react-query";
import { describe } from "@web/api/client";
import { sharesQuery } from "@web/api/queries";
import { AccessPill } from "@web/components/AccessPill";
import { folderUrl } from "@web/files/place";
import { ConnectionMenu } from "@web/phone/components/ConnectionMenu";
import { PasteBar } from "@web/phone/components/PasteBar";
import { Tile } from "@web/phone/components/Tile";
import { BarButton, TopBar } from "@web/phone/components/TopBar";
import { useConnections, useNames } from "@web/phone/connections";
import { type FC, useState } from "react";
import { Link, useParams } from "react-router-dom";

/** The shares of a Fileso server, or of a device behind one. */
export const DevicePage: FC = () => {
  const { device = "" } = useParams();
  const names = useNames();
  const { data: connections } = useConnections();
  const { data: shares, error, isPending } = useQuery(sharesQuery(device));
  const [isOpen, setOpen] = useState(false);
  const connection = connections?.find(({ id }) => id === device);
  return (
    <div className="flex h-full flex-col">
      <TopBar title={names.device(device)} subtitle={connection?.address ?? "My Devices"}>
        {connection && <BarButton icon="more" label="More Options" onClick={() => setOpen(true)} />}
      </TopBar>
      <main className="min-h-0 flex-1 overflow-y-auto">
        <h2 className="list-heading">Shares</h2>
        {shares?.map(({ name, access }) => (
          <Link
            key={name}
            to={folderUrl({ device, share: name, path: "" })}
            className="list-row gap-3 bg-panel px-4 active:bg-panel-hover"
          >
            <Tile icon="folder" color="text-folder" />
            <span className="min-w-0 flex-1 truncate font-medium">{name}</span>
            <AccessPill access={access} />
          </Link>
        ))}
        {!shares?.length && (
          <p className="hint p-6 text-center">
            {error ? describe(error) : isPending ? "Asking for the shares." : "Nothing is shared."}
          </p>
        )}
      </main>
      <PasteBar folder={null} present={[]} />
      {isOpen && connection && (
        <ConnectionMenu connection={connection} onClose={() => setOpen(false)} />
      )}
    </div>
  );
};
