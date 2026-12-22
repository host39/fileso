import type { FC } from "react";

export const OnlinePill: FC<{ isOnline: boolean }> = ({ isOnline }) => (
  <span className={`pill ${isOnline ? "bg-accent-soft text-accent-ink" : "hint bg-panel-hover"}`}>
    {isOnline && <span className="size-1.5 rounded-full bg-accent" />}
    {isOnline ? "Online" : "Offline"}
  </span>
);
