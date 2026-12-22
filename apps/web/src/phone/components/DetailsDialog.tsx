import Button from "@web/components/Button/Button";
import { Dialog } from "@web/components/Dialog/Dialog";
import { formatMoment, formatSize } from "@web/files/format";
import { kindOf } from "@web/files/kinds";
import { parent } from "@web/files/place";
import { useNames } from "@web/phone/connections";
import type { Found } from "@web/phone/entries/found";
import type { FC } from "react";

export const DetailsDialog: FC<{ found: Found; onClose: () => void }> = ({ found, onClose }) => {
  const { entry, place } = found;
  const names = useNames();
  const facts = [
    ["Kind", kindOf(entry).name],
    ...(entry.kind === "file" ? [["Size", formatSize(entry.size)]] : []),
    ["Modified", formatMoment(entry.modifiedAt)],
    ["Folder", names.route(parent(place) ?? place)],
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
