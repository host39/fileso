import type { TransferDto } from "@fileso/contracts";
import Button from "@web/components/Button/Button";
import { LOOKS } from "@web/components/Icon/EntryIcon";
import { Icon } from "@web/components/Icon/Icon";
import { ProgressBar } from "@web/components/ProgressBar";
import { formatMoment } from "@web/files/format";
import { kindOf } from "@web/files/kinds";
import { nameOf, parent } from "@web/files/place";
import { attempt } from "@web/phone/attempt";
import { Tile } from "@web/phone/components/Tile";
import { TopBar } from "@web/phone/components/TopBar";
import { useNames } from "@web/phone/connections";
import {
  cancel,
  clearFinished,
  needsAttention,
  pause,
  progressText,
  progressValue,
  resume,
  settle,
  useArrivals,
  useTransfers,
  verbOf,
} from "@web/phone/transfers";
import type { FC, ReactNode } from "react";

export const TransfersPage: FC = () => {
  const transfers = useTransfers();
  useArrivals(transfers);
  const finished = transfers.filter(({ state }) => state === "finished").reverse();
  const stuck = transfers.filter(needsAttention);
  const active = transfers.filter((one) => one.state !== "finished" && !needsAttention(one));
  return (
    <div className="flex h-full flex-col">
      <TopBar title="Transfers" />
      <main className="min-h-0 flex-1 overflow-y-auto pb-4">
        <Section title="In Progress" transfers={active} />
        <Section title="Needs Attention" transfers={stuck} />
        <Section
          title="Finished"
          transfers={finished}
          button={
            <button
              type="button"
              className="font-medium text-accent-ink"
              onClick={() => attempt(clearFinished())}
            >
              Clear
            </button>
          }
        />
        <p className="hint px-4 py-3">
          {transfers.length === 0 && "Nothing was copied yet. "}
          Transfers keep going when you use another app or lock the phone. If the phone turns off,
          they go on the next time you open Fileso.
        </p>
      </main>
    </div>
  );
};

type SectionProps = { title: string; transfers: readonly TransferDto[]; button?: ReactNode };

const Section: FC<SectionProps> = ({ title, transfers, button }) =>
  transfers.length > 0 && (
    <section aria-label={title}>
      <div className="flex items-center justify-between pr-4">
        <h2 className="list-heading">{title}</h2>
        {button}
      </div>
      <ul className="border-t border-line">
        {transfers.map((transfer) => (
          <Row key={transfer.id} transfer={transfer} />
        ))}
      </ul>
    </section>
  );

const Row: FC<{ transfer: TransferDto }> = ({ transfer }) => {
  const { id, state, source, target, message, finishedAt } = transfer;
  const names = useNames();
  const name = nameOf(target);
  // A folder has no ending, and only its name is known here.
  const [icon, color] = LOOKS[kindOf({ name, kind: "file" }).family];
  const isDownload = verbOf(transfer) === "Downloading";
  const place = isDownload ? source : target;
  const route = `${isDownload ? "From" : "To"} ${names.route(parent(place) ?? place)}`;

  if (state === "finished") {
    return (
      <li className="list-row gap-3 bg-panel px-4 py-1.5">
        <Tile icon={icon} color={color} />
        <span className="min-w-0 flex-1">
          <span className="block truncate">{name}</span>
          <span className="hint block text-xs">
            {route} · {formatMoment(finishedAt)}
          </span>
          {message && <span className="hint block text-xs">{message}</span>}
        </span>
        <Icon name="check" size={18} className="text-accent" />
      </li>
    );
  }

  const isStuck = needsAttention(transfer);
  return (
    <li className="flex gap-3 border-b border-line bg-panel px-4 py-2.5">
      <Tile icon={icon} color={color} />
      <div className="min-w-0 flex-1">
        <p className="wrap-anywhere">
          {verbOf(transfer)} {name}
        </p>
        <p className="hint mb-1.5 text-xs">{route}</p>
        <ProgressBar value={progressValue(transfer)} label={name} isStuck={isStuck} />
        <p className="hint mt-1 font-mono text-xs">{progressText(transfer)}</p>
        {message && (
          <p className="mt-2 rounded-md bg-warn-soft px-2.5 py-1.5 text-[13px] text-warn">
            {message}
          </p>
        )}
        <div className="mt-2.5 flex flex-wrap gap-2">
          {(state === "running" || state === "waiting") && (
            <Button className="h-10" icon="pause" onClick={() => attempt(pause(id))}>
              Pause
            </Button>
          )}
          {(state === "paused" || state === "failed") && (
            <Button className="h-10" icon="play" variant="main" onClick={() => attempt(resume(id))}>
              Resume
            </Button>
          )}
          {state === "taken" && (
            <>
              <Button className="h-10" variant="main" onClick={() => attempt(settle(id, false))}>
                Keep Both
              </Button>
              <Button className="h-10" variant="danger" onClick={() => attempt(settle(id, true))}>
                Replace
              </Button>
            </>
          )}
          <Button className="h-10" icon="close" onClick={() => attempt(cancel(id))}>
            Cancel
          </Button>
        </div>
      </div>
    </li>
  );
};
