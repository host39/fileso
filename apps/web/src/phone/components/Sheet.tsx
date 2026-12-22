import { Icon, type IconName } from "@web/components/Icon/Icon";
import { type FC, type ReactNode, type RefObject, useEffect, useRef } from "react";

export type Action = {
  icon: IconName;
  title: string;
  hint?: string;
  isDisabled?: boolean;
  run: () => void;
};

type FrameProps = { label: string; children: ReactNode; onClose: () => void };

/** Something that slides up from the bottom. */
export const SheetFrame: FC<FrameProps & { frame?: RefObject<HTMLDialogElement | null> }> = (
  props
) => {
  const { label, children, onClose, frame } = props;
  const own = useRef<HTMLDialogElement>(null);
  const dialog = frame ?? own;

  useEffect(() => {
    dialog.current?.showModal();
  }, [dialog]);

  return (
    <dialog
      ref={dialog}
      aria-label={label}
      onClose={onClose}
      className="mx-0 mt-auto mb-0 max-h-[90dvh] w-full max-w-none overflow-y-auto rounded-t-2xl bg-panel p-0 pb-3 text-ink backdrop:bg-black/45"
      onClickCapture={(event) => {
        // The part outside the sheet belongs to the dialog itself.
        if (event.target === dialog.current) dialog.current.close();
      }}
    >
      <div className="mx-auto mt-2 h-1 w-9 rounded-full bg-line-strong" />
      {children}
    </dialog>
  );
};

type SheetProps = {
  label: string;
  heading?: ReactNode;
  actions: Action[];
  onClose: () => void;
};

/** A menu. */
export const Sheet: FC<SheetProps> = ({ label, heading, actions, onClose }) => {
  const dialog = useRef<HTMLDialogElement>(null);
  return (
    <SheetFrame label={label} onClose={onClose} frame={dialog}>
      {heading && <div className="mx-4 border-b border-line py-3">{heading}</div>}
      <div className="pt-1.5">
        {actions.map(({ icon, title, hint, isDisabled, run }) => (
          <button
            key={title}
            type="button"
            disabled={isDisabled}
            className="flex min-h-12 w-full items-center gap-3.5 px-5 text-left text-[15px] active:bg-panel-hover disabled:opacity-45"
            onClick={() => {
              dialog.current?.close();
              run();
            }}
          >
            <Icon name={icon} size={20} />
            <span>
              {title}
              {hint && <span className="hint block text-xs">{hint}</span>}
            </span>
          </button>
        ))}
      </div>
    </SheetFrame>
  );
};
