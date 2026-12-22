import type { EntryDto } from "@fileso/contracts";
import { describe } from "@web/api/client";
import { ConfirmDialog } from "@web/components/Dialog/ConfirmDialog";
import { count, formatSize } from "@web/files/format";
import { kindOf } from "@web/files/kinds";
import { folderUrl, type Place, parent } from "@web/files/place";
import { openWith, shareWith } from "@web/phone/bridge";
import { DetailsDialog } from "@web/phone/components/DetailsDialog";
import { PasteBar } from "@web/phone/components/PasteBar";
import { RenameDialog } from "@web/phone/components/RenameDialog";
import { type Action, Sheet } from "@web/phone/components/Sheet";
import { BarButton, TopBar } from "@web/phone/components/TopBar";
import { Viewer } from "@web/phone/components/Viewer";
import { deleteAll, type Found, keyOf, sizeOf } from "@web/phone/entries/found";
import { Row } from "@web/phone/entries/Row";
import { holdAll } from "@web/phone/held";
import { useStorageName } from "@web/phone/library";
import { notify } from "@web/state/notices";
import { type FC, type ReactNode, useEffect, useRef, useState } from "react";
import { useNavigate, useSearchParams } from "react-router-dom";

type EntriesProps = {
  /** The bar at the top while nothing is selected. */
  bar: ReactNode;
  /** Between the bar and the list. */
  children?: ReactNode;
  found: readonly Found[];
  /** Said when `found` is empty. */
  emptyText: string;
  /** The folder on the screen. `null` for a list from several folders. */
  folder: Place | null;
  present?: readonly EntryDto[];
  /** Loads more of a long list. */
  onEnd?: () => void;
};

type Open = "menu" | "delete" | "rename" | "details" | null;

const attempt = (work: Promise<void>) =>
  work.catch((error: unknown) => notify("warning", "That Did Not Work", describe(error)));

/** A list of files to open, select and change. */
export const Entries: FC<EntriesProps> = (props) => {
  const { bar, children, found, emptyText, folder, present = [], onEnd } = props;
  const navigate = useNavigate();
  const storageName = useStorageName();
  const [picked, setPicked] = useState<ReadonlySet<string>>(new Set());
  const [open, setOpen] = useState<Open>(null);
  const [query, setQuery] = useSearchParams();
  const selected = found.filter(({ place }) => picked.has(keyOf(place)));
  const viewed = found.find(({ place }) => keyOf(place) === query.get("view"));
  const [only] = selected.length === 1 ? selected : [];
  const clear = () => setPicked(new Set());

  const toggle = (key: string) =>
    setPicked((before) => {
      const after = new Set(before);
      if (!after.delete(key)) after.add(key);
      return after;
    });

  // The viewer has its own place in the history, so the back button of the phone closes it.
  const view = ({ place }: Found, replace: boolean) =>
    setQuery(
      (before) => {
        before.set("view", keyOf(place));
        return before;
      },
      { replace }
    );

  const openEntry = (one: Found) => {
    if (one.entry.kind === "folder") navigate(folderUrl(one.place));
    else if (kindOf(one.entry).opens) view(one, false);
    else void attempt(openWith(one.place));
  };

  const holdSelected = (moves: boolean) => {
    holdAll(selected, moves);
    clear();
  };

  const files = selected.filter(({ entry }) => entry.kind === "file");
  const home = only && parent(only.place);
  const actions: Action[] = [
    { icon: "move", title: "Move", run: () => holdSelected(true) },
    { icon: "edit", title: "Rename", isDisabled: !only, run: () => setOpen("rename") },
    {
      icon: "open",
      title: "Open With",
      isDisabled: only?.entry.kind !== "file",
      run: () => only && attempt(openWith(only.place)),
    },
    ...(folder || !home
      ? []
      : [
          {
            icon: "folder",
            title: "Show in Folder",
            run: () => navigate(folderUrl(home)),
          } as const,
        ]),
    { icon: "info", title: "Details", isDisabled: !only, run: () => setOpen("details") },
    {
      icon: "check",
      title: "Select All",
      run: () => setPicked(new Set(found.map(({ place }) => keyOf(place)))),
    },
  ];

  return (
    <div className="flex h-full flex-col">
      {selected.length > 0 ? (
        <TopBar
          className="border-transparent bg-accent-soft"
          title={`${selected.length} Selected`}
          subtitle={files.length > 0 ? formatSize(sizeOf(files)) : undefined}
          start={<BarButton icon="close" label="Clear Selection" onClick={clear} />}
        >
          <BarButton icon="copy" label="Copy" onClick={() => holdSelected(false)} />
          <BarButton
            icon="share"
            label="Share"
            disabled={files.length < selected.length}
            onClick={() => attempt(shareWith(files.map(({ place }) => place)))}
          />
          <BarButton icon="delete" label="Delete" onClick={() => setOpen("delete")} />
          <BarButton icon="more" label="More Options" onClick={() => setOpen("menu")} />
        </TopBar>
      ) : (
        bar
      )}
      {children}
      {found.length > 0 ? (
        <LongList onEnd={onEnd}>
          {found.map((one) => (
            <Row
              key={keyOf(one.place)}
              found={one}
              origin={folder ? undefined : originOf(one.place, storageName)}
              isPicked={picked.has(keyOf(one.place))}
              onPick={() => toggle(keyOf(one.place))}
              onOpen={() => (selected.length > 0 ? toggle(keyOf(one.place)) : openEntry(one))}
            />
          ))}
        </LongList>
      ) : (
        <p className="hint flex-1 p-10 text-center">{emptyText}</p>
      )}
      <PasteBar folder={folder} present={present} />

      {viewed && (
        <Viewer
          key={keyOf(viewed.place)}
          found={viewed}
          all={found}
          onShow={(next) => view(next, true)}
        />
      )}
      {open === "menu" && (
        <Sheet label="More Options" actions={actions} onClose={() => closeMenu(setOpen)} />
      )}
      {open === "rename" && only && (
        <RenameDialog place={only.place} onClose={() => setOpen(null)} />
      )}
      {open === "details" && only && <DetailsDialog found={only} onClose={() => setOpen(null)} />}
      {open === "delete" && (
        <ConfirmDialog
          title={`Delete ${count(selected.length, "Item")}`}
          action="Delete"
          onClose={() => setOpen(null)}
          onConfirm={async () => {
            await deleteAll(selected);
            clear();
          }}
        >
          <p>
            {only ? <b className="font-semibold wrap-anywhere">{only.entry.name}</b> : "They"} will
            be deleted for good
            {files.length < selected.length && ", with everything in the folders"}. There is no
            trash to get anything back from.
          </p>
        </ConfirmDialog>
      )}
    </div>
  );
};

/** The menu closes before its action runs, and the action may have opened something else. */
function closeMenu(setOpen: (change: (open: Open) => Open) => void): void {
  setOpen((open) => (open === "menu" ? null : open));
}

function originOf(place: Place, storageName: (share: string) => string): string {
  return parent(place)?.path || storageName(place.share);
}

const STEP = 200;

/** Shows the start of a long list, and more of it when someone gets to the end. */
const LongList: FC<{ children: ReactNode[]; onEnd?: () => void }> = ({ children, onEnd }) => {
  const [shown, setShown] = useState(STEP);
  const end = useRef<HTMLLIElement>(null);
  const reach = useRef(() => {});
  reach.current = () => {
    if (shown < children.length) setShown(shown + STEP);
    else onEnd?.();
  };

  useEffect(() => {
    const observer = new IntersectionObserver(([mark]) => mark?.isIntersecting && reach.current(), {
      rootMargin: "800px",
    });
    if (end.current) observer.observe(end.current);
    return () => observer.disconnect();
  }, []);

  return (
    <ul className="min-h-0 flex-1 overflow-y-auto">
      {children.slice(0, shown)}
      <li ref={end} className="h-px" />
    </ul>
  );
};
