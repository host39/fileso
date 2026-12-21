import type { EntryDto, ShareAccess } from "@fileso/contracts";
import { useQuery } from "@tanstack/react-query";
import { describe } from "@web/api/client";
import { folderQuery, refreshFolder } from "@web/api/queries";
import { deleteEntry, fetchLink } from "@web/api/routes/files";
import Button from "@web/components/Button/Button";
import { ConfirmDialog } from "@web/components/Dialog/ConfirmDialog";
import { Icon } from "@web/components/Icon/Icon";
import { count, formatSize } from "@web/files/format";
import { kindOf } from "@web/files/kinds";
import { child, folderUrl, nameOf, type Place, parent } from "@web/files/place";
import { arrange, PLAIN_VIEW, type View } from "@web/files/view";
import { ConflictDialog } from "@web/routes/files/ConflictDialog";
import { Details } from "@web/routes/files/Details";
import { DropZone } from "@web/routes/files/DropZone";
import { EntryList } from "@web/routes/files/EntryList";
import { Filters } from "@web/routes/files/Filters";
import { type FolderActions, useFolderKeys } from "@web/routes/files/keys";
import { NewFolderDialog } from "@web/routes/files/NewFolderDialog";
import { Toolbar } from "@web/routes/files/Toolbar";
import { Viewer } from "@web/routes/files/Viewer";
import { notify } from "@web/state/notices";
import { getSettings } from "@web/state/settings";
import { type Choice, conflicts, filesOf, type Item, putInto } from "@web/transfers/add";
import { copyItems, useClipboard } from "@web/transfers/clipboard";
import { type FC, useMemo, useRef, useState } from "react";
import { useNavigate } from "react-router-dom";

type FolderProps = {
  place: Place;
  /** The name of the device or server that holds the folder. */
  machine: string;
  access: ShareAccess;
  isAccessKnown: boolean;
};

const NOTHING: readonly EntryDto[] = [];

type Open =
  | { dialog: "new folder" }
  | { dialog: "delete"; entries: EntryDto[] }
  | { dialog: "conflict"; items: Item[]; clashing: Item[] }
  | { dialog: "view"; entry: EntryDto };

export const Folder: FC<FolderProps> = ({ place, machine, access, isAccessKnown }) => {
  const navigate = useNavigate();
  const { data: entries = NOTHING, error, isPending, refetch } = useQuery(folderQuery(place));
  const [view, setView] = useState<View>(PLAIN_VIEW);
  const [picked, setPicked] = useState<ReadonlySet<string>>(new Set());
  const [open, setOpen] = useState<Open | null>(null);
  const chooser = useRef<HTMLInputElement>(null);
  const finder = useRef<HTMLInputElement>(null);
  const clipboard = useClipboard();

  const shown = useMemo(() => arrange(entries, view, Date.now()), [entries, view]);
  const selected = shown.filter((entry) => picked.has(entry.name));
  const [only] = selected.length === 1 ? selected : [];
  const canWrite = access === "read_write";
  const close = () => setOpen(null);

  const add = async (items: Item[], choice: Choice) => {
    try {
      await putInto(place, items, entries, choice);
    } catch (caught) {
      notify("warning", "Not Everything Was Added", describe(caught));
    }
    void refreshFolder(place);
  };

  const receive = (items: Item[]) => {
    if (items.length === 0) return;
    if (!canWrite) {
      notify(
        "warning",
        "Upload Blocked",
        `${place.share} is read only. Nothing was uploaded and nothing changed.`
      );
      return;
    }
    const clashing = conflicts(items, place, entries);
    if (clashing.length > 0 && getSettings().askBeforeReplacing) {
      setOpen({ dialog: "conflict", items, clashing });
    } else {
      void add(items, "replace");
    }
  };

  const openEntry = (entry: EntryDto) => {
    if (entry.kind === "folder") navigate(folderUrl(child(place, entry.name)));
    else if (kindOf(entry).opens) setOpen({ dialog: "view", entry });
    else if (entry.kind === "file") void download(place, [entry]);
  };

  const actions: FolderActions = {
    up: () => navigate(folderUrl(parent(place) ?? place)),
    find: () => finder.current?.focus(),
    open: () => only && openEntry(only),
    copy: () => {
      if (selected.length === 0) return;
      copyItems(
        selected.map((entry) => ({
          type: "entry",
          name: entry.name,
          entry,
          place: child(place, entry.name),
        }))
      );
      notify("info", `Copied ${count(selected.length, "Item")}`, "Open a folder and paste.");
    },
    paste: () => receive([...clipboard]),
    delete: () => {
      if (canWrite && selected.length > 0) setOpen({ dialog: "delete", entries: selected });
    },
    newFolder: () => canWrite && setOpen({ dialog: "new folder" }),
    upload: () => canWrite && chooser.current?.click(),
    download: () => void download(place, selected),
    selectAll: () => setPicked(new Set(shown.map((entry) => entry.name))),
    clear: () => setPicked(new Set()),
    step: (by) => {
      const from = shown.findIndex((entry) => picked.has(entry.name));
      const next = shown[from < 0 ? 0 : Math.min(Math.max(from + by, 0), shown.length - 1)];
      if (next) setPicked(new Set([next.name]));
    },
  };
  useFolderKeys(actions);

  const removeAll = async (doomed: EntryDto[]) => {
    try {
      for (const entry of doomed) await deleteEntry(child(place, entry.name));
      setPicked(new Set());
    } finally {
      void refreshFolder(place);
    }
  };

  const hasFiles = selected.some((entry) => entry.kind === "file");

  return (
    <DropZone
      label={canWrite ? `Upload to ${nameOf(place)}` : `${place.share} is read only`}
      onDrop={receive}
    >
      <Toolbar
        place={place}
        machine={machine}
        access={isAccessKnown ? access : null}
        canPaste={clipboard.length > 0}
        actions={actions}
      />
      {isAccessKnown && !canWrite && <ReadOnlyNote share={place.share} />}
      <Filters view={view} onChange={setView} finder={finder} />
      {selected.length > 0 && (
        <SelectionBar
          size={selected.length}
          hasFiles={hasFiles}
          canWrite={canWrite}
          actions={actions}
        />
      )}

      <div className="flex min-h-0 flex-1 bg-panel">
        <div className="min-w-0 flex-1 overflow-y-auto">
          {error ? (
            <Failure error={error} onRetry={() => void refetch()} />
          ) : shown.length > 0 ? (
            <EntryList
              folder={place}
              entries={shown}
              picked={picked}
              onPick={setPicked}
              onOpen={openEntry}
            />
          ) : (
            <p className="hint p-10 text-center">
              {emptyText(isPending, entries.length, canWrite)}
            </p>
          )}
        </div>
        {only && (
          <Details
            key={only.name}
            entry={only}
            place={child(place, only.name)}
            access={access}
            onOpen={() => openEntry(only)}
            onDownload={actions.download}
          />
        )}
      </div>
      <StatusLine all={entries.length} shown={shown.length} selected={selected} />

      <input
        ref={chooser}
        type="file"
        multiple
        hidden
        data-testid="chooser"
        onChange={(event) => {
          receive(filesOf(event.target.files ?? []));
          event.target.value = "";
        }}
      />

      {open?.dialog === "new folder" && (
        <NewFolderDialog
          folder={place}
          onClose={close}
          onCreated={(name) => setPicked(new Set([name]))}
        />
      )}
      {open?.dialog === "delete" && (
        <ConfirmDialog
          title={`Delete ${count(open.entries.length, "Item")}`}
          action="Delete"
          onClose={close}
          onConfirm={() => removeAll(open.entries)}
        >
          <p>
            {open.entries.length === 1 ? (
              <b className="font-semibold wrap-anywhere">{open.entries[0]?.name}</b>
            ) : (
              "These items"
            )}{" "}
            will be deleted for good
            {open.entries.some((entry) => entry.kind === "folder") &&
              ", with everything in the folders"}
            . There is no trash to get them back from.
          </p>
        </ConfirmDialog>
      )}
      {open?.dialog === "conflict" && (
        <ConflictDialog
          names={open.clashing.map((item) => item.name)}
          onClose={close}
          onChoose={(choice) => {
            close();
            void add(open.items, choice);
          }}
        />
      )}
      {open?.dialog === "view" && (
        <Viewer
          entry={open.entry}
          place={child(place, open.entry.name)}
          onClose={close}
          onDownload={() => download(place, [open.entry])}
        />
      )}
    </DropZone>
  );
};

function emptyText(isPending: boolean, all: number, canWrite: boolean): string {
  if (isPending) return "Opening the folder.";
  if (all > 0) return "Nothing here matches.";
  return canWrite
    ? "This folder is empty. Drop files here to upload them."
    : "This folder is empty.";
}

/** Hands a file to the browser's own downloads, which can pause and resume it. */
function save(url: string, name: string): void {
  const link = document.createElement("a");
  link.href = url;
  link.download = name;
  link.click();
}

async function download(place: Place, wanted: EntryDto[]): Promise<void> {
  const files = wanted.filter((entry) => entry.kind === "file");
  if (files.length < wanted.length) {
    notify("info", "Folders Are Not Downloaded", "Open a folder and choose the files in it.");
  }
  try {
    for (const file of files) save(await fetchLink(child(place, file.name)), file.name);
  } catch (caught) {
    notify("warning", "Download Failed", describe(caught));
  }
}

type SelectionBarProps = {
  size: number;
  hasFiles: boolean;
  canWrite: boolean;
  actions: FolderActions;
};

const SelectionBar: FC<SelectionBarProps> = ({ size, hasFiles, canWrite, actions }) => (
  <div className="flex flex-wrap items-center gap-1.5 border-b border-line bg-accent-faint px-4 py-1.5">
    <b className="mr-1.5 font-semibold">{size} Selected</b>
    <Button icon="download" disabled={!hasFiles} onClick={actions.download}>
      Download
    </Button>
    <Button icon="copy" onClick={actions.copy}>
      Copy
    </Button>
    <Button icon="delete" variant="danger" disabled={!canWrite} onClick={actions.delete}>
      Delete
    </Button>
    <Button variant="bare" className="ml-auto" onClick={actions.clear}>
      Clear Selection
    </Button>
  </div>
);

const ReadOnlyNote: FC<{ share: string }> = ({ share }) => (
  <p className="flex items-center gap-2.5 border-b border-line bg-warn-soft px-4 py-2 text-warn">
    <Icon name="lock" size={14} />
    <span>
      <b className="font-semibold">{share} is read only.</b> You can open, download and copy from
      it, but nothing here can be changed or deleted.
    </span>
  </p>
);

const Failure: FC<{ error: Error; onRetry: () => void }> = ({ error, onRetry }) => (
  <div className="p-8 text-center">
    <h2 className="text-base font-semibold">This Folder Did Not Open</h2>
    <p className="hint mt-1 mb-3">{describe(error)}</p>
    <Button icon="retry" onClick={onRetry}>
      Try Again
    </Button>
  </div>
);

type StatusLineProps = { all: number; shown: number; selected: EntryDto[] };

const StatusLine: FC<StatusLineProps> = ({ all, shown, selected }) => {
  const total = selected.reduce((sum, entry) => sum + entry.size, 0);
  return (
    <p className="border-t border-line bg-panel-hover px-4 py-1 text-xs text-ink-soft">
      {shown === all ? count(all, "item") : `${shown} of ${count(all, "item")}`}
      {selected.length > 0 && `, ${selected.length} selected`}
      {total > 0 && ` (${formatSize(total)})`}
    </p>
  );
};
