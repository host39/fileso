import type { EntryDto } from "@fileso/contracts";
import { fetchLink } from "@web/api/routes/files";
import { EntryIcon } from "@web/components/Icon/EntryIcon";
import { Icon } from "@web/components/Icon/Icon";
import { Menu, type MenuItem } from "@web/components/Popup/Menu";
import { Preview } from "@web/components/Preview";
import { count, formatShortDay, formatSize } from "@web/files/format";
import { child, folderUrl, type Place } from "@web/files/place";
import type { Sort, View } from "@web/files/view";
import { useSettings } from "@web/state/settings";
import { type FC, type MouseEvent, type ReactNode, useEffect, useRef, useState } from "react";
import { Link } from "react-router-dom";

type EntryListProps = {
  folder: Place;
  entries: EntryDto[];
  picked: ReadonlySet<string>;
  order: View;
  onOrder: (order: View) => void;
  onPick: (names: ReadonlySet<string>) => void;
  onOpen: (entry: EntryDto) => void;
  /** What can be done with one entry. */
  menuFor: (entry: EntryDto) => MenuItem[];
};

/** Rows are added while scrolling, so a folder with 100,000 files opens as fast as a small one. */
const STEP = 300;

export const EntryList: FC<EntryListProps> = (props) => {
  const { folder, entries, picked, order, onOrder, onPick, onOpen, menuFor } = props;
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

  const cells: Cell[] = visible.map((entry) => ({
    entry,
    place: child(folder, entry.name),
    isPicked: picked.has(entry.name),
    toggle: () => toggle(entry.name),
    menu: () => menuFor(entry),
    mouse: {
      onClick: (event: MouseEvent) => {
        if (!(event.target as HTMLElement).closest("a, input, button")) pick(event, entry.name);
      },
      onDoubleClick: (event: MouseEvent) => {
        if (!(event.target as HTMLElement).closest("input, button")) onOpen(entry);
      },
    },
  }));

  return (
    <>
      {view === "list" ? (
        <Table cells={cells} order={order} onOrder={onOrder} />
      ) : (
        <Grid cells={cells} />
      )}
      <div ref={end} />
    </>
  );
};

type Cell = {
  entry: EntryDto;
  place: Place;
  isPicked: boolean;
  toggle: () => void;
  menu: () => MenuItem[];
  mouse: {
    onClick: (event: MouseEvent) => void;
    onDoubleClick: (event: MouseEvent) => void;
  };
};

function amount({ kind, items, size }: EntryDto): string {
  if (kind === "folder") return items === null ? "" : count(items, "item");
  return kind === "file" ? formatSize(size) : "";
}

const COLUMNS: [Sort, string, string][] = [
  ["name", "Name", ""],
  ["modified", "Modified", "hidden sm:table-cell"],
  ["size", "Size", ""],
];

const Table: FC<{ cells: Cell[] } & Pick<EntryListProps, "order" | "onOrder">> = (props) => {
  const { cells, order, onOrder } = props;
  return (
    <table className="w-full border-separate border-spacing-0 select-none">
      <thead className="sticky top-0 z-[1] bg-panel">
        <tr>
          <th className="h-10 w-14 border-b border-line">
            <span className="sr-only">Select</span>
          </th>
          {COLUMNS.map(([sort, title, className]) => {
            const isSorted = order.sort === sort;
            const direction = order.descending ? "descending" : "ascending";
            return (
              <th
                key={sort}
                aria-sort={isSorted ? direction : undefined}
                className={`border-b border-line text-left ${className}`}
              >
                <button
                  type="button"
                  className="-mx-2 inline-flex items-center gap-1 rounded-full px-2 py-1 text-[13px] font-medium text-ink-soft hover:text-ink"
                  onClick={() =>
                    onOrder({ ...order, sort, descending: isSorted && !order.descending })
                  }
                >
                  {title}
                  {isSorted && (
                    <Icon name="down" size={13} className={order.descending ? "" : "rotate-180"} />
                  )}
                </button>
              </th>
            );
          })}
          <th className="w-14 border-b border-line">
            <span className="sr-only">Actions</span>
          </th>
        </tr>
      </thead>
      <tbody>
        {cells.map((cell) => (
          <tr
            key={cell.entry.name}
            aria-selected={cell.isPicked}
            className="hover:bg-quiet aria-selected:bg-accent-soft [&>td]:h-(--row) [&>td]:border-b [&>td]:border-line"
            {...cell.mouse}
          >
            <td className="pr-4 pl-6">
              <Tick {...cell} />
            </td>
            <td className="w-full max-w-0 pr-4">
              <span className="flex items-center gap-3">
                <EntryIcon entry={cell.entry} />
                <Name {...cell} />
              </span>
            </td>
            <td className="hint hidden pr-10 whitespace-nowrap sm:table-cell">
              {formatShortDay(cell.entry.modifiedAt)}
            </td>
            <td className="measure pr-6 whitespace-nowrap">{amount(cell.entry)}</td>
            <td>
              <EntryMenu {...cell} />
            </td>
          </tr>
        ))}
      </tbody>
    </table>
  );
};

const Grid: FC<{ cells: Cell[] }> = ({ cells }) => {
  const folders = cells.filter(({ entry }) => entry.kind === "folder");
  const files = cells.filter(({ entry }) => entry.kind !== "folder");
  return (
    <div className="px-6 pb-28 select-none">
      <Group title="Folders" cells={folders}>
        {(cell) => (
          <Card key={cell.entry.name} cell={cell} className="flex h-13 items-center gap-3 pl-4">
            <PickIcon {...cell} />
            <span className="min-w-0 flex-1 leading-tight">
              <Name {...cell} />
              <span className="hint block text-xs">{amount(cell.entry)}</span>
            </span>
            <EntryMenu {...cell} />
          </Card>
        )}
      </Group>
      <Group title="Files" cells={files}>
        {(cell) => (
          <Card key={cell.entry.name} cell={cell} className="px-2 pb-2">
            <span className="flex h-12 items-center gap-2.5 pl-1.5">
              <PickIcon {...cell} />
              <span className="min-w-0 flex-1">
                <Name {...cell} />
              </span>
              <EntryMenu {...cell} />
            </span>
            <Preview entry={cell.entry} place={cell.place} link={fetchLink} className="h-32" />
            <p className="hint px-1 pt-2 text-[13px]">
              {[amount(cell.entry), formatShortDay(cell.entry.modifiedAt)]
                .filter(Boolean)
                .join(" · ")}
            </p>
          </Card>
        )}
      </Group>
    </div>
  );
};

type GroupProps = { title: string; cells: Cell[]; children: (cell: Cell) => ReactNode };

const Group: FC<GroupProps> = ({ title, cells, children }) =>
  cells.length > 0 && (
    <section aria-label={title}>
      <h2 className="pt-4 pb-2.5 font-semibold">{title}</h2>
      <ul className="grid grid-cols-[repeat(auto-fill,minmax(230px,1fr))] gap-3.5">
        {cells.map(children)}
      </ul>
    </section>
  );

const Card: FC<{ cell: Cell; className: string; children: ReactNode }> = (props) => {
  const { cell, className, children } = props;
  return (
    <li
      className={`group card ${cell.isPicked ? "border-accent bg-accent-soft" : "hover:bg-quiet-strong"} ${className}`}
      {...cell.mouse}
    >
      {children}
    </li>
  );
};

/** The icon of an entry, which turns into its checkbox under the mouse or the focus. */
const PickIcon: FC<Cell> = (cell) => (
  <span className="relative flex size-5 flex-none items-center justify-center">
    <span
      className={
        cell.isPicked
          ? "opacity-0"
          : "group-focus-within:opacity-0 group-hover:opacity-0 pointer-coarse:opacity-0"
      }
    >
      <EntryIcon entry={cell.entry} />
    </span>
    <span
      className={`absolute ${cell.isPicked ? "" : "opacity-0 group-focus-within:opacity-100 group-hover:opacity-100 pointer-coarse:opacity-100"}`}
    >
      <Tick {...cell} />
    </span>
  </span>
);

const Tick: FC<Cell> = ({ entry, isPicked, toggle }) => (
  <input
    type="checkbox"
    aria-label={`Select ${entry.name}`}
    className="block size-4"
    checked={isPicked}
    onChange={toggle}
  />
);

const EntryMenu: FC<Cell> = ({ entry, menu }) => (
  <Menu label={`Actions for ${entry.name}`} className="btn-icon size-9" items={menu()}>
    <Icon name="more" />
  </Menu>
);

const Name: FC<Cell> = ({ entry, place }) =>
  entry.kind === "folder" ? (
    <Link
      to={folderUrl(place)}
      title={entry.name}
      className="block truncate font-medium hover:underline"
      draggable={false}
    >
      {entry.name}
    </Link>
  ) : (
    <span title={entry.name} className="block truncate font-medium">
      {entry.name}
    </span>
  );
