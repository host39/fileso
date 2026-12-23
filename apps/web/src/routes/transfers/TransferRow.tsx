import { describe } from "@web/api/client";
import Button from "@web/components/Button/Button";
import { IconButton } from "@web/components/Button/IconButton";
import { Icon } from "@web/components/Icon/Icon";
import { formatSize } from "@web/files/format";
import { label, nameOf, parent } from "@web/files/place";
import { Row } from "@web/routes/transfers/Row";
import { notify } from "@web/state/notices";
import { cancel, needsAttention, pause, resume, settle, type Transfer } from "@web/transfers/queue";
import { progressText, progressValue } from "@web/transfers/words";
import type { FC } from "react";

const TIME = new Intl.DateTimeFormat("en-US", { timeStyle: "short" });

export const TransferRow: FC<{ transfer: Transfer }> = ({ transfer }) => {
  const { id, state, source, from, target, size, message, finishedAt } = transfer;
  const folder = label(parent(target) ?? target);

  if (state === "finished") {
    return (
      <li className="flex flex-wrap items-center gap-x-4 border-b border-line px-6 py-3.5">
        <Icon name="check" size={20} className="text-online" />
        <span className="min-w-0 flex-1 wrap-anywhere">
          <b className="font-semibold">{nameOf(target)}</b>{" "}
          <span className="hint">
            {from ? "copied" : "uploaded"} to {folder}
            {message && `. ${message}`}
          </span>
        </span>
        <span className="measure">
          {size > 0 && `${formatSize(size)} · `}
          {finishedAt && TIME.format(finishedAt)}
        </span>
      </li>
    );
  }

  const attempt = (work: Promise<void>) =>
    work.catch((error: unknown) => notify("warning", "That Did Not Work", describe(error)));

  return (
    <Row
      name={nameOf(target)}
      route={`${from ? "copy to" : "to"} ${folder}`}
      progress={progressText(transfer)}
      value={progressValue(transfer)}
      isStuck={needsAttention(transfer)}
      message={message}
    >
      {state === "running" && source && (
        <IconButton icon="pause" label="Pause" onClick={() => pause(id)} />
      )}
      {(state === "paused" || state === "failed") && (
        <Button icon="retry" variant="main" onClick={() => resume(id)}>
          {state === "paused" ? "Resume" : "Try Again"}
        </Button>
      )}
      {state === "taken" && (
        <>
          <Button variant="main" onClick={() => attempt(settle(id, "keep both"))}>
            Keep Both
          </Button>
          <Button onClick={() => attempt(settle(id, "replace"))}>Replace</Button>
        </>
      )}
      {(source || state !== "running") && (
        <IconButton icon="close" label="Cancel" onClick={() => attempt(cancel(id))} />
      )}
    </Row>
  );
};
