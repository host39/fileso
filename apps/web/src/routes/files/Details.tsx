import type { EntryDto, ShareAccess } from "@fileso/contracts";
import Button from "@web/components/Button/Button";
import { EntryIcon } from "@web/components/Icon/EntryIcon";
import { formatMoment, formatSize } from "@web/files/format";
import { kindOf } from "@web/files/kinds";
import { label, type Place, parent } from "@web/files/place";
import { useLink } from "@web/routes/files/link";
import type { FC } from "react";

type DetailsProps = {
  entry: EntryDto;
  place: Place;
  access: ShareAccess;
  onOpen: () => void;
  onDownload: () => void;
};

/** Larger pictures are not loaded until someone opens them. */
const PREVIEW_BYTES = 15_000_000;

export const Details: FC<DetailsProps> = ({ entry, place, access, onOpen, onDownload }) => {
  const kind = kindOf(entry);
  const hasPicture = kind.family === "image" && kind.opens && entry.size <= PREVIEW_BYTES;
  const { url } = useLink(place, entry, hasPicture);
  const facts = [
    ["Kind", kind.name],
    ...(entry.kind === "file" ? [["Size", formatSize(entry.size)]] : []),
    ["Modified", formatMoment(entry.modifiedAt)],
    ["Location", label(parent(place) ?? place)],
    ["Access", access === "read_write" ? "Read Write" : "Read Only"],
  ];
  return (
    <aside
      aria-label="Details"
      className="hidden w-[272px] shrink-0 overflow-y-auto border-l border-line p-3.5 lg:block"
    >
      <div className="mb-3 flex h-[150px] items-center justify-center overflow-hidden rounded-md bg-panel-hover">
        {url ? (
          <img src={url} alt="" className="max-h-full max-w-full object-contain" />
        ) : (
          <EntryIcon entry={entry} size={44} />
        )}
      </div>
      <h2 className="mb-2.5 text-[15px] font-semibold wrap-anywhere">{entry.name}</h2>
      <dl>
        {facts.map(([name, value]) => (
          <div key={name} className="flex justify-between gap-2.5 border-t border-line py-1.5">
            <dt className="hint">{name}</dt>
            <dd className="text-right wrap-anywhere">{value}</dd>
          </div>
        ))}
      </dl>
      <div className="mt-3 flex flex-wrap gap-1.5">
        {(kind.opens || entry.kind === "folder") && (
          <Button
            variant="main"
            icon={["video", "audio"].includes(kind.family) ? "play" : "forward"}
            onClick={onOpen}
          >
            {["video", "audio"].includes(kind.family) ? "Play" : "Open"}
          </Button>
        )}
        {entry.kind === "file" && (
          <Button icon="download" onClick={onDownload}>
            Download
          </Button>
        )}
      </div>
    </aside>
  );
};
