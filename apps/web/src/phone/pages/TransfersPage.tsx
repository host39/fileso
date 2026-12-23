import type { TransferDto } from "@fileso/contracts";
import Button from "@web/components/Button/Button";
import { LOOKS } from "@web/components/Icon/EntryIcon";
import { Icon } from "@web/components/Icon/Icon";
import { Info } from "@web/components/Popup/Info";
import { ProgressBar } from "@web/components/ProgressBar";
import { formatMoment } from "@web/files/format";
import { kindOf } from "@web/files/kinds";
import { nameOf, parent } from "@web/files/place";
import { attempt } from "@web/phone/attempt";
import { type Action, Sheet } from "@web/phone/components/Sheet";
import { BarButton, TopBar } from "@web/phone/components/TopBar";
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
  useTransfers,
  verbOf,
} from "@web/phone/transfers";
import { type FC, useState } from "react";

export const TransfersPage: FC = () => {
  const transfers = useTransfers();
  const [isOpen, setOpen] = useState(false);
  const finished = transfers.filter(({ state }) => state === "finished").reverse();
  const stuck = transfers.filter(needsAttention);
  const active = transfers.filter((one) => one.state !== "finished" && !needsAttention(one));
  const actions: Action[] = [
    {
      icon: "check",
      title: "Clear Finished",
      isDisabled: finished.length === 0,
      run: () => attempt(clearFinished()),
    },
  ];
  return (
    <div className="flex h-full flex-col">
      <TopBar title="Transfers">
        <Info
          className="size-12"
          text="Transfers keep going when you use another app or lock the phone. If the phone turns off, they go on the next time you open Fileso."
        />
        <BarButton icon="more" label="More Options" onClick={() => setOpen(true)} />
      </TopBar>
      <main className="min-h-0 flex-1 overflow-y-auto pb-4">
        <Group title="Needs Attention" transfers={stuck} />
        <Group title="In Progress" transfers={active} />
        <Group title="Finished" transfers={finished} />
        {transfers.length === 0 && <p className="hint p-10 text-center">Nothing was copied yet.</p>}
      </main>
      {isOpen && <Sheet label="More Options" actions={actions} onClose={() => setOpen(false)} />}
    </div>
  );
};

type GroupProps = { title: string; transfers: readonly TransferDto[] };

const Group: FC<GroupProps> = ({ title, transfers }) =>
  transfers.length > 0 && (
    <section aria-label={title}>
      <h2 className="px-4 pt-3 pb-1 text-[15px] font-medium">{title}</h2>
      <ul>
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
      <li className="flex items-center gap-4.5 border-b border-line px-4.5 py-3">
        <Icon name="check" size={20} className="text-online" />
        <span className="min-w-0 flex-1">
          <span className="block truncate text-[15px]">{name}</span>
          <span className="hint block text-[13px]">
            {route} · {formatMoment(finishedAt)}
          </span>
          {message && <span className="hint block text-[13px]">{message}</span>}
        </span>
      </li>
    );
  }

  const isStuck = needsAttention(transfer);
  return (
    <li className="flex gap-4 border-b border-line px-4.5 py-3.5">
      <Icon name={icon} size={22} className={`mt-1 ${color}`} />
      <div className="min-w-0 flex-1">
        <p className="text-[15px] wrap-anywhere">
          {verbOf(transfer)} {name}
        </p>
        <p className="hint pb-2 text-[13px]">{route}</p>
        <ProgressBar value={progressValue(transfer)} label={name} isStuck={isStuck} />
        <p className="measure mt-2">{progressText(transfer)}</p>
        {message && (
          <p className="mt-2 flex items-start gap-2 text-problem-ink">
            <Icon name="warning" size={16} className="mt-0.5 flex-none" />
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
              <Button className="h-10" onClick={() => attempt(settle(id, true))}>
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
