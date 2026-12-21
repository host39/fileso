import Button from "@web/components/Button/Button";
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
      className={`m-auto max-h-[90dvh] w-[calc(100%-24px)] flex-col overflow-hidden rounded-xl bg-panel p-0 text-ink shadow-2xl backdrop:bg-black/45 open:flex ${className ?? "max-w-[520px]"}`}
    >
      <header className="flex items-center justify-between gap-3 border-b border-line py-3 pr-3 pl-4">
        <h2 className="min-w-0 truncate text-base font-semibold">{title}</h2>
        <Button icon="close" label="Close" variant="bare" onClick={() => dialog.current?.close()} />
      </header>
      <div className="min-h-0 overflow-y-auto p-4">{children}</div>
      {footer && (
        <footer className="flex flex-wrap justify-end gap-2 border-t border-line px-4 py-3">
          {footer}
        </footer>
      )}
    </dialog>
  );
};
