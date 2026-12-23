import { droppedItems, type Item } from "@web/transfers/add";
import { type DragEvent, type FC, type ReactNode, useState } from "react";

type DropZoneProps = {
  /** Shown while files hover over the folder. */
  label: string;
  onDrop: (items: Item[]) => void;
  children: ReactNode;
};

/** The folder on the screen, which takes files and folders dragged in from the computer. */
export const DropZone: FC<DropZoneProps> = ({ label, onDrop, children }) => {
  const [isHovering, setHovering] = useState(false);

  const hover = (event: DragEvent) => {
    if (!event.dataTransfer.types.includes("Files")) return;
    event.preventDefault();
    setHovering(true);
  };
  const leave = (event: DragEvent) => {
    if (!event.currentTarget.contains(event.relatedTarget as Node | null)) setHovering(false);
  };
  const drop = (event: DragEvent) => {
    event.preventDefault();
    setHovering(false);
    onDrop(droppedItems(event.dataTransfer));
  };

  return (
    <section
      aria-label="Folder"
      className="relative flex min-h-0 flex-1 flex-col"
      onDragOver={hover}
      onDragLeave={leave}
      onDrop={drop}
    >
      {children}
      {isHovering && (
        <div className="pointer-events-none absolute inset-2 z-10 flex items-center justify-center rounded-2xl border-2 border-dashed border-accent bg-accent-soft/90 text-lg font-semibold text-accent-ink">
          {label}
        </div>
      )}
    </section>
  );
};
