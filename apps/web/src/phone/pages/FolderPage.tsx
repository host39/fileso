import type { ConnectionDto, EntryDto } from "@fileso/contracts";
import { useQuery } from "@tanstack/react-query";
import { describe } from "@web/api/client";
import { folderQuery } from "@web/api/queries";
import { AccessPill } from "@web/components/AccessPill";
import { Icon } from "@web/components/Icon/Icon";
import { Info } from "@web/components/Popup/Info";
import { count } from "@web/files/format";
import { child, folderUrl, nameOf, type Place, parent } from "@web/files/place";
import { arrange, PLAIN_VIEW, type Sort, type View } from "@web/files/view";
import { ConnectionMenu } from "@web/phone/components/ConnectionMenu";
import { type Action, Sheet } from "@web/phone/components/Sheet";
import { AddButton } from "@web/phone/components/Tabs";
import { BarButton, TopBar } from "@web/phone/components/TopBar";
import {
  KIND_NAMES,
  type Names,
  useConnections,
  useNames,
  useReadOnly,
} from "@web/phone/connections";
import { Entries } from "@web/phone/entries/Entries";
import { useStorages } from "@web/phone/library";
import paths from "@web/phone/paths";
import { NewFolderDialog } from "@web/routes/files/NewFolderDialog";
import { changeSettings, useSettings } from "@web/state/settings";
import { type FC, useMemo, useState } from "react";
import { Link, Navigate, useNavigate, useParams } from "react-router-dom";

const NOTHING: readonly EntryDto[] = [];

const SORTS: Record<Sort, string> = {
  name: "Name",
  modified: "Date",
  size: "Size",
  kind: "Kind",
};

/** Opens the storage of the phone. */
export const FilesPage: FC = () => {
  const { data: storages } = useStorages();
  const main = storages?.find(({ removable }) => !removable);
  if (!main) return null;
  return <Navigate to={folderUrl({ device: null, share: main.share, path: "" })} replace />;
};

export const FolderPage: FC = () => {
  const { device = null, share = "", "*": path = "" } = useParams();
  const place = { device, share, path };
  return <Folder key={folderUrl(place)} place={place} />;
};

const Folder: FC<{ place: Place }> = ({ place }) => {
  const navigate = useNavigate();
  const { showHidden } = useSettings();
  const names = useNames();
  const storage = names.share(place);
  const isReadOnly = useReadOnly(place);
  const { data: connections } = useConnections();
  const connection = connections?.find(({ id }) => id === place.device);
  const { data: entries = NOTHING, error, isPending } = useQuery(folderQuery(place));
  const [view, setView] = useState<View>(PLAIN_VIEW);
  const [open, setOpen] = useState<"menu" | "sort" | "new folder" | null>(null);

  const found = useMemo(() => {
    const visible = entries.filter((entry) => showHidden || !entry.name.startsWith("."));
    return arrange(visible, view, Date.now()).map((entry) => ({
      entry,
      place: { ...place, path: entry.path },
    }));
  }, [entries, showHidden, view, place]);

  const menu: Action[] = [
    {
      icon: "list",
      title: showHidden ? "Leave Out Hidden Files" : "Show Hidden Files",
      run: () => changeSettings({ showHidden: !showHidden }),
    },
  ];
  const sorts = Object.entries(SORTS).map(([sort, title]): Action => {
    const isChosen = view.sort === sort;
    // Choosing an order again turns it around. Dates and sizes start with the largest.
    const descending = isChosen ? !view.descending : sort === "modified" || sort === "size";
    return {
      icon: isChosen ? "check" : "list",
      title,
      hint: isChosen ? "Choose again to reverse" : undefined,
      run: () => setView({ ...view, sort: sort as Sort, descending }),
    };
  });

  const close = () => setOpen((now) => (now === "new folder" ? now : null));

  return (
    <Entries
      folder={place}
      isReadOnly={isReadOnly}
      found={found}
      present={entries}
      emptyText={
        error ? describe(error) : isPending ? "Opening the folder." : "This folder is empty."
      }
      tools={
        <>
          <button
            type="button"
            className="flex h-12 items-center gap-2 font-medium"
            onClick={() => setOpen("sort")}
          >
            {SORTS[view.sort]}
            <Icon name="down" size={15} className={view.descending ? "" : "rotate-180"} />
          </button>
          {isReadOnly && (
            <span className="flex items-center pl-2">
              <AccessPill access="read_only" />
              <Info text="You can open, download and copy these files, but not change them." />
            </span>
          )}
        </>
      }
      add={!isReadOnly && <AddButton label="New Folder" onClick={() => setOpen("new folder")} />}
      bar={
        <TopBar
          title={place.path ? nameOf(place) : storage}
          subtitle={subtitleOf(place, count(found.length, "item"), names, connection)}
        >
          {place.device === null && (
            <BarButton icon="search" label="Search" onClick={() => navigate(paths.search)} />
          )}
          <BarButton icon="more" label="More Options" onClick={() => setOpen("menu")} />
        </TopBar>
      }
    >
      <Crumbs place={place} storage={storage} />
      {open === "menu" && connection && (
        <ConnectionMenu connection={connection} actions={menu} onClose={close} />
      )}
      {open === "menu" && !connection && (
        <Sheet label="More Options" actions={menu} onClose={close} />
      )}
      {open === "sort" && <Sheet label="Sort" actions={sorts} onClose={close} />}
      {open === "new folder" && (
        <NewFolderDialog
          folder={place}
          onClose={() => setOpen(null)}
          onCreated={(name) => navigate(folderUrl(child(place, name)))}
        />
      )}
    </Entries>
  );
};

/** How much a folder holds, and on another device where it is. */
function subtitleOf(place: Place, items: string, names: Names, connection?: ConnectionDto): string {
  if (place.device === null) return items;
  const isFileso = connection?.kind === "fileso" || !connection;
  if (isFileso || place.path) return `${items} · ${names.device(place.device)}`;
  return `${KIND_NAMES[connection.kind]} · ${connection.address}`;
}

/** Goes to any folder above this one. */
const Crumbs: FC<{ place: Place; storage: string }> = ({ place, storage }) => {
  const trail: Place[] = [];
  for (let at: Place | null = place; at; at = parent(at)) trail.unshift(at);
  return (
    <nav
      aria-label="Folder"
      className="flex h-9 flex-none items-center gap-1.5 overflow-x-auto px-4 whitespace-nowrap"
    >
      {trail.map((at, index) => (
        <span key={at.path} className="flex items-center gap-1.5">
          {index > 0 && <Icon name="forward" size={13} className="text-ink-soft" />}
          {at === place ? (
            <b className="font-medium" aria-current="page">
              {at.path ? nameOf(at) : storage}
            </b>
          ) : (
            <Link to={folderUrl(at)} className="hint py-2">
              {at.path ? nameOf(at) : storage}
            </Link>
          )}
        </span>
      ))}
    </nav>
  );
};
