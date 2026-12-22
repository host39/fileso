import Button from "@web/components/Button/Button";
import { Icon } from "@web/components/Icon/Icon";
import { ProgressBar } from "@web/components/ProgressBar";
import { nameOf } from "@web/files/place";
import { cancel, isActive, needsAttention, resume, useTransfers } from "@web/transfers/queue";
import { progressValue } from "@web/transfers/words";
import type { FC } from "react";

/** The copy that is running, or the first one that failed. */
export const CopyStrip: FC = () => {
  const transfers = useTransfers();
  const active = transfers.filter(isActive);
  const current = transfers.find(needsAttention) ?? active[0];
  if (!current) return null;
  const isStuck = needsAttention(current);
  return (
    <section
      aria-label="Copying"
      className="flex flex-none items-center gap-3.5 bg-side px-4 py-2.5 text-white"
    >
      <Icon name={isStuck ? "warning" : "transfers"} size={20} />
      <div className="min-w-0 flex-1">
        <p className="truncate font-medium">
          {isStuck ? "Not Copied: " : "Copying "}
          {nameOf(current.target)}
          {active.length > 1 && ` and ${active.length - 1} more`}
        </p>
        {isStuck ? (
          <p className="text-xs opacity-80">{current.message}</p>
        ) : (
          <ProgressBar value={progressValue(current)} label={nameOf(current.target)} />
        )}
      </div>
      {isStuck && (
        <>
          <Button onClick={() => resume(current.id)}>Try Again</Button>
          <Button onClick={() => cancel(current.id)}>Dismiss</Button>
        </>
      )}
    </section>
  );
};
