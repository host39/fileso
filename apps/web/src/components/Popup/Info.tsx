import { Icon } from "@web/components/Icon/Icon";
import { showNextTo } from "@web/components/Popup/position";
import { type FC, type PointerEvent, useId, useRef } from "react";

/** An explanation behind an icon: shown while the pointer or the focus is on it, or after a tap. */
export const Info: FC<{ text: string; className?: string }> = ({ text, className = "" }) => {
  const id = useId();
  const anchor = useRef<HTMLButtonElement>(null);
  const popup = useRef<HTMLSpanElement>(null);
  const isOpen = () => popup.current?.matches(":popover-open");
  const show = () => {
    if (popup.current && anchor.current && !isOpen()) showNextTo(popup.current, anchor.current);
  };
  const hide = () => isOpen() && popup.current?.hidePopover();
  const onlyMouse = (act: () => void) => (event: PointerEvent) =>
    event.pointerType === "mouse" && act();
  return (
    <>
      <button
        ref={anchor}
        type="button"
        aria-label="More Information"
        aria-describedby={id}
        className={`inline-flex size-7 flex-none items-center justify-center rounded-full text-ink-soft hover:text-ink ${className}`}
        onPointerEnter={onlyMouse(show)}
        onPointerLeave={onlyMouse(hide)}
        onFocus={show}
        onBlur={hide}
        onClick={(event) => {
          event.stopPropagation();
          show();
        }}
        onKeyDown={(event) => event.key === "Escape" && hide()}
      >
        <Icon name="info" size={16} />
      </button>
      <span
        ref={popup}
        id={id}
        role="tooltip"
        popover="manual"
        className="fixed m-0 max-w-80 rounded-lg bg-note px-3 py-2 text-[13px] leading-snug font-normal tracking-normal text-white normal-case shadow-lg"
      >
        {text}
      </span>
    </>
  );
};
