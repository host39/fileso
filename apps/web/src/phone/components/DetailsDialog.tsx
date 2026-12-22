import Button from "@web/components/Button/Button";
import { Dialog } from "@web/components/Dialog/Dialog";
import { formatMoment, formatSize } from "@web/files/format";
import { kindOf } from "@web/files/kinds";
import { parent } from "@web/files/place";
import type { Found } from "@web/phone/entries/found";
import { useStorageName } from "@web/phone/library";
import type { FC } from "react";

export const DetailsDialog: FC<{ found: Found; onClose: () => void }> = ({ found, onClose }) => {
  const { entry, place } = found;
  const storage = useStorageName()(place.share);
  const facts = [
    ["Kind", kindOf(entry).name],
    ...(entry.kind === "file" ? [["Size", formatSize(entry.size)]] : []),
    ["Modified", formatMoment(entry.modifiedAt)],
    ["Folder", [storage, parent(place)?.path].filter(Boolean).join("/")],
  ];
  return (
    <Dialog
      title={entry.name}
      onClose={onClose}
      footer={
        <Button variant="main" onClick={onClose}>
          Done
        </Button>
      }
    >
      <dl>
        {facts.map(([name, value]) => (
          <div key={name} className="flex justify-between gap-3 py-1.5">
            <dt className="hint">{name}</dt>
            <dd className="text-right wrap-anywhere">{value}</dd>
          </div>
        ))}
      </dl>
    </Dialog>
  );
};
