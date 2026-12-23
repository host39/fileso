import type { EntryDto, ShareAccess } from "@fileso/contracts";
import { useQuery } from "@tanstack/react-query";
import { describe } from "@web/api/client";
import { disksQuery, folderQuery, refreshFolder } from "@web/api/queries";
import { deleteEntry, fetchLink } from "@web/api/routes/files";
import Button from "@web/components/Button/Button";
import { ConfirmDialog } from "@web/components/Dialog/ConfirmDialog";
import { useNewButton } from "@web/components/Shell/commands";
import { count, formatSize } from "@web/files/format";
import { kindOf } from "@web/files/kinds";
import { child, folderUrl, type Place, parent, shareTitle, titleOf } from "@web/files/place";
import { arrange, PLAIN_VIEW, type View } from "@web/files/view";
import { ConflictDialog } from "@web/routes/files/ConflictDialog";
import { Details } from "@web/routes/files/Details";
import { DropZone } from "@web/routes/files/DropZone";
import { EntryList } from "@web/routes/files/EntryList";
import { entryMenu } from "@web/routes/files/entryMenu";
import { Filters } from "@web/routes/files/Filters";
import { Header } from "@web/routes/files/Header";
import { passOn, takeOver } from "@web/routes/files/handover";
import { type FolderActions, useFolderKeys } from "@web/routes/files/keys";
import { NewFolderDialog } from "@web/routes/files/NewFolderDialog";
import { RenameDialog } from "@web/routes/files/RenameDialog";
import { SelectionBar } from "@web/routes/files/SelectionBar";
import { Viewer } from "@web/routes/files/Viewer";
import { notify } from "@web/state/notices";
import { changeSettings, getSettings, useSettings } from "@web/state/settings";
import { type Choice, conflicts, filesOf, type Item, putInto } from "@web/transfers/add";
import { copyItems, useClipboard } from "@web/transfers/clipboard";
import { type FC, useEffect, useMemo, useRef, useState } from "react";
import { useLocation, useNavigate } from "react-router-dom";

type FolderProps = {
  place: Place;
  /** The name of the device or server that holds the folder. */
  machine: string;
  access: ShareAccess;
  isAccessKnown: boolean;
  /** Another share of the same machine that takes files. */
  writableShare: string | null;
};

const NOTHING: readonly EntryDto[] = [];

type Open =
  | { dialog: "new folder" }
  | { dialog: "rename"; entry: EntryDto }
  | { dialog: "delete"; entries: EntryDto[] }
  | { dialog: "conflict"; items: Item[]; clashing: Item[] }
  | { dialog: "view"; entry: EntryDto };

export const Folder: FC<FolderProps> = (props) => {
  const { place, machine, access, isAccessKnown, writableShare } = props;
  const navigate = useNavigate();
  const { state } = useLocation();
  const settings = useSettings();
  const { data: entries = NOTHING, error, isPending, refetch } = useQuery(folderQuery(place));
  const [view, setView] = useState<View>(PLAIN_VIEW);
  const [picked, setPicked] = useState<ReadonlySet<string>>(
    // A file that was found with the search.
    new Set(typeof state?.pick === "string" ? [state.pick] : [])
  );
  const [open, setOpen] = useState<Open | null>(null);
  const chooser = useRef<HTMLInputElement>(null);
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

  /** Says why nothing was uploaded, and offers a share that takes the files. */
  const refuse = (items: Item[]) => {
    const other = writableShare && { ...place, share: writableShare, path: "" };
    const goThere = other
      ? {
          label: `Upload To ${titleOf(other)}`,
          run: () => {
            passOn(other, items);
            navigate(folderUrl(other));
          },
        }
      : undefined;
    const text = `${shareTitle(place.share)} is read only, so nothing changed.`;
    notify("warning", "Upload Blocked", text, goThere);
  };

  const receive = (items: Item[]) => {
    if (items.length === 0) return;
    if (!canWrite) {
      refuse(items);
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

  const copy = (wanted: EntryDto[]) => {
    if (wanted.length === 0) return;
    copyItems(
      wanted.map((entry) => ({
        type: "entry",
        name: entry.name,
        entry,
        place: child(place, entry.name),
      }))
    );
    notify("info", `Copied ${count(wanted.length, "Item")}`, "open a folder and paste.");
  };

  const actions: FolderActions = {
    up: () => navigate(folderUrl(parent(place) ?? place)),
    open: () => only && openEntry(only),
    copy: () => copy(selected),
    paste: () => receive([...clipboard]),
    rename: () => {
      if (canWrite && only) setOpen({ dialog: "rename", entry: only });
    },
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
  useNewButton(canWrite, actions);
  const receiveLatest = useRef(receive);
  useEffect(() => {
    receiveLatest.current = receive;
  });

  const isReady = !isPending && isAccessKnown;
  useEffect(() => {
    if (isReady) receiveLatest.current(takeOver(place));
  }, [isReady, place]);

  const menuFor = (entry: EntryDto) =>
    entryMenu(entry, canWrite, {
      open: () => openEntry(entry),
      download: () => void download(place, [entry]),
      copy: () => copy([entry]),
      rename: () => setOpen({ dialog: "rename", entry }),
      details: () => {
        setPicked(new Set([entry.name]));
        changeSettings({ showDetails: true });
      },
      delete: () => setOpen({ dialog: "delete", entries: [entry] }),
    });

  const removeAll = async (doomed: EntryDto[]) => {
    try {
      for (const entry of doomed) await deleteEntry(child(place, entry.name));
      setPicked(new Set());
    } finally {
      void refreshFolder(place);
    }
  };

  return (
    <DropZone
      label={canWrite ? `Upload To ${titleOf(place)}` : `${shareTitle(place.share)} Is Read Only`}
      onDrop={receive}
    >
      <Header
        place={place}
        machine={place.device === null ? null : machine}
        access={isAccessKnown ? access : null}
        canPaste={clipboard.length > 0}
        actions={actions}
      />
      {selected.length > 0 ? (
        <SelectionBar selected={selected} canWrite={canWrite} actions={actions} />
      ) : (
        <Filters view={view} onChange={setView} />
      )}

      <div className="flex min-h-0 flex-1 pt-1">
        <div className="flex min-w-0 flex-1 flex-col">
          <div className="min-h-0 flex-1 overflow-y-auto">
            {error ? (
              <Failure error={error} onRetry={() => void refetch()} />
            ) : shown.length > 0 ? (
              <EntryList
                folder={place}
                entries={shown}
                picked={picked}
                order={view}
                onOrder={setView}
                onPick={setPicked}
                onOpen={openEntry}
                menuFor={menuFor}
              />
            ) : (
              <p role="status" className="hint p-10 text-center">
                {emptyText(isPending, entries.length, canWrite)}
              </p>
            )}
          </div>
          {settings.view === "list" && (
            <StatusLine all={entries.length} shown={shown.length} place={place} />
          )}
        </div>
        {settings.showDetails && (
          <Details
            key={only?.name}
            entry={only ?? null}
            place={only ? child(place, only.name) : place}
            machine={machine}
            access={access}
            onOpen={() => only && openEntry(only)}
            onDownload={actions.download}
          />
        )}
      </div>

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
      {open?.dialog === "rename" && (
        <RenameDialog
          place={child(place, open.entry.name)}
          onClose={close}
          onRenamed={(name) => {
            void refreshFolder(place);
            setPicked(new Set([name]));
          }}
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

const Failure: FC<{ error: Error; onRetry: () => void }> = ({ error, onRetry }) => (
  <div className="p-8 text-center">
    <h2 className="text-base font-semibold">This Folder Did Not Open</h2>
    <p className="hint mt-1 mb-3">{describe(error)}</p>
    <Button icon="retry" onClick={onRetry}>
      Try Again
    </Button>
  </div>
);

type StatusLineProps = { all: number; shown: number; place: Place };

const StatusLine: FC<StatusLineProps> = ({ all, shown, place }) => {
  const { data: disks } = useQuery(disksQuery(place.device));
  const disk = disks?.find(({ shares }) => shares.includes(place.share));
  return (
    <p className="hint flex h-10 flex-none items-center justify-between px-6 text-[13px]">
      <span>{shown === all ? count(all, "Item") : `${shown} of ${count(all, "Item")}`}</span>
      {disk && <span>{formatSize(disk.free)} Free</span>}
    </p>
  );
};
