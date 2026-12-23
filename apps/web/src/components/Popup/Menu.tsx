import { Icon, type IconName } from "@web/components/Icon/Icon";
import { showNextTo } from "@web/components/Popup/position";
import {
  type ButtonHTMLAttributes,
  type FC,
  type KeyboardEvent,
  type ReactNode,
  useEffect,
  useRef,
  useState,
} from "react";

export type MenuItem = {
  label: string;
  icon?: IconName;
  /** The shortcut that does the same. */
  keys?: string[];
  /** For a choice between items: whether it is the current one. */
  isChosen?: boolean;
  isDanger?: boolean;
  isDisabled?: boolean;
  run: () => void;
};

type MenuProps = {
  /** The name of the menu, and of a button that shows only an icon. */
  label: string;
  items: MenuItem[];
  /** What the button shows. */
  children: ReactNode;
  /** Above the items. */
  header?: ReactNode;
} & Omit<ButtonHTMLAttributes<HTMLButtonElement>, "children">;

/** A button with a menu. The browser closes it with Escape or a click elsewhere. */
export const Menu: FC<MenuProps> = ({ label, items, children, header, ...button }) => {
  const anchor = useRef<HTMLButtonElement>(null);
  const popup = useRef<HTMLDivElement>(null);
  const [isOpen, setOpen] = useState(false);
  // A click on the button first closes the menu as a click elsewhere, and must not open it again.
  const wasOpen = useRef(false);

  useEffect(() => {
    if (!isOpen || !popup.current || !anchor.current) return;
    showNextTo(popup.current, anchor.current);
    popup.current.querySelector<HTMLElement>("[role^=menuitem]:not(:disabled)")?.focus();
  }, [isOpen]);

  const move = (event: KeyboardEvent) => {
    const options = [
      ...(popup.current?.querySelectorAll<HTMLElement>("[role^=menuitem]:not(:disabled)") ?? []),
    ];
    const at = options.indexOf(document.activeElement as HTMLElement);
    const next = {
      ArrowDown: options[(at + 1) % options.length],
      ArrowUp: options.at(at - 1),
      Home: options[0],
      End: options.at(-1),
    }[event.key];
    event.stopPropagation();
    if (event.key === "Tab") popup.current?.hidePopover();
    if (!next) return;
    event.preventDefault();
    next.focus();
  };

  const choose = (item: MenuItem) => {
    popup.current?.hidePopover();
    anchor.current?.focus();
    item.run();
  };

  return (
    <>
      <button
        type="button"
        aria-label={label}
        aria-haspopup="menu"
        aria-expanded={isOpen}
        {...button}
        ref={anchor}
        onPointerDown={() => {
          wasOpen.current = isOpen;
        }}
        onClick={(event) => {
          event.stopPropagation();
          setOpen(!wasOpen.current);
          wasOpen.current = false;
        }}
      >
        {children}
      </button>
      {isOpen && (
        <div
          ref={popup}
          role="menu"
          tabIndex={-1}
          aria-label={label}
          popover="auto"
          className="floating fixed m-0 max-h-[80dvh] min-w-48 overflow-y-auto py-2"
          onToggle={(event) => event.newState === "closed" && setOpen(false)}
          onKeyDown={move}
          onClick={(event) => event.stopPropagation()}
          onDoubleClick={(event) => event.stopPropagation()}
        >
          {header}
          {items.map((item) => (
            <button
              key={item.label}
              type="button"
              {...(item.isChosen === undefined
                ? { role: "menuitem" }
                : { role: "menuitemradio", "aria-checked": item.isChosen })}
              disabled={item.isDisabled}
              className={`flex h-10 w-full items-center gap-3 px-4 text-left font-medium whitespace-nowrap outline-offset-[-3px] hover:bg-quiet disabled:opacity-45 dark:hover:bg-quiet-strong ${item.isDanger ? "text-problem-ink" : ""}`}
              onClick={() => choose(item)}
            >
              {item.icon && <Icon name={item.icon} />}
              <span className="flex-1">{item.label}</span>
              {item.keys && (
                <span aria-hidden="true" className="key">
                  {item.keys.join(" ")}
                </span>
              )}
              {item.isChosen !== undefined && (
                <Icon name="check" size={16} className={item.isChosen ? "" : "invisible"} />
              )}
            </button>
          ))}
        </div>
      )}
    </>
  );
};
