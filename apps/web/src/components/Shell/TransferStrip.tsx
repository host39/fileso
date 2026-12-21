import Button from "@web/components/Button/Button";
import { Icon } from "@web/components/Icon/Icon";
import { ProgressBar } from "@web/components/ProgressBar";
import { label, nameOf, parent } from "@web/files/place";
import path from "@web/routes/path";
import { isActive, needsAttention, pause, type Transfer, useTransfers } from "@web/transfers/queue";
import { progressText, progressValue } from "@web/transfers/words";
import type { FC } from "react";
import { Link, useLocation } from "react-router-dom";

/** What is going on right now, on every page but the one that lists it anyway. */
export const TransferStrip: FC = () => {
  const transfers = useTransfers();
  const { pathname } = useLocation();
  if (pathname === path.transfers) return null;

  const active = transfers.filter(isActive);
  const stuck = transfers.filter(needsAttention);
  const current = active.find((transfer) => transfer.state === "running") ?? active[0];
  const [firstStuck] = stuck;
  if (!current && !firstStuck) return null;

  return (
    <section
      aria-label="Transfers in Progress"
      className="flex items-center gap-3.5 border-t border-line bg-panel px-4 py-2"
    >
      {current ? (
        <Current transfer={current} others={active.length - 1} />
      ) : (
        <>
          <Icon name="warning" size={16} className="text-warn-strong" />
          <span className="min-w-0 flex-1 truncate">
            <b className="font-semibold">{firstStuck && nameOf(firstStuck.target)}</b>{" "}
            {stuck.length > 1 ? `and ${stuck.length - 1} more need you` : "needs you"}
          </span>
        </>
      )}
      <Link className="btn" to={path.transfers}>
        All Transfers
      </Link>
    </section>
  );
};

type CurrentProps = { transfer: Transfer; others: number };

const Current: FC<CurrentProps> = ({ transfer, others }) => (
  <>
    <Icon
      name={transfer.from ? "copy" : "upload"}
      size={16}
      className="hidden text-accent sm:block"
    />
    <div className="min-w-0 flex-1">
      <div className="mb-1 flex flex-wrap justify-between gap-x-3">
        <span className="min-w-0 truncate">
          <b className="font-semibold">
            {transfer.from ? "Copying" : "Uploading"} {nameOf(transfer.target)}
          </b>
          <span className="hint"> to {label(parent(transfer.target) ?? transfer.target)}</span>
          {others > 0 && <span className="hint"> and {others} more</span>}
        </span>
        <span className="hint font-mono text-xs">{transfer.message ?? progressText(transfer)}</span>
      </div>
      <ProgressBar value={progressValue(transfer)} label={nameOf(transfer.target)} />
    </div>
    {transfer.source && (
      <Button icon="pause" className="hidden sm:flex" onClick={() => pause(transfer.id)}>
        Pause
      </Button>
    )}
  </>
);
