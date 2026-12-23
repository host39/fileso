import type { EntryDto, ShareAccess } from "@fileso/contracts";
import { fetchLink } from "@web/api/routes/files";
import Button from "@web/components/Button/Button";
import { IconButton } from "@web/components/Button/IconButton";
import { Preview } from "@web/components/Preview";
import { formatMoment, formatSize } from "@web/files/format";
import { kindOf } from "@web/files/kinds";
import { label, type Place, parent } from "@web/files/place";
import { changeSettings } from "@web/state/settings";
import type { FC } from "react";

type DetailsProps = {
  /** `null` unless exactly one entry is selected. */
  entry: EntryDto | null;
  place: Place;
  /** The name of the device or server that holds it. */
  machine: string;
  access: ShareAccess;
  onOpen: () => void;
  onDownload: () => void;
};

export const Details: FC<DetailsProps> = (props) => {
  const { entry } = props;
  return (
    <aside
      aria-label="Details"
      className="hidden w-80 flex-none flex-col overflow-y-auto border-l border-line px-5 pb-5 lg:flex"
    >
      <div className="flex items-start justify-between gap-2 pb-3">
        <h2 className="pt-2 text-lg font-medium wrap-anywhere">{entry?.name ?? "Details"}</h2>
        <IconButton
          icon="close"
          label="Close Details"
          className="-mr-2"
          onClick={() => changeSettings({ showDetails: false })}
        />
      </div>
      {entry ? (
        <Facts {...props} entry={entry} />
      ) : (
        <p className="hint">Select one item to see its details.</p>
      )}
    </aside>
  );
};

const Facts: FC<DetailsProps & { entry: EntryDto }> = (props) => {
  const { entry, place, machine, access, onOpen, onDownload } = props;
  const kind = kindOf(entry);
  const plays = kind.family === "video" || kind.family === "audio";
  const facts = [
    ["Kind", kind.name],
    ...(entry.kind === "file" ? [["Size", formatSize(entry.size)]] : []),
    ...(entry.items !== null ? [["Items", entry.items.toLocaleString("en-US")]] : []),
    ["Location", `${machine} › ${label(parent(place) ?? place)}`],
    ["Modified", formatMoment(entry.modifiedAt)],
    ["Access", access === "read_write" ? "Read Write" : "Read Only"],
  ];
  return (
    <>
      <Preview entry={entry} place={place} link={fetchLink} className="h-44 flex-none bg-quiet" />
      <h3 className="pt-5 pb-1.5 font-semibold">
        {entry.kind === "folder" ? "Folder" : "File"} Details
      </h3>
      <dl>
        {facts.map(([name, value]) => (
          <div key={name} className="py-1.5">
            <dt className="hint text-xs">{name}</dt>
            <dd className="wrap-anywhere">{value}</dd>
          </div>
        ))}
      </dl>
      <div className="flex flex-wrap gap-2 pt-3">
        {(kind.opens || entry.kind === "folder") && (
          <Button variant="main" icon={plays ? "play" : "open"} onClick={onOpen}>
            {plays ? "Play" : "Open"}
          </Button>
        )}
        {entry.kind === "file" && (
          <Button icon="download" onClick={onDownload}>
            Download
          </Button>
        )}
      </div>
    </>
  );
};
