import { Icon } from "@web/components/Icon/Icon";
import { nameOf, parent } from "@web/files/place";
import { useNames } from "@web/phone/connections";
import paths from "@web/phone/paths";
import {
  isActive,
  needsAttention,
  progressValue,
  useArrivals,
  useTransfers,
  verbOf,
} from "@web/phone/transfers";
import type { FC } from "react";
import { Link, useLocation } from "react-router-dom";

/** The transfer that is running, or the first one that is stuck. Leads to all of them. */
export const TransferStrip: FC = () => {
  const transfers = useTransfers();
  const names = useNames();
  const { pathname } = useLocation();
  useArrivals(transfers);
  const active = transfers.filter(isActive);
  const current =
    transfers.find(needsAttention) ?? active.find(({ state }) => state === "running") ?? active[0];
  if (!current || pathname === paths.transfers) return null;
  const isStuck = needsAttention(current);
  const value = progressValue(current);
  const others = active.length - (isStuck ? 0 : 1);
  return (
    <Link
      to={paths.transfers}
      aria-label="Transfers"
      className="flex flex-none items-center gap-3.5 bg-side px-4 py-2.5 text-white"
    >
      <Icon
        name={isStuck ? "warning" : "transfers"}
        size={20}
        className={isStuck ? "text-[#f0c987]" : "text-[#74d3c6]"}
      />
      <span className="min-w-0 flex-1">
        <span className="flex justify-between gap-3">
          <span className="truncate font-medium">
            {isStuck ? "Stopped: " : `${verbOf(current)} `}
            {nameOf(current.target)}
          </span>
          {value !== null && <span className="font-mono">{Math.floor(value * 100)}%</span>}
        </span>
        <span className="block truncate text-xs text-[#a3afb6]">
          {isStuck
            ? current.message
            : `To ${names.route(parent(current.target) ?? current.target)}`}
          {others > 0 && `, and ${others} more`}
        </span>
        {!isStuck && (
          <span className="mt-1 block h-1.5 overflow-hidden rounded-full bg-side-on">
            <span
              className={`block h-full bg-[#74d3c6] ${value === null ? "animate-pulse" : ""}`}
              style={{ width: `${(value ?? 1) * 100}%` }}
            />
          </span>
        )}
      </span>
    </Link>
  );
};
