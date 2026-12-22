import { useQuery } from "@tanstack/react-query";
import { describe } from "@web/api/client";
import { folderQuery } from "@web/api/queries";
import Button from "@web/components/Button/Button";
import { Icon } from "@web/components/Icon/Icon";
import { child, type Place, parent } from "@web/files/place";
import { arrange, PLAIN_VIEW } from "@web/files/view";
import { SheetFrame } from "@web/phone/components/Sheet";
import { useNames } from "@web/phone/connections";
import { useStorages } from "@web/phone/library";
import { type FC, useState } from "react";

type FolderPickerProps = { title: string; onPick: (folder: Place) => void; onClose: () => void };

/** Chooses a folder of this phone. */
export const FolderPicker: FC<FolderPickerProps> = ({ title, onPick, onClose }) => {
  const names = useNames();
  const { data: storages = [] } = useStorages();
  const [folder, setFolder] = useState<Place | null>(null);
  const roots = storages.map(({ share }): Place => ({ device: null, share, path: "" }));
  return (
    <SheetFrame label={title} onClose={onClose}>
      <div className="flex h-[70dvh] flex-col px-4 pt-3">
        <h2 className="text-lg font-semibold">{title}</h2>
        <p className="hint truncate">{folder ? names.route(folder) : "This Phone"}</p>
        <ul className="my-3 min-h-0 flex-1 overflow-y-auto rounded-lg border border-line">
          {folder && <Line icon="up" name="Up" onOpen={() => setFolder(parent(folder))} />}
          {folder ? (
            <Inner folder={folder} onOpen={setFolder} />
          ) : (
            roots.map((root) => (
              <Line
                key={root.share}
                icon="phone"
                name={names.share(root)}
                onOpen={() => setFolder(root)}
              />
            ))
          )}
        </ul>
        <div className="flex gap-2.5">
          <Button className="h-12 flex-1 text-[15px]" onClick={onClose}>
            Cancel
          </Button>
          <Button
            variant="main"
            className="h-12 flex-1 text-[15px]"
            disabled={!folder}
            onClick={() => folder && onPick(folder)}
          >
            Choose
          </Button>
        </div>
      </div>
    </SheetFrame>
  );
};

const Inner: FC<{ folder: Place; onOpen: (folder: Place) => void }> = ({ folder, onOpen }) => {
  const { data = [], error } = useQuery(folderQuery(folder));
  const folders = data.filter(({ kind, name }) => kind === "folder" && !name.startsWith("."));
  if (error) return <li className="p-4">{describe(error)}</li>;
  return arrange(folders, PLAIN_VIEW, 0).map(({ name }) => (
    <Line key={name} icon="folder" name={name} onOpen={() => onOpen(child(folder, name))} />
  ));
};

type LineProps = { icon: "folder" | "phone" | "up"; name: string; onOpen: () => void };

const Line: FC<LineProps> = ({ icon, name, onOpen }) => (
  <li>
    <button
      type="button"
      className="flex h-12 w-full items-center gap-3 border-b border-line px-3 text-left active:bg-panel-hover"
      onClick={onOpen}
    >
      <Icon name={icon} size={19} className={icon === "folder" ? "text-folder" : ""} />
      <span className="truncate">{name}</span>
    </button>
  </li>
);
