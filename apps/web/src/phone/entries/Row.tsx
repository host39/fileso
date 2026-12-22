import { LOOKS } from "@web/components/Icon/EntryIcon";
import { Icon } from "@web/components/Icon/Icon";
import { formatMoment, formatSize } from "@web/files/format";
import { kindOf } from "@web/files/kinds";
import { Tile } from "@web/phone/components/Tile";
import type { Found } from "@web/phone/entries/found";
import { type FC, useRef } from "react";

type RowProps = {
  found: Found;
  /** Where it is, for lists from several folders. */
  origin?: string;
  isPicked: boolean;
  onOpen: () => void;
  onPick: () => void;
  /** Takes the place of the box to select it. A long press still does. */
  onDownload?: () => void;
};

const LONG_PRESS_MS = 450;

export const Row: FC<RowProps> = ({ found, origin, isPicked, onOpen, onPick, onDownload }) => {
  const { entry } = found;
  const [icon, color] = LOOKS[kindOf(entry).family];
  const press = usePress(onOpen, onPick);
  const facts = [
    entry.kind === "file" && formatSize(entry.size),
    entry.modifiedAt && formatMoment(entry.modifiedAt),
    origin,
  ];
  return (
    <li className={`list-row ${isPicked ? "bg-accent-faint" : "bg-panel"}`}>
      <button
        type="button"
        className="flex min-w-0 flex-1 items-center gap-3 py-1.5 pl-4 text-left select-none"
        {...press}
      >
        <Tile icon={icon} color={color} />
        <span className="min-w-0">
          <span className="block truncate">{entry.name}</span>
          <span className="hint block truncate text-xs">{facts.filter(Boolean).join(" · ")}</span>
        </span>
      </button>
      {onDownload ? (
        <button
          type="button"
          aria-label={`Download ${entry.name}`}
          className="hint flex w-14 flex-none items-center justify-center self-stretch active:bg-panel-hover"
          onClick={onDownload}
        >
          <Icon name="download" size={18} />
        </button>
      ) : (
        <label className="flex w-14 flex-none items-center justify-center self-stretch">
          <input
            type="checkbox"
            className="round-check"
            aria-label={`Select ${entry.name}`}
            checked={isPicked}
            onChange={onPick}
          />
        </label>
      )}
    </li>
  );
};

/** Tells a tap from a long press. */
function usePress(onTap: () => void, onHold: () => void) {
  const timer = useRef(0);
  const wasHeld = useRef(false);
  const stop = () => clearTimeout(timer.current);
  return {
    onPointerDown: () => {
      wasHeld.current = false;
      timer.current = window.setTimeout(() => {
        wasHeld.current = true;
        onHold();
      }, LONG_PRESS_MS);
    },
    onPointerUp: stop,
    onPointerCancel: stop,
    onPointerLeave: stop,
    onContextMenu: (event: { preventDefault: () => void }) => event.preventDefault(),
    onClick: () => {
      if (!wasHeld.current) onTap();
      wasHeld.current = false;
    },
  };
}
