import type { FC } from "react";

type ProgressBarProps = {
  /** 0 to 1, or `null` while nobody knows. */
  value: number | null;
  label: string;
  isStuck?: boolean;
};

export const ProgressBar: FC<ProgressBarProps> = ({ value, label, isStuck }) => (
  <div
    role="progressbar"
    aria-label={label}
    aria-valuemin={0}
    aria-valuemax={100}
    aria-valuenow={value === null ? undefined : Math.round(value * 100)}
    className="h-1 overflow-hidden rounded-full bg-quiet-strong"
  >
    <div
      className={`h-full rounded-full ${isStuck ? "bg-problem" : "bg-accent"} ${value === null ? "w-full animate-pulse" : ""}`}
      style={value === null ? undefined : { width: `${value * 100}%` }}
    />
  </div>
);
