import type { EntryDto } from "@fileso/contracts";
import { IconButton } from "@web/components/Button/IconButton";
import { LOOKS } from "@web/components/Icon/EntryIcon";
import { formatSize } from "@web/files/format";
import { kindOf } from "@web/files/kinds";
import { folderUrl, type Place, parent } from "@web/files/place";
import { attempt } from "@web/phone/attempt";
import { openWith, shareWith } from "@web/phone/bridge";
import { DetailsDialog } from "@web/phone/components/DetailsDialog";
import { PasteBar } from "@web/phone/components/PasteBar";
import { type Action, Sheet } from "@web/phone/components/Sheet";
import { Tile } from "@web/phone/components/Tile";
import { BarButton, TopBar } from "@web/phone/components/TopBar";
import { Viewer } from "@web/phone/components/Viewer";
import { useNames } from "@web/phone/connections";
import { deleteAll, type Found, keyOf, refreshFiles, sizeOf } from "@web/phone/entries/found";
import { GridCell, Row } from "@web/phone/entries/Row";
import { holdAll } from "@web/phone/held";
import { useDownloads } from "@web/phone/library";
import { download } from "@web/phone/transfers";
import { DeleteDialog } from "@web/routes/files/DeleteDialog";
import { RenameDialog } from "@web/routes/files/RenameDialog";
import { changeSettings, useSettings } from "@web/state/settings";
import { type FC, type ReactNode, useEffect, useRef, useState } from "react";
import { useNavigate, useSearchParams } from "react-router-dom";

type EntriesProps = {
  /** The bar at the top while nothing is selected. */
  bar: ReactNode;
  /** Beside the button that changes the view. */
  tools?: ReactNode;
  /** The button that adds something to the folder. */
  add?: ReactNode;
  /** Between the bar and the list. */
  children?: ReactNode;
  found: readonly Found[];
  /** Said when `found` is empty. */
  emptyText: string;
  /** The folder on the screen. `null` for a list from several folders. */
  folder: Place | null;
  isReadOnly?: boolean;
  present?: readonly EntryDto[];
  /** Loads more of a long list. */
  onEnd?: () => void;
};

type Open = {
  dialog: "menu" | "delete" | "rename" | "details";
  /** What it is about: the selection, or one entry with a menu of its own. */
  about: readonly Found[];
};

/** A list of files to open, select and change. */
export const Entries: FC<EntriesProps> = (props) => {
  const { bar, tools, children, found, emptyText, folder, present = [], onEnd } = props;
  const isReadOnly = props.isReadOnly ?? false;
  const navigate = useNavigate();
  const names = useNames();
  const downloads = useDownloads();
  const layout = useSettings().view;
  // Other apps can only open what is on the phone itself.
  const isRemote = folder !== null && folder.device !== null;
  const [picked, setPicked] = useState<ReadonlySet<string>>(new Set());
  const [open, setOpen] = useState<Open | null>(null);
  const [query, setQuery] = useSearchParams();
  const selected = found.filter(({ place }) => picked.has(keyOf(place)));
  const isSelecting = selected.length > 0;
  const viewed = found.find(({ place }) => keyOf(place) === query.get("view"));
  const clear = () => setPicked(new Set());
  const close = () => setOpen(null);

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
    else if (isRemote) setOpen({ dialog: "menu", about: [one] });
    else void attempt(openWith(one.place));
  };

  const save = (chosen: readonly Found[]) => {
    if (downloads) void attempt(download(chosen, downloads));
    clear();
  };

  const holdThese = (chosen: readonly Found[], moves: boolean) => {
    holdAll(chosen, moves);
    clear();
  };

  /** What can be done with `about`. The bar of a selection has some of it already. */
  const actionsFor = (about: readonly Found[]): Action[] => {
    const [only] = about.length === 1 ? about : [];
    const home = only && parent(only.place);
    const isFile = only?.entry.kind === "file";
    const lock = isReadOnly ? { isDisabled: true, hint: "This share is read only" } : {};
    const actions: (Action | false)[] = [
      !isSelecting && { icon: "check", title: "Select", run: () => toggleAll(about) },
      isRemote && { icon: "download", title: "Download To Phone", run: () => save(about) },
      !isRemote && {
        icon: "open",
        title: "Open With",
        isDisabled: !isFile,
        run: () => only && attempt(openWith(only.place)),
      },
      !isRemote &&
        !isSelecting && {
          icon: "share",
          title: "Share",
          isDisabled: !isFile,
          run: () => only && attempt(shareWith([only.place])),
        },
      !isSelecting && { icon: "copy", title: "Copy", run: () => holdThese(about, false) },
      { icon: "move", title: "Move", run: () => holdThese(about, true), ...lock },
      {
        icon: "edit",
        title: "Rename",
        isDisabled: !only,
        run: () => setOpen({ dialog: "rename", about }),
        ...lock,
      },
      !folder &&
        home !== undefined &&
        home !== null && {
          icon: "folder",
          title: "Show In Folder",
          run: () => navigate(folderUrl(home)),
        },
      {
        icon: "info",
        title: "Details",
        isDisabled: !only,
        run: () => setOpen({ dialog: "details", about }),
      },
      isSelecting && { icon: "check", title: "Select All", run: () => toggleAll(found) },
      !isSelecting && {
        icon: "delete",
        title: "Delete",
        run: () => setOpen({ dialog: "delete", about }),
        ...lock,
      },
    ];
    return actions.filter((action) => action !== false);
  };
  const toggleAll = (all: readonly Found[]) =>
    setPicked(new Set(all.map(({ place }) => keyOf(place))));

  const Cell = layout === "grid" ? GridCell : Row;
  const [subject] = open?.about ?? [];
  return (
    <div className="flex h-full flex-col">
      {isSelecting ? (
        <SelectionBar
          selected={selected}
          isRemote={isRemote}
          isReadOnly={isReadOnly}
          onClear={clear}
          onCopy={() => holdThese(selected, false)}
          onSave={() => save(selected)}
          onDelete={() => setOpen({ dialog: "delete", about: selected })}
          onMenu={() => setOpen({ dialog: "menu", about: selected })}
        />
      ) : (
        bar
      )}
      {children}
      <div className="flex h-12 flex-none items-center gap-2 pr-1.5 pl-4">
        {tools}
        <IconButton
          icon={layout === "grid" ? "list" : "grid"}
          label={layout === "grid" ? "List View" : "Grid View"}
          size={21}
          className="ml-auto size-12"
          onClick={() => changeSettings({ view: layout === "grid" ? "list" : "grid" })}
        />
      </div>
      <div className="relative flex min-h-0 flex-1 flex-col">
        {found.length > 0 ? (
          <LongList isGrid={layout === "grid"} onEnd={onEnd}>
            {found.map((one) => (
              <Cell
                key={keyOf(one.place)}
                found={one}
                origin={folder ? undefined : originOf(one.place, names.share)}
                isSelecting={isSelecting}
                isPicked={picked.has(keyOf(one.place))}
                onPick={() => toggle(keyOf(one.place))}
                onOpen={() => (isSelecting ? toggle(keyOf(one.place)) : openEntry(one))}
                onMenu={() => setOpen({ dialog: "menu", about: [one] })}
              />
            ))}
          </LongList>
        ) : (
          <p className="hint flex-1 p-10 text-center">{emptyText}</p>
        )}
        {!isSelecting && props.add}
      </div>
      <PasteBar folder={folder} isReadOnly={isReadOnly} present={present} />

      {viewed && (
        <Viewer
          key={keyOf(viewed.place)}
          found={viewed}
          all={found}
          onShow={(next) => view(next, true)}
        />
      )}
      {open?.dialog === "menu" && (
        <Sheet
          label="More Options"
          heading={
            !isSelecting &&
            subject && <Heading found={subject} folder={originOf(subject.place, names.share)} />
          }
          actions={actionsFor(open.about)}
          // It closes before its action runs, which may have opened something else.
          onClose={() => setOpen((now) => (now === open ? null : now))}
        />
      )}
      {open?.dialog === "rename" && subject && (
        <RenameDialog
          place={subject.place}
          onClose={close}
          onRenamed={() => {
            clear();
            refreshFiles();
          }}
        />
      )}
      {open?.dialog === "details" && subject && <DetailsDialog found={subject} onClose={close} />}
      {open?.dialog === "delete" && (
        <DeleteDialog
          entries={open.about.map(({ entry }) => entry)}
          onClose={close}
          onConfirm={async () => {
            await deleteAll(open.about);
            clear();
          }}
        />
      )}
    </div>
  );
};

type SelectionBarProps = {
  selected: readonly Found[];
  isRemote: boolean;
  isReadOnly: boolean;
  onClear: () => void;
  onCopy: () => void;
  onSave: () => void;
  onDelete: () => void;
  onMenu: () => void;
};

const SelectionBar: FC<SelectionBarProps> = (props) => {
  const { selected, isRemote, isReadOnly, onClear, onCopy, onSave, onDelete, onMenu } = props;
  const files = selected.filter(({ entry }) => entry.kind === "file");
  return (
    <TopBar
      title={`${selected.length} Selected`}
      subtitle={files.length > 0 ? formatSize(sizeOf(files)) : undefined}
      start={<BarButton icon="close" label="Clear Selection" onClick={onClear} />}
    >
      {isRemote ? (
        <BarButton icon="download" label="Download To Phone" onClick={onSave} />
      ) : (
        <BarButton
          icon="share"
          label="Share"
          disabled={files.length < selected.length}
          onClick={() => attempt(shareWith(files.map(({ place }) => place)))}
        />
      )}
      <BarButton icon="copy" label="Copy" onClick={onCopy} />
      <BarButton icon="delete" label="Delete" disabled={isReadOnly} onClick={onDelete} />
      <BarButton icon="more" label="More Options" onClick={onMenu} />
    </TopBar>
  );
};

function originOf(place: Place, shareName: (place: Place) => string): string {
  return parent(place)?.path || shareName(place);
}

const Heading: FC<{ found: Found; folder: string }> = ({ found: { entry }, folder }) => {
  const [icon, color] = LOOKS[kindOf(entry).family];
  return (
    <div className="flex items-center gap-3">
      <Tile icon={icon} color={color} />
      <span className="min-w-0">
        <b className="block truncate text-[15px] font-medium">{entry.name}</b>
        <span className="hint text-[13px]">
          {[entry.kind === "file" && formatSize(entry.size), folder].filter(Boolean).join(" · ")}
        </span>
      </span>
    </div>
  );
};

const STEP = 200;

/** Shows the start of a long list, and more of it when someone gets to the end. */
type LongListProps = { isGrid: boolean; children: ReactNode[]; onEnd?: () => void };

const LongList: FC<LongListProps> = ({ isGrid, children, onEnd }) => {
  const [shown, setShown] = useState(STEP);
  const end = useRef<HTMLDivElement>(null);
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
    <div className="min-h-0 flex-1 overflow-y-auto pb-24">
      <ul
        className={
          isGrid ? "grid grid-cols-[repeat(auto-fill,minmax(150px,1fr))] gap-2.5 px-3 pt-0.5" : ""
        }
      >
        {children.slice(0, shown)}
      </ul>
      <div ref={end} className="h-px" />
    </div>
  );
};
