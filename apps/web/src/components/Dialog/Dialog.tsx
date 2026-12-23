import { IconButton } from "@web/components/Button/IconButton";
import { type FC, type ReactNode, useEffect, useRef } from "react";

type DialogProps = {
  title: string;
  onClose: () => void;
  children: ReactNode;
  /** Buttons at the bottom. */
  footer?: ReactNode;
  className?: string;
};

/** The browser keeps the focus inside, closes it with Escape and gives the focus back. */
export const Dialog: FC<DialogProps> = ({ title, onClose, children, footer, className }) => {
  const dialog = useRef<HTMLDialogElement>(null);

  useEffect(() => {
    dialog.current?.showModal();
  }, []);

  return (
    <dialog
      ref={dialog}
      aria-label={title}
      onClose={onClose}
      className={`m-auto max-h-[90dvh] w-[calc(100%-24px)] flex-col overflow-hidden rounded-3xl bg-panel p-0 text-ink shadow-2xl backdrop:bg-black/45 open:flex ${className ?? "max-w-[520px]"}`}
    >
      <header className="flex items-center justify-between gap-3 pt-4 pr-4 pb-2 pl-6">
        <h2 className="min-w-0 truncate text-xl font-medium">{title}</h2>
        <IconButton icon="close" label="Close" onClick={() => dialog.current?.close()} />
      </header>
      <div className="min-h-0 overflow-y-auto px-6 pt-2 pb-5">{children}</div>
      {footer && <footer className="flex flex-wrap justify-end gap-2 px-6 pb-5">{footer}</footer>}
    </dialog>
  );
};
