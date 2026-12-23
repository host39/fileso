import type { FC } from "react";

export const OnlinePill: FC<{ isOnline: boolean }> = ({ isOnline }) => (
  <span className={`pill ${isOnline ? "pill-on" : "bg-panel"}`}>
    {isOnline && <span className="size-1.5 rounded-full bg-online" />}
    {isOnline ? "Online" : "Offline"}
  </span>
);
