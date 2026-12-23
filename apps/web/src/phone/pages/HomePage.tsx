import type { ConnectionDto, StorageDto } from "@fileso/contracts";
import { useQuery } from "@tanstack/react-query";
import { sharesQuery } from "@web/api/queries";
import { Icon } from "@web/components/Icon/Icon";
import { ProgressBar } from "@web/components/ProgressBar";
import { formatProgress, formatSize } from "@web/files/format";
import { child, folderUrl, nameOf, shareTitle } from "@web/files/place";
import { Banner, Section } from "@web/phone/components/Card";
import { ConnectionSheet } from "@web/phone/components/ConnectionSheet";
import { PasteBar } from "@web/phone/components/PasteBar";
import { type Action, Sheet } from "@web/phone/components/Sheet";
import { AddButton } from "@web/phone/components/Tabs";
import { SearchBar } from "@web/phone/components/TopBar";
import { useConnections } from "@web/phone/connections";
import { CLUTTER, GROUPS, KINDS } from "@web/phone/groups";
import { usedOf, useStorages, useSummary } from "@web/phone/library";
import paths from "@web/phone/paths";
import {
  isActive,
  needsAttention,
  progressValue,
  useTransfers,
  verbOf,
} from "@web/phone/transfers";
import { NewFolderDialog } from "@web/routes/files/NewFolderDialog";
import { type FC, useState } from "react";
import { Link, useNavigate } from "react-router-dom";

export const HomePage: FC = () => {
  const { data: storages } = useStorages();
  const { data: summary = [] } = useSummary();
  const { data: connections = [] } = useConnections();
  const servers = connections.filter(({ kind, locked }) => kind === "fileso" && !locked);
  // A large old download counts twice, so this is only the most there can be.
  const clutter = CLUTTER.reduce(
    (sum, group) => sum + (summary.find((one) => one.group === group)?.size ?? 0),
    0
  );
  return (
    <div className="flex h-full flex-col">
      <SearchBar />
      <div className="relative flex min-h-0 flex-1 flex-col">
        <main className="min-h-0 flex-1 overflow-y-auto pb-24">
          <Section title="Storage">
            <div className="rounded-2xl bg-panel py-1.5">
              {storages?.map((storage) => (
                <StorageRow key={storage.share} storage={storage} />
              ))}
            </div>
          </Section>
          <Section title="Browse By Kind">
            <div className="-mx-3 flex gap-2 overflow-x-auto px-3">
              {KINDS.map((kind) => {
                const { title, icon, color } = GROUPS[kind];
                return (
                  <Link
                    key={kind}
                    to={paths.groupOf(kind)}
                    className="flex h-10 flex-none items-center gap-2 rounded-full border border-line bg-panel px-4 font-medium active:bg-quiet"
                  >
                    <Icon name={icon} className={color} />
                    {title}
                  </Link>
                );
              })}
            </div>
          </Section>
          <Banner
            icon="broom"
            title="Clean Up"
            hint={
              clutter > 0
                ? `Up to ${formatSize(clutter)} can be cleared`
                : "Large files, old downloads and empty folders"
            }
            to={paths.cleanUp}
            className="bg-problem-soft text-problem-ink"
          />
          {servers.map((server) => (
            <ServerShares key={server.id} server={server} />
          ))}
          <CurrentTransfer />
        </main>
        <Add />
      </div>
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
      className="flex items-center gap-4 px-4.5 py-2 active:bg-quiet"
    >
      <Icon name={removable ? "card" : "phone"} size={22} className="text-ink-soft" />
      <span className="min-w-0 flex-1">
        <span className="mb-1.5 flex items-baseline justify-between gap-3">
          <span className="truncate text-[15px] font-medium">{name}</span>
          <span className="measure whitespace-nowrap">{formatSize(free)} free</span>
        </span>
        <ProgressBar value={size > 0 ? used / size : 0} label={`${name}, used`} />
        <span className="hint mt-1 block text-[13px]">{formatProgress(used, size)} used</span>
      </span>
    </Link>
  );
};

const ServerShares: FC<{ server: ConnectionDto }> = ({ server: { id, name } }) => {
  const { data: shares = [] } = useQuery(sharesQuery(id));
  if (shares.length === 0) return null;
  return (
    <Section
      title={`Shares On ${name}`}
      end={
        <Link to={paths.deviceOf(id)} className="py-2 font-medium text-accent-ink">
          See All
        </Link>
      }
    >
      <div className="-mx-3 flex gap-2.5 overflow-x-auto px-3">
        {shares.map((share) => (
          <Link
            key={share.name}
            to={folderUrl({ device: id, share: share.name, path: "" })}
            className="w-44 flex-none rounded-2xl bg-panel px-3 py-3 active:bg-quiet"
          >
            <Icon name="folder" size={22} className="mb-4 text-ink-soft" />
            <span className="block truncate text-[15px] font-medium">{shareTitle(share.name)}</span>
            <span className="hint block truncate text-[13px]">{name}</span>
          </Link>
        ))}
      </div>
    </Section>
  );
};

/** The transfer that is running, or the first one that is stuck. Leads to all of them. */
const CurrentTransfer: FC = () => {
  const transfers = useTransfers();
  const active = transfers.filter(isActive);
  const current =
    transfers.find(needsAttention) ?? active.find(({ state }) => state === "running") ?? active[0];
  if (!current) return null;
  const isStuck = needsAttention(current);
  const value = progressValue(current);
  const name = nameOf(current.target);
  return (
    <Link
      to={paths.transfers}
      aria-label="Current Transfer"
      className="mx-3 mt-3 flex items-center gap-4 rounded-2xl bg-panel px-4 py-3 active:bg-quiet"
    >
      <Icon
        name={isStuck ? "warning" : "transfers"}
        className={isStuck ? "text-problem-ink" : "text-accent"}
      />
      <span className="min-w-0 flex-1">
        <span className="mb-1.5 flex justify-between gap-3">
          <span className="truncate font-medium">
            {isStuck ? "Stopped:" : verbOf(current)} {name}
          </span>
          {value !== null && <span className="measure">{Math.floor(value * 100)}%</span>}
        </span>
        <ProgressBar value={value} label={name} isStuck={isStuck} />
      </span>
    </Link>
  );
};

/** What can be made from the start screen. */
const Add: FC = () => {
  const navigate = useNavigate();
  const { data: storages = [] } = useStorages();
  const [open, setOpen] = useState<"menu" | "folder" | "connection" | null>(null);
  const main = storages.find(({ removable }) => !removable);
  const root = main && { device: null, share: main.share, path: "" };
  const close = () => setOpen(null);
  const actions: Action[] = [
    {
      icon: "newFolder",
      title: "New Folder",
      isDisabled: !root,
      run: () => setOpen("folder"),
    },
    { icon: "server", title: "Add Connection", run: () => setOpen("connection") },
    { icon: "share", title: "Share From This Phone", run: () => navigate(paths.sharing) },
  ];
  return (
    <>
      <AddButton label="New" onClick={() => setOpen("menu")} />
      {open === "menu" && (
        // It closes before its action runs, which may have opened something else.
        <Sheet
          label="New"
          actions={actions}
          onClose={() => setOpen((now) => (now === "menu" ? null : now))}
        />
      )}
      {open === "folder" && root && (
        <NewFolderDialog
          folder={root}
          onClose={close}
          onCreated={(name) => navigate(folderUrl(child(root, name)))}
        />
      )}
      {open === "connection" && <ConnectionSheet connection={null} onClose={close} />}
    </>
  );
};
