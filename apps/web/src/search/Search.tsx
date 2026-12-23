import type { UserResponse } from "@fileso/contracts";
import { useQuery } from "@tanstack/react-query";
import { serverQuery, useDevices } from "@web/api/queries";
import { EntryIcon } from "@web/components/Icon/EntryIcon";
import { Icon } from "@web/components/Icon/Icon";
import { ChipMenu } from "@web/components/Popup/ChipMenu";
import { count, formatShortDay, formatSize } from "@web/files/format";
import { DAYS, FAMILIES, optionNames, pickOption } from "@web/files/options";
import { folderUrl, label, type Place, parent, titleOf } from "@web/files/place";
import type { View } from "@web/files/view";
import path from "@web/routes/path";
import { hideSearch, useSearchShown } from "@web/search/open";
import { type Hit, type Machine, machines, type Results, useSearch } from "@web/search/search";
import { type FC, useDeferredValue, useEffect, useRef, useState } from "react";
import { Link, useMatch } from "react-router-dom";

const PAUSE_MS = 250;
/** More rows only make the list slow. A longer text finds less. */
const SHOWN = 100;

export const Search: FC<{ user: UserResponse | null }> = ({ user }) =>
  useSearchShown() && <SearchDialog isOwner={user !== null} />;

const SearchDialog: FC<{ isOwner: boolean }> = ({ isOwner }) => {
  const dialog = useRef<HTMLDialogElement>(null);
  const folder = useOpenFolder();
  const server = useQuery(serverQuery);
  const devices = useDevices(isOwner);
  const all = machines(server.data?.name ?? "This Server", devices.data ?? []);
  const [typed, setTyped] = useState("");
  const [text, setText] = useState("");
  const [where, setWhere] = useState(0);
  const [filter, setFilter] = useState<Pick<View, "family" | "days">>({ family: "any", days: 0 });

  const places = [
    { name: "Everywhere", machines: all, folder: null },
    ...(folder ? [{ name: titleOf(folder), machines: all, folder }] : []),
    ...all.map((machine) => ({ name: machine.name, machines: [machine], folder: null })),
  ];
  const chosen = places[where] ?? places[0];
  const results = useSearch(
    useDeferredValue(text),
    chosen?.machines ?? all,
    chosen?.folder ?? null,
    filter
  );

  useEffect(() => {
    dialog.current?.showModal();
  }, []);
  useEffect(() => {
    const timer = setTimeout(() => setText(typed), PAUSE_MS);
    return () => clearTimeout(timer);
  }, [typed]);

  return (
    <dialog
      ref={dialog}
      aria-label="Search"
      className="floating mx-auto mt-2 max-h-[calc(100dvh-16px)] w-[calc(100%-16px)] max-w-[760px] flex-col overflow-hidden rounded-3xl p-0 backdrop:bg-black/45 open:flex md:ml-64"
      onClose={hideSearch}
      onPointerDown={(event) => event.target === dialog.current && dialog.current?.close()}
    >
      <label className="flex h-13 flex-none items-center gap-4 border-b border-line px-4.5">
        <Icon name="search" size={20} className="text-ink-soft" />
        <input
          type="text"
          inputMode="search"
          aria-label="Search files and folders"
          placeholder="Search"
          autoComplete="off"
          className="min-w-0 flex-1 bg-transparent text-base outline-none"
          value={typed}
          onChange={(event) => setTyped(event.target.value)}
        />
        <span aria-hidden="true" className="key">
          Esc
        </span>
      </label>
      <div className="flex flex-none flex-wrap gap-2 px-4 pt-3 pb-1">
        <ChipMenu
          label="In"
          options={places.map(({ name }) => name)}
          value={where}
          onChange={setWhere}
        />
        <ChipMenu
          label="Kind"
          options={optionNames(FAMILIES)}
          value={FAMILIES.findIndex(([family]) => family === filter.family)}
          onChange={(index) => setFilter({ ...filter, family: pickOption(FAMILIES, index) })}
        />
        <ChipMenu
          label="Modified"
          options={optionNames(DAYS)}
          value={DAYS.findIndex(([days]) => days === filter.days)}
          onChange={(index) => setFilter({ ...filter, days: pickOption(DAYS, index) })}
        />
      </div>
      <div className="min-h-0 overflow-y-auto px-2.5 pb-3">
        {text.trim().length > 1 ? (
          <Found results={results} />
        ) : (
          <p className="hint px-2.5 pt-3 pb-1">Type at least two letters of a name.</p>
        )}
      </div>
    </dialog>
  );
};

/** The folder behind the search. */
function useOpenFolder(): Place | null {
  const own = useMatch(path.files)?.params;
  const remote = useMatch(path.deviceFiles)?.params;
  const { share, "*": rest = "" } = own ?? remote ?? {};
  return share ? { device: remote?.device ?? null, share, path: rest.replace(/\/+$/, "") } : null;
}

const Found: FC<{ results: Results }> = ({ results }) => {
  const { groups, missing, isSearching, isComplete } = results;
  const isCut = groups.some(({ hits }) => hits.length > SHOWN);
  return (
    <>
      {groups.map(({ machine, hits }) => (
        <section key={machine.id} aria-label={machine.name}>
          <h3 className="px-2.5 pt-3 pb-1 text-xs font-semibold tracking-wider text-ink-soft uppercase">
            {machine.name}
          </h3>
          <ul>
            {hits.slice(0, SHOWN).map((hit) => (
              <HitRow key={`${hit.place.share}/${hit.place.path}`} hit={hit} />
            ))}
          </ul>
        </section>
      ))}
      <p
        role="status"
        className={groups.length > 0 && !isSearching ? "sr-only" : "hint px-2.5 pt-3"}
      >
        {isSearching ? "Searching" : groups.length === 0 ? "Nothing found." : "Search finished"}
      </p>
      {!isSearching && (isCut || !isComplete) && (
        <Remark text="There may be more. Search for a longer name or in one folder." />
      )}
      {missing.length > 0 && <Remark text={missingText(missing)} />}
    </>
  );
};

const HitRow: FC<{ hit: Hit }> = ({ hit: { entry, place } }) => {
  const folder = parent(place) ?? place;
  const isFolder = entry.kind === "folder";
  const size = isFolder
    ? entry.items !== null && count(entry.items, "item")
    : formatSize(entry.size);
  return (
    <li>
      <Link
        to={folderUrl(isFolder ? place : folder)}
        state={isFolder ? undefined : { pick: entry.name }}
        className="flex h-11 items-center gap-3 rounded-xl px-2.5 outline-offset-[-2px] hover:bg-quiet dark:hover:bg-quiet-strong"
        onClick={hideSearch}
      >
        <EntryIcon entry={entry} />
        <span className="max-w-[60%] truncate font-medium">{entry.name}</span>
        <span className="hint min-w-0 flex-1 truncate">{label(folder)}</span>
        <span className="measure hidden flex-none sm:inline">
          {[size, formatShortDay(entry.modifiedAt)].filter(Boolean).join(" · ")}
        </span>
      </Link>
    </li>
  );
};

function missingText(missing: Machine[]): string {
  const names = new Intl.ListFormat("en").format(missing.map(({ name }) => name));
  const isOffline = missing.every((machine) => !machine.online);
  const [verb, owner] = missing.length > 1 ? ["are", "their"] : ["is", "its"];
  return isOffline
    ? `${names} ${verb} offline, so ${owner} folders were not searched.`
    : `${names} could not be searched completely.`;
}

const Remark: FC<{ text: string }> = ({ text }) => (
  <p className="hint mx-2.5 mt-2 flex items-center gap-2.5 rounded-xl bg-quiet px-3 py-2 dark:bg-quiet-strong">
    <Icon name="info" size={16} />
    {text}
  </p>
);
