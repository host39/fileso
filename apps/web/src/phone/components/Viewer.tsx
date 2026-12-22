import { directLink } from "@web/api/routes/files";
import Button from "@web/components/Button/Button";
import { formatSize } from "@web/files/format";
import { kindOf } from "@web/files/kinds";
import { nameOf, parent } from "@web/files/place";
import { attempt } from "@web/phone/attempt";
import { openWith, shareWith } from "@web/phone/bridge";
import { DetailsDialog } from "@web/phone/components/DetailsDialog";
import { Tile } from "@web/phone/components/Tile";
import { TopBar } from "@web/phone/components/TopBar";
import { type Found, keyOf } from "@web/phone/entries/found";
import { useDownloads } from "@web/phone/library";
import { download } from "@web/phone/transfers";
import { type FC, useState } from "react";

type ViewerProps = {
  found: Found;
  /** The list it was opened from. */
  all: readonly Found[];
  onShow: (found: Found) => void;
};

/** Shows a picture, or plays a video or sound, and offers the next ones of the same kind. */
export const Viewer: FC<ViewerProps> = ({ found, all, onShow }) => {
  const downloads = useDownloads();
  const [isBroken, setBroken] = useState(false);
  const [showsDetails, setShowsDetails] = useState(false);
  const { entry, place } = found;
  const { family } = kindOf(entry);
  const alike = all.filter((other) => kindOf(other.entry).family === family);
  const at = alike.findIndex((other) => keyOf(other.place) === keyOf(place));
  const [before, after] = [alike[at - 1], alike[at + 1]];
  const next = alike.slice(at + 1, at + 20);
  const media = { src: directLink(place), onError: () => setBroken(true) };
  const folder = nameOf(parent(place) ?? place);

  return (
    <div className="fixed inset-0 z-10 flex flex-col bg-[#101416] text-white">
      <TopBar
        title={entry.name}
        subtitle={`${folder} · ${formatSize(entry.size)}`}
        className="border-transparent bg-black/30"
      />
      <div className="flex min-h-56 flex-1 items-center justify-center overflow-hidden">
        {isBroken ? (
          <p className="p-6 text-center opacity-80">
            Fileso cannot show this file.{" "}
            {place.device === null ? "Another app may." : "Download it to try another app."}
          </p>
        ) : family === "image" ? (
          <img alt={entry.name} className="max-h-full max-w-full object-contain" {...media} />
        ) : family === "audio" ? (
          <audio
            controls
            autoPlay
            className="w-full px-4"
            onEnded={() => after && onShow(after)}
            {...media}
          />
        ) : (
          <video controls autoPlay playsInline className="max-h-full w-full" {...media} />
        )}
      </div>
      <div className="flex flex-none flex-wrap justify-center gap-2 p-3">
        <Button
          icon="back"
          label="Previous"
          className="h-10 w-10"
          disabled={!before}
          onClick={() => before && onShow(before)}
        />
        {place.device === null ? (
          <>
            <Button className="h-10" icon="open" onClick={() => attempt(openWith(place))}>
              Open With
            </Button>
            <Button className="h-10" icon="share" onClick={() => attempt(shareWith([place]))}>
              Share
            </Button>
          </>
        ) : (
          <Button
            className="h-10"
            icon="download"
            disabled={!downloads}
            onClick={() => downloads && attempt(download([found], downloads))}
          >
            Download To Phone
          </Button>
        )}
        <Button
          className="h-10 w-10"
          icon="info"
          label="Details"
          onClick={() => setShowsDetails(true)}
        />
        <Button
          icon="forward"
          label="Next"
          className="h-10 w-10"
          disabled={!after}
          onClick={() => after && onShow(after)}
        />
      </div>
      {family !== "image" && next.length > 0 && (
        <section aria-label="Up Next" className="max-h-[38%] flex-none overflow-y-auto pb-2">
          <h2 className="px-4 py-2 text-xs font-semibold tracking-wider text-[#a3afb6] uppercase">
            Up Next
          </h2>
          {next.map((other) => (
            <button
              key={keyOf(other.place)}
              type="button"
              className="flex w-full items-center gap-3 px-4 py-1.5 text-left active:bg-white/10"
              onClick={() => onShow(other)}
            >
              <Tile icon="play" color="text-white" className="h-9 w-14" />
              <span className="min-w-0">
                <span className="block truncate">{other.entry.name}</span>
                <span className="text-xs text-[#a3afb6]">{formatSize(other.entry.size)}</span>
              </span>
            </button>
          ))}
        </section>
      )}
      {showsDetails && <DetailsDialog found={found} onClose={() => setShowsDetails(false)} />}
    </div>
  );
};
