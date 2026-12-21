import type { EntryDto } from "@fileso/contracts";
import { describe } from "@web/api/client";
import Button from "@web/components/Button/Button";
import { Dialog } from "@web/components/Dialog/Dialog";
import { kindOf } from "@web/files/kinds";
import type { Place } from "@web/files/place";
import { useLink } from "@web/routes/files/link";
import { type FC, useState } from "react";

type ViewerProps = {
  entry: EntryDto;
  place: Place;
  onClose: () => void;
  onDownload: () => void;
};

/** Shows a picture or plays a video or sound without downloading it first. */
export const Viewer: FC<ViewerProps> = ({ entry, place, onClose, onDownload }) => {
  const { url, error } = useLink(place, entry);
  const [isBroken, setBroken] = useState(false);
  const { family } = kindOf(entry);
  const media = { src: url, onError: () => setBroken(true), className: "max-h-[72dvh] max-w-full" };
  const problem = error
    ? describe(error)
    : "This browser cannot open the file. Download it to use another program.";

  return (
    <Dialog
      title={entry.name}
      className="max-w-[min(1200px,94vw)]"
      onClose={onClose}
      footer={
        <Button icon="download" onClick={onDownload}>
          Download
        </Button>
      }
    >
      <div className="flex min-h-40 items-center justify-center">
        {isBroken || error ? (
          <p className="hint">{problem}</p>
        ) : !url ? (
          <p className="hint">Opening the file.</p>
        ) : family === "image" ? (
          <img alt={entry.name} {...media} />
        ) : family === "audio" ? (
          <audio controls autoPlay {...media} />
        ) : (
          <video controls autoPlay {...media} />
        )}
      </div>
    </Dialog>
  );
};
