import { IconButton } from "@web/components/Button/IconButton";
import { EntryIcon } from "@web/components/Icon/EntryIcon";
import { Icon } from "@web/components/Icon/Icon";
import { ProgressBar } from "@web/components/ProgressBar";
import { count } from "@web/files/format";
import { titleOf } from "@web/files/place";
import path from "@web/routes/path";
import { isActive, needsAttention, pause, type Transfer, useTransfers } from "@web/transfers/queue";
import { progressText, progressValue } from "@web/transfers/words";
import { type FC, useState } from "react";
import { Link, useLocation } from "react-router-dom";

const SHOWN = 3;

/** What is going on right now, on every page but the one that lists it anyway. */
export const TransferPanel: FC = () => {
  const transfers = useTransfers();
  const { pathname } = useLocation();
  const [isFolded, setFolded] = useState(false);
  const stuck = transfers.filter(needsAttention);
  const active = transfers.filter(isActive);
  if (pathname === path.transfers || stuck.length + active.length === 0) return null;

  const isUpload = active.every((transfer) => transfer.from === null);
  const title =
    active.length > 0
      ? `${isUpload ? "Uploading" : "Transferring"} ${count(active.length, "Item")}`
      : `${count(stuck.length, "Transfer")} Stopped`;
  const running = active.filter((transfer) => transfer.state === "running");
  const waiting = active.filter((transfer) => transfer.state !== "running");
  const shown = [...stuck, ...running, ...waiting].slice(0, SHOWN);

  return (
    <section
      aria-label="Transfers in Progress"
      className="floating fixed right-4 bottom-4 z-10 w-95 max-w-[calc(100vw-32px)] overflow-hidden"
    >
      <header className="flex h-13 items-center bg-quiet pr-1.5 pl-4.5 dark:bg-quiet-strong">
        <h2 className="flex-1 font-semibold">{title}</h2>
        <IconButton
          icon="down"
          label={isFolded ? "Show Items" : "Hide Items"}
          aria-expanded={!isFolded}
          className={isFolded ? "rotate-180" : ""}
          onClick={() => setFolded(!isFolded)}
        />
        <Link
          to={path.transfers}
          aria-label="All Transfers"
          title="All Transfers"
          className="btn-icon"
        >
          <Icon name="transfers" />
        </Link>
      </header>
      {!isFolded && (
        <ul className="py-1.5">
          {shown.map((transfer) => (
            <PanelRow key={transfer.id} transfer={transfer} />
          ))}
        </ul>
      )}
    </section>
  );
};

const PanelRow: FC<{ transfer: Transfer }> = ({ transfer }) => {
  const name = titleOf(transfer.target);
  const isStuck = needsAttention(transfer);
  return (
    <li className="flex items-center gap-3 px-4.5 py-2">
      <EntryIcon entry={{ kind: "file", name }} />
      <div className="min-w-0 flex-1">
        <p className="truncate pb-1.5 font-medium">{name}</p>
        <ProgressBar value={progressValue(transfer)} label={name} isStuck={isStuck} />
        <p className={`pt-1.5 text-xs ${isStuck ? "text-problem-ink" : "measure"}`}>
          {transfer.message ?? progressText(transfer)}
        </p>
      </div>
      {transfer.source && transfer.state === "running" && (
        <IconButton icon="pause" label={`Pause ${name}`} onClick={() => pause(transfer.id)} />
      )}
    </li>
  );
};
