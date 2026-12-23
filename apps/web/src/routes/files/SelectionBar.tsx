import type { EntryDto } from "@fileso/contracts";
import { IconButton } from "@web/components/Button/IconButton";
import { formatSize } from "@web/files/format";
import type { FolderActions } from "@web/routes/files/keys";
import type { FC } from "react";

type SelectionBarProps = {
  selected: EntryDto[];
  canWrite: boolean;
  actions: FolderActions;
};

/** What to do with the selected entries. Takes the place of the filters. */
export const SelectionBar: FC<SelectionBarProps> = ({ selected, canWrite, actions }) => {
  const size = selected.reduce((sum, entry) => sum + entry.size, 0);
  const hasFiles = selected.some((entry) => entry.kind === "file");
  return (
    <div className="mr-5 ml-6 flex h-11 flex-none items-center rounded-full bg-quiet px-1.5">
      <IconButton icon="close" label="Clear Selection" onClick={actions.clear} />
      <b role="status" className="px-1.5 font-semibold">
        {selected.length} Selected
      </b>
      {size > 0 && <span className="measure pr-2 pl-1.5">{formatSize(size)}</span>}
      <IconButton
        icon="download"
        label="Download"
        disabled={!hasFiles}
        onClick={actions.download}
      />
      <IconButton icon="copy" label="Copy" onClick={actions.copy} />
      {selected.length === 1 && (
        <IconButton icon="edit" label="Rename" disabled={!canWrite} onClick={actions.rename} />
      )}
      <IconButton icon="delete" label="Delete" disabled={!canWrite} onClick={actions.delete} />
    </div>
  );
};
