import { OnlinePill } from "@web/components/OnlinePill";
import { PasteBar } from "@web/phone/components/PasteBar";
import { Tile } from "@web/phone/components/Tile";
import { TopBar } from "@web/phone/components/TopBar";
import { usePeers } from "@web/phone/connections";
import paths from "@web/phone/paths";
import { useSharing } from "@web/phone/sharing";
import type { FC } from "react";
import { Link } from "react-router-dom";

/** The computers and phones of the owner, reached through a Fileso server. */
export const DevicesPage: FC = () => {
  const { data: status } = useSharing();
  return (
    <div className="flex h-full flex-col">
      <TopBar title="My Devices" />
      <main className="min-h-0 flex-1 overflow-y-auto pt-2">
        {usePeers().map(({ id, name, online, server }) => {
          const isThis = status?.device ? id.endsWith(status.device) : false;
          const row = (
            <>
              <Tile icon={isThis ? "phone" : "device"} color="text-ink-soft" />
              <span className="min-w-0 flex-1">
                <span className="block truncate font-medium">{name}</span>
                <span className="hint block truncate text-xs">
                  {isThis ? "This phone" : `Through ${server.name}`}
                </span>
              </span>
              <OnlinePill isOnline={online} />
            </>
          );
          const look = "list-row gap-3 bg-panel px-4 py-1.5";
          return online && !isThis ? (
            <Link key={id} to={paths.deviceOf(id)} className={`${look} active:bg-panel-hover`}>
              {row}
            </Link>
          ) : (
            <div key={id} className={look}>
              {row}
            </div>
          );
        })}
      </main>
      <PasteBar folder={null} present={[]} />
    </div>
  );
};
