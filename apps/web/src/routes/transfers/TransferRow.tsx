import { describe } from "@web/api/client";
import Button from "@web/components/Button/Button";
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
      <li className="flex flex-wrap items-center gap-x-3 px-4 py-2.5">
        <Icon name="check" className="text-accent" />
        <span className="min-w-0 flex-1 wrap-anywhere">
          <b className="font-semibold">{nameOf(target)}</b>{" "}
          <span className="hint">
            {from ? "copied" : "uploaded"} to {folder}. {message}
          </span>
        </span>
        <span className="hint font-mono text-xs">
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
      icon={from ? "copy" : "upload"}
      name={nameOf(target)}
      route={`${from ? "copy" : "upload"} to ${folder}`}
      progress={progressText(transfer)}
      value={progressValue(transfer)}
      isStuck={needsAttention(transfer)}
      message={message}
    >
      {state === "running" && source && (
        <Button icon="pause" onClick={() => pause(id)}>
          Pause
        </Button>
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
          <Button variant="danger" onClick={() => attempt(settle(id, "replace"))}>
            Replace
          </Button>
        </>
      )}
      {(source || state !== "running") && (
        <Button icon="close" onClick={() => attempt(cancel(id))}>
          Cancel
        </Button>
      )}
    </Row>
  );
};
