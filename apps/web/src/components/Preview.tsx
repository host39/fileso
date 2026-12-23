import type { EntryDto } from "@fileso/contracts";
import { useQuery } from "@tanstack/react-query";
import { EntryIcon } from "@web/components/Icon/EntryIcon";
import { kindOf } from "@web/files/kinds";
import type { Place } from "@web/files/place";
import { hasThumbnail, makeThumbnail } from "@web/files/thumbnail";
import { type FC, useEffect, useRef, useState } from "react";

type PreviewProps = {
  entry: EntryDto;
  place: Place;
  /** An address the browser can load the file from. Only the icon is shown without it. */
  link?: (place: Place) => Promise<string>;
  className?: string;
};

/** A picture of the file once it is on the screen, or else its icon. */
export const Preview: FC<PreviewProps> = ({ entry, place, link, className = "" }) => {
  const box = useRef<HTMLDivElement>(null);
  const [isSeen, setSeen] = useState(false);
  const { family, opens } = kindOf(entry);
  const canShow = link !== undefined && hasThumbnail(family, opens, entry.size);
  const { device, share, path } = place;
  const { data: picture } = useQuery({
    queryKey: ["thumbnail", device, share, path, entry.revision],
    queryFn: link && (async () => makeThumbnail(await link(place), family)),
    enabled: isSeen && canShow,
    staleTime: Number.POSITIVE_INFINITY,
    retry: false,
  });

  useEffect(() => {
    if (!canShow || !box.current) return;
    const observer = new IntersectionObserver(([mark]) => mark?.isIntersecting && setSeen(true), {
      rootMargin: "200px",
    });
    observer.observe(box.current);
    return () => observer.disconnect();
  }, [canShow]);

  return (
    <div
      ref={box}
      className={`relative flex items-center justify-center overflow-hidden rounded-lg ${className}`}
    >
      {picture ? (
        <img src={picture} alt="" draggable={false} className="size-full object-cover" />
      ) : (
        <EntryIcon entry={entry} size={40} />
      )}
      {picture && family === "video" && (
        <span className="absolute flex size-11 items-center justify-center rounded-full bg-black/55">
          <svg viewBox="0 0 24 24" aria-hidden="true" className="ml-0.5 size-5 fill-white">
            <path d="M6 3l15 9-15 9z" />
          </svg>
        </span>
      )}
    </div>
  );
};
