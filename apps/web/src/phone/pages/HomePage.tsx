import type { StorageDto } from "@fileso/contracts";
import { Icon } from "@web/components/Icon/Icon";
import { Logo } from "@web/components/Icon/Logo";
import { ProgressBar } from "@web/components/ProgressBar";
import { formatProgress, formatSize } from "@web/files/format";
import { folderUrl } from "@web/files/place";
import { Network } from "@web/phone/components/Network";
import { PasteBar } from "@web/phone/components/PasteBar";
import { Tile } from "@web/phone/components/Tile";
import { BarButton, TopBar } from "@web/phone/components/TopBar";
import { GROUPS, KINDS } from "@web/phone/groups";
import { usedOf, useStorages, useSummary } from "@web/phone/library";
import paths from "@web/phone/paths";
import type { FC } from "react";
import { Link, useNavigate } from "react-router-dom";

export const HomePage: FC = () => {
  const navigate = useNavigate();
  const { data: storages } = useStorages();
  const { data: summary } = useSummary();
  return (
    <div className="flex h-full flex-col">
      <TopBar
        title="Fileso"
        start={
          <span className="pr-1.5 pl-3.5">
            <Logo size={28} />
          </span>
        }
      >
        <BarButton icon="search" label="Search" onClick={() => navigate(paths.search)} />
        <BarButton icon="settings" label="Settings" onClick={() => navigate(paths.settings)} />
      </TopBar>
      <main className="min-h-0 flex-1 overflow-y-auto pb-4">
        <h2 className="list-heading">Storage</h2>
        {storages?.map((storage) => (
          <StorageRow key={storage.share} storage={storage} />
        ))}
        <h2 className="list-heading">Browse by Kind</h2>
        <div className="grid grid-cols-3 border-y border-line bg-panel">
          {KINDS.map((kind) => {
            const { title, icon, color } = GROUPS[kind];
            const found = summary?.find(({ group }) => group === kind);
            return (
              <Link
                key={kind}
                to={paths.groupOf(kind)}
                className="flex flex-col items-center pt-2 pb-1.5 active:bg-panel-hover"
              >
                <Tile icon={icon} color={color} />
                <span className="mt-1 font-medium">{title}</span>
                <span className="hint font-mono text-xs">
                  {found?.count.toLocaleString("en-US") ?? "…"}
                </span>
              </Link>
            );
          })}
        </div>
        <Link
          to={paths.cleanUp}
          className="list-row mt-2 gap-3 bg-panel px-4 active:bg-panel-hover"
        >
          <Tile icon="broom" color="text-folder" />
          <span className="flex-1">
            <span className="block font-medium">Clean Up</span>
            <span className="hint text-xs">Large files, old downloads and empty folders</span>
          </span>
          <Icon name="forward" size={18} />
        </Link>
        <Network />
      </main>
      <PasteBar folder={null} present={[]} />
    </div>
  );
};

const StorageRow: FC<{ storage: StorageDto }> = ({ storage }) => {
  const { share, name, removable, size, free } = storage;
  const used = usedOf(storage);
  return (
    <Link
      to={folderUrl({ device: null, share, path: "" })}
      className="list-row gap-3 bg-panel px-4 py-1.5 active:bg-panel-hover"
    >
      <Tile icon={removable ? "card" : "phone"} color="text-ink-soft" />
      <span className="min-w-0 flex-1">
        <span className="mb-1 flex justify-between gap-3">
          <b className="truncate font-medium">{name}</b>
          <span className="hint font-mono text-xs whitespace-nowrap">{formatSize(free)} free</span>
        </span>
        <ProgressBar value={size > 0 ? used / size : 0} label={`${name}, used`} />
        <span className="hint text-xs">{formatProgress(used, size)} used</span>
      </span>
    </Link>
  );
};
