import { directLink } from "@web/api/routes/files";
import { IconButton } from "@web/components/Button/IconButton";
import { EntryIcon, LOOKS } from "@web/components/Icon/EntryIcon";
import { Preview } from "@web/components/Preview";
import { count, formatShortDay, formatSize } from "@web/files/format";
import { kindOf } from "@web/files/kinds";
import { Tile } from "@web/phone/components/Tile";
import type { Found } from "@web/phone/entries/found";
import { type FC, useRef } from "react";

type RowProps = {
  found: Found;
  /** Where it is, for lists from several folders. */
  origin?: string;
  /** Whether a tap selects. */
  isSelecting: boolean;
  isPicked: boolean;
  onOpen: () => void;
  onPick: () => void;
  onMenu: () => void;
};

const LONG_PRESS_MS = 450;

function sizeText({ kind, items, size }: Found["entry"]): string {
  if (kind === "file") return formatSize(size);
  return items === null ? "" : count(items, "item");
}

export const Row: FC<RowProps> = (props) => {
  const { found, origin, isSelecting, isPicked, onOpen, onPick } = props;
  const { entry } = found;
  const [icon, color] = LOOKS[kindOf(entry).family];
  const press = usePress(onOpen, onPick);
  const facts = [sizeText(entry), formatShortDay(entry.modifiedAt), origin];
  return (
    <li className={`flex items-center ${isPicked ? "bg-accent-soft" : ""}`}>
      {isSelecting && <Tick {...props} />}
      <button
        type="button"
        className={`flex min-h-15 min-w-0 flex-1 items-center gap-3.5 py-1.5 text-left outline-offset-[-3px] select-none ${isSelecting ? "pr-4" : "pl-4"}`}
        {...press}
      >
        <Tile icon={icon} color={color} />
        <span className="min-w-0">
          <span className="block truncate text-[15px]/5">{entry.name}</span>
          <span className="hint block truncate text-[13px]/5">
            {facts.filter(Boolean).join(" · ")}
          </span>
        </span>
      </button>
      {!isSelecting && <MenuButton {...props} />}
    </li>
  );
};

/** The same as a card with a picture. */
export const GridCell: FC<RowProps> = (props) => {
  const { found, origin, isSelecting, isPicked, onOpen, onPick } = props;
  const { entry, place } = found;
  const press = usePress(onOpen, onPick);
  return (
    <li
      className={`flex min-w-0 flex-col overflow-hidden rounded-2xl ${isPicked ? "bg-accent-soft ring-2 ring-accent" : "bg-panel"}`}
    >
      <button
        type="button"
        aria-label={entry.name}
        className="block w-full outline-offset-[-3px] select-none"
        {...press}
      >
        <Preview
          entry={entry}
          place={place}
          // A picture from another device would have to come here whole.
          link={place.device === null ? localLink : undefined}
          className="h-26 rounded-none bg-quiet"
        />
      </button>
      <div className="flex h-12 items-center">
        {isSelecting ? (
          <Tick {...props} />
        ) : (
          <span className="pr-2.5 pl-3">
            <EntryIcon entry={entry} size={17} />
          </span>
        )}
        <span aria-hidden="true" className={`min-w-0 flex-1 ${isSelecting ? "pr-3" : ""}`}>
          <span className="block truncate text-[13px]/4.5 font-medium">{entry.name}</span>
          <span className="hint block truncate text-xs">{origin ?? sizeText(entry)}</span>
        </span>
        {!isSelecting && <MenuButton {...props} />}
      </div>
    </li>
  );
};

const localLink = async (place: Found["place"]) => directLink(place);

const Tick: FC<RowProps> = ({ found, isPicked, onPick }) => (
  <label className="flex w-13 flex-none items-center justify-center self-stretch">
    <input
      type="checkbox"
      className="round-check"
      aria-label={`Select ${found.entry.name}`}
      checked={isPicked}
      onChange={onPick}
    />
  </label>
);

const MenuButton: FC<RowProps> = ({ found, onMenu }) => (
  <IconButton
    icon="more"
    label={`Actions for ${found.entry.name}`}
    className="size-11"
    onClick={onMenu}
  />
);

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
