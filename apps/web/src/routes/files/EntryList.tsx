import type { EntryDto } from "@fileso/contracts";
import { EntryIcon } from "@web/components/Icon/EntryIcon";
import { formatDay, formatSize } from "@web/files/format";
import { kindOf } from "@web/files/kinds";
import { child, folderUrl, type Place } from "@web/files/place";
import { useSettings } from "@web/state/settings";
import { type FC, type MouseEvent, useEffect, useRef, useState } from "react";
import { Link } from "react-router-dom";

type EntryListProps = {
  folder: Place;
  entries: EntryDto[];
  picked: ReadonlySet<string>;
  onPick: (names: ReadonlySet<string>) => void;
  onOpen: (entry: EntryDto) => void;
};

/** Rows are added while scrolling, so a folder with 100,000 files opens as fast as a small one. */
const STEP = 300;

export const EntryList: FC<EntryListProps> = (props) => {
  const { folder, entries, picked, onPick, onOpen } = props;
  const { view } = useSettings();
  const [limit, setLimit] = useState(STEP);
  const end = useRef<HTMLDivElement>(null);
  const anchor = useRef<string | null>(null);
  const visible = entries.slice(0, limit);
  const hasMore = entries.length > limit;

  useEffect(() => {
    if (!hasMore || !end.current) return;
    const observer = new IntersectionObserver(
      ([mark]) => mark?.isIntersecting && setLimit((current) => current + STEP),
      { rootMargin: "800px" }
    );
    observer.observe(end.current);
    return () => observer.disconnect();
  }, [hasMore]);

  const toggle = (name: string) => {
    const next = new Set(picked);
    if (!next.delete(name)) next.add(name);
    anchor.current = name;
    onPick(next);
  };

  const pick = (event: MouseEvent, name: string) => {
    if (event.ctrlKey || event.metaKey) return toggle(name);
    const from = entries.findIndex((entry) => entry.name === anchor.current);
    if (event.shiftKey && from >= 0) {
      const to = entries.findIndex((entry) => entry.name === name);
      const range = entries.slice(Math.min(from, to), Math.max(from, to) + 1);
      return onPick(new Set(range.map((entry) => entry.name)));
    }
    anchor.current = name;
    onPick(new Set([name]));
  };

  const cells = visible.map((entry) => ({
    entry,
    isPicked: picked.has(entry.name),
    toggle: () => toggle(entry.name),
    url: entry.kind === "folder" ? folderUrl(child(folder, entry.name)) : null,
    mouse: {
      onClick: (event: MouseEvent) => {
        if (!(event.target as HTMLElement).closest("a, input")) pick(event, entry.name);
      },
      onDoubleClick: () => onOpen(entry),
    },
  }));

  return (
    <>
      {view === "details" ? <Table cells={cells} /> : <Grid cells={cells} />}
      <div ref={end} />
    </>
  );
};

type Cell = {
  entry: EntryDto;
  isPicked: boolean;
  toggle: () => void;
  /** Where a folder leads. */
  url: string | null;
  mouse: { onClick: (event: MouseEvent) => void; onDoubleClick: () => void };
};

const Table: FC<{ cells: Cell[] }> = ({ cells }) => (
  <table className="w-full border-collapse select-none">
    <thead className="sticky top-0 z-[1]">
      <tr>
        <th className="cell-head w-7 pr-0">
          <span className="sr-only">Select</span>
        </th>
        <th className="cell-head">Name</th>
        <th className="cell-head">Size</th>
        <th className="cell-head hidden sm:table-cell">Modified</th>
        <th className="cell-head hidden lg:table-cell">Kind</th>
      </tr>
    </thead>
    <tbody>
      {cells.map(({ entry, isPicked, toggle, url, mouse }) => (
        <tr
          key={entry.name}
          aria-selected={isPicked}
          className="hover:bg-panel-soft aria-selected:bg-accent-soft"
          {...mouse}
        >
          <td className="cell pr-0">
            <Tick entry={entry} isPicked={isPicked} toggle={toggle} />
          </td>
          <td className="cell w-full max-w-0">
            <span className="flex items-center gap-2">
              <EntryIcon entry={entry} />
              <Name entry={entry} url={url} />
            </span>
          </td>
          <td className="cell hint font-mono text-xs whitespace-nowrap">
            {entry.kind === "file" && formatSize(entry.size)}
          </td>
          <td className="cell hint hidden whitespace-nowrap sm:table-cell">
            {formatDay(entry.modifiedAt)}
          </td>
          <td className="cell hint hidden whitespace-nowrap lg:table-cell">{kindOf(entry).name}</td>
        </tr>
      ))}
    </tbody>
  </table>
);

const Grid: FC<{ cells: Cell[] }> = ({ cells }) => (
  <ul className="grid grid-cols-[repeat(auto-fill,minmax(132px,1fr))] gap-2 p-3 select-none">
    {cells.map(({ entry, isPicked, toggle, url, mouse }) => (
      <li
        key={entry.name}
        className={`relative flex flex-col items-center gap-2 rounded-lg border p-3 pt-5 text-center ${isPicked ? "border-accent bg-accent-soft" : "border-transparent hover:bg-panel-hover"}`}
        {...mouse}
      >
        <span className="absolute top-2 left-2">
          <Tick entry={entry} isPicked={isPicked} toggle={toggle} />
        </span>
        <EntryIcon entry={entry} size={44} />
        <span className="flex w-full justify-center">
          <Name entry={entry} url={url} />
        </span>
      </li>
    ))}
  </ul>
);

const Tick: FC<Pick<Cell, "entry" | "isPicked" | "toggle">> = ({ entry, isPicked, toggle }) => (
  <input
    type="checkbox"
    aria-label={`Select ${entry.name}`}
    className="block size-3.5"
    checked={isPicked}
    onChange={toggle}
  />
);

const Name: FC<Pick<Cell, "entry" | "url">> = ({ entry, url }) =>
  url ? (
    <Link
      to={url}
      title={entry.name}
      className="truncate font-medium hover:underline"
      draggable={false}
    >
      {entry.name}
    </Link>
  ) : (
    <span title={entry.name} className="truncate">
      {entry.name}
    </span>
  );
