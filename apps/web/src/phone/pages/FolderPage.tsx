import type { EntryDto } from "@fileso/contracts";
import { useQuery } from "@tanstack/react-query";
import { describe } from "@web/api/client";
import { folderQuery } from "@web/api/queries";
import { count } from "@web/files/format";
import { child, folderUrl, nameOf, type Place, parent } from "@web/files/place";
import { arrange, PLAIN_VIEW, type Sort, type View } from "@web/files/view";
import { type Action, Sheet } from "@web/phone/components/Sheet";
import { BarButton, TopBar } from "@web/phone/components/TopBar";
import { Entries } from "@web/phone/entries/Entries";
import { useStorageName } from "@web/phone/library";
import paths from "@web/phone/paths";
import { NewFolderDialog } from "@web/routes/files/NewFolderDialog";
import { changeSettings, useSettings } from "@web/state/settings";
import { type FC, useMemo, useState } from "react";
import { Link, useNavigate, useParams } from "react-router-dom";

const NOTHING: readonly EntryDto[] = [];

const SORTS: Record<Sort, string> = {
  name: "Name",
  modified: "Date",
  size: "Size",
  kind: "Kind",
};

export const FolderPage: FC = () => {
  const { share = "", "*": path = "" } = useParams();
  const place = { device: null, share, path };
  return <Folder key={folderUrl(place)} place={place} />;
};

const Folder: FC<{ place: Place }> = ({ place }) => {
  const navigate = useNavigate();
  const { showHidden } = useSettings();
  const storage = useStorageName()(place.share);
  const { data: entries = NOTHING, error, isPending } = useQuery(folderQuery(place));
  const [view, setView] = useState<View>(PLAIN_VIEW);
  const [open, setOpen] = useState<"menu" | "sort" | "new folder" | null>(null);

  const found = useMemo(() => {
    const visible = entries.filter((entry) => showHidden || !entry.name.startsWith("."));
    return arrange(visible, view, Date.now()).map((entry) => ({
      entry,
      place: { device: null, share: place.share, path: entry.path },
    }));
  }, [entries, showHidden, view, place.share]);

  const menu: Action[] = [
    { icon: "newFolder", title: "New Folder", run: () => setOpen("new folder") },
    {
      icon: "details",
      title: showHidden ? "Leave Out Hidden Files" : "Show Hidden Files",
      run: () => changeSettings({ showHidden: !showHidden }),
    },
  ];
  const sorts = Object.entries(SORTS).map(([sort, title]): Action => {
    const isChosen = view.sort === sort;
    // Choosing an order again turns it around. Dates and sizes start with the largest.
    const descending = isChosen ? !view.descending : sort === "modified" || sort === "size";
    return {
      icon: isChosen ? "check" : "details",
      title,
      hint: isChosen ? "Choose again to reverse" : undefined,
      run: () => setView({ ...view, sort: sort as Sort, descending }),
    };
  });

  const close = () => setOpen((now) => (now === "new folder" ? now : null));

  return (
    <Entries
      folder={place}
      found={found}
      present={entries}
      emptyText={
        error ? describe(error) : isPending ? "Opening the folder." : "This folder is empty."
      }
      bar={
        <TopBar title={place.path ? nameOf(place) : storage}>
          <BarButton icon="search" label="Search" onClick={() => navigate(paths.search)} />
          <BarButton icon="more" label="More Options" onClick={() => setOpen("menu")} />
        </TopBar>
      }
    >
      <Crumbs place={place} storage={storage} />
      <div className="hint flex h-10 flex-none items-center justify-between px-4">
        <span>{count(found.length, "item")}</span>
        <button type="button" className="h-10 font-medium text-ink" onClick={() => setOpen("sort")}>
          Sort: {SORTS[view.sort]}
        </button>
      </div>
      {open === "menu" && <Sheet label="More Options" actions={menu} onClose={close} />}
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

/** Goes to any folder above this one. */
const Crumbs: FC<{ place: Place; storage: string }> = ({ place, storage }) => {
  const trail: Place[] = [];
  for (let at: Place | null = place; at; at = parent(at)) trail.unshift(at);
  return (
    <nav
      aria-label="Folder"
      className="flex h-10 flex-none items-center gap-1.5 overflow-x-auto border-b border-line bg-panel px-4 whitespace-nowrap"
    >
      {trail.map((at, index) => (
        <span key={at.path} className="flex items-center gap-1.5">
          {index > 0 && <span className="hint">›</span>}
          {at === place ? (
            <b className="font-semibold" aria-current="page">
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
