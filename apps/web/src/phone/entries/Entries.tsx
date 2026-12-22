import type { EntryDto } from "@fileso/contracts";
import { ConfirmDialog } from "@web/components/Dialog/ConfirmDialog";
import { LOOKS } from "@web/components/Icon/EntryIcon";
import { count, formatSize } from "@web/files/format";
import { kindOf } from "@web/files/kinds";
import { folderUrl, type Place, parent } from "@web/files/place";
import { attempt } from "@web/phone/attempt";
import { openWith, shareWith } from "@web/phone/bridge";
import { DetailsDialog } from "@web/phone/components/DetailsDialog";
import { PasteBar } from "@web/phone/components/PasteBar";
import { RenameDialog } from "@web/phone/components/RenameDialog";
import { type Action, Sheet } from "@web/phone/components/Sheet";
import { Tile } from "@web/phone/components/Tile";
import { BarButton, TopBar } from "@web/phone/components/TopBar";
import { Viewer } from "@web/phone/components/Viewer";
import { useNames } from "@web/phone/connections";
import { deleteAll, type Found, keyOf, sizeOf } from "@web/phone/entries/found";
import { Row } from "@web/phone/entries/Row";
import { holdAll } from "@web/phone/held";
import { useDownloads } from "@web/phone/library";
import { download } from "@web/phone/transfers";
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
  isReadOnly?: boolean;
  present?: readonly EntryDto[];
  /** Loads more of a long list. */
  onEnd?: () => void;
};

type Open = "menu" | "file" | "delete" | "rename" | "details" | null;

/** A list of files to open, select and change. */
export const Entries: FC<EntriesProps> = (props) => {
  const {
    bar,
    children,
    found,
    emptyText,
    folder,
    isReadOnly = false,
    present = [],
    onEnd,
  } = props;
  const navigate = useNavigate();
  const names = useNames();
  const downloads = useDownloads();
  // Other apps can only open what is on the phone itself.
  const isRemote = folder !== null && folder.device !== null;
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
    else if (isRemote) {
      setPicked(new Set([keyOf(one.place)]));
      setOpen("file");
    } else void attempt(openWith(one.place));
  };

  const save = (chosen: readonly Found[]) => {
    if (downloads) void attempt(download(chosen, downloads));
    clear();
  };

  const holdSelected = (moves: boolean) => {
    holdAll(selected, moves);
    clear();
  };

  const home = only && parent(only.place);
  const lock = isReadOnly ? { isDisabled: true, hint: "This share is read only" } : {};
  const actions: Action[] = [
    { icon: "move", title: "Move", run: () => holdSelected(true), ...lock },
    { icon: "edit", title: "Rename", isDisabled: !only, run: () => setOpen("rename"), ...lock },
    isRemote
      ? { icon: "download", title: "Download To Phone", run: () => save(selected) }
      : {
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

  const fileActions: Action[] = [
    { icon: "download", title: "Download To Phone", run: () => save(selected) },
    { icon: "copy", title: "Copy To…", run: () => holdSelected(false) },
    { icon: "info", title: "Details", run: () => setOpen("details") },
    { icon: "delete", title: "Delete", run: () => setOpen("delete"), ...lock },
  ];

  return (
    <div className="flex h-full flex-col">
      {selected.length > 0 ? (
        <SelectionBar
          selected={selected}
          isRemote={isRemote}
          isReadOnly={isReadOnly}
          onClear={clear}
          onCopy={() => holdSelected(false)}
          onSave={() => save(selected)}
          onDelete={() => setOpen("delete")}
          onMenu={() => setOpen("menu")}
        />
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
              origin={folder ? undefined : originOf(one.place, names.share)}
              isPicked={picked.has(keyOf(one.place))}
              onDownload={
                isRemote && selected.length === 0 && one.entry.kind === "file"
                  ? () => save([one])
                  : undefined
              }
              onPick={() => toggle(keyOf(one.place))}
              onOpen={() => (selected.length > 0 ? toggle(keyOf(one.place)) : openEntry(one))}
            />
          ))}
        </LongList>
      ) : (
        <p className="hint flex-1 p-10 text-center">{emptyText}</p>
      )}
      <PasteBar folder={folder} isReadOnly={isReadOnly} present={present} />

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
      {open === "file" && only && (
        <Sheet
          label={only.entry.name}
          heading={<FileHeading found={only} folder={originOf(only.place, names.share)} />}
          actions={fileActions}
          onClose={() => {
            closeMenu(setOpen);
            clear();
          }}
        />
      )}
      {open === "rename" && only && (
        <RenameDialog place={only.place} onClose={() => setOpen(null)} />
      )}
      {open === "details" && only && <DetailsDialog found={only} onClose={() => setOpen(null)} />}
      {open === "delete" && (
        <DeleteDialog selected={selected} onDeleted={clear} onClose={() => setOpen(null)} />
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
      className="border-transparent bg-accent-soft"
      title={`${selected.length} Selected`}
      subtitle={files.length > 0 ? formatSize(sizeOf(files)) : undefined}
      start={<BarButton icon="close" label="Clear Selection" onClick={onClear} />}
    >
      <BarButton icon="copy" label="Copy" onClick={onCopy} />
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
      <BarButton icon="delete" label="Delete" disabled={isReadOnly} onClick={onDelete} />
      <BarButton icon="more" label="More Options" onClick={onMenu} />
    </TopBar>
  );
};

type DeleteDialogProps = {
  selected: readonly Found[];
  onDeleted: () => void;
  onClose: () => void;
};

const DeleteDialog: FC<DeleteDialogProps> = ({ selected, onDeleted, onClose }) => {
  const [only] = selected.length === 1 ? selected : [];
  const hasFolders = selected.some(({ entry }) => entry.kind === "folder");
  return (
    <ConfirmDialog
      title={`Delete ${count(selected.length, "Item")}`}
      action="Delete"
      onClose={onClose}
      onConfirm={async () => {
        await deleteAll(selected);
        onDeleted();
      }}
    >
      <p>
        {only ? <b className="font-semibold wrap-anywhere">{only.entry.name}</b> : "They"} will be
        deleted for good
        {hasFolders && ", with everything in the folders"}. There is no trash to get anything back
        from.
      </p>
    </ConfirmDialog>
  );
};

/** The menu closes before its action runs, and the action may have opened something else. */
function closeMenu(setOpen: (change: (open: Open) => Open) => void): void {
  setOpen((open) => (open === "menu" || open === "file" ? null : open));
}

function originOf(place: Place, shareName: (place: Place) => string): string {
  return parent(place)?.path || shareName(place);
}

const FileHeading: FC<{ found: Found; folder: string }> = ({ found: { entry }, folder }) => {
  const [icon, color] = LOOKS[kindOf(entry).family];
  return (
    <div className="flex items-center gap-3">
      <Tile icon={icon} color={color} />
      <span className="min-w-0">
        <b className="block truncate font-semibold">{entry.name}</b>
        <span className="hint text-xs">
          {formatSize(entry.size)} · {folder}
        </span>
      </span>
    </div>
  );
};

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
