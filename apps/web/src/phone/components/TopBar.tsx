import { IconButton } from "@web/components/Button/IconButton";
import { Icon } from "@web/components/Icon/Icon";
import { Logo } from "@web/components/Icon/Logo";
import { type Action, Sheet } from "@web/phone/components/Sheet";
import paths from "@web/phone/paths";
import { type FC, type ReactNode, useState } from "react";
import { Link, useNavigate } from "react-router-dom";

type TopBarProps = {
  title: string;
  subtitle?: string;
  /** In place of the button that goes back. */
  start?: ReactNode;
  /** Buttons at the end. */
  children?: ReactNode;
};

export const TopBar: FC<TopBarProps> = ({ title, subtitle, start, children }) => {
  const navigate = useNavigate();
  return (
    <header className="flex h-16 flex-none items-center px-1.5 text-ink">
      {start ?? <BarButton icon="back" label="Back" onClick={() => navigate(-1)} />}
      <div className="min-w-0 flex-1 pl-1.5">
        <h1 className="truncate text-xl/7 font-medium">{title}</h1>
        {subtitle && <p className="hint truncate text-[13px]/4">{subtitle}</p>}
      </div>
      {children}
    </header>
  );
};

/** The top of the first screens: a search for files, and the way to the settings. */
export const SearchBar: FC = () => {
  const navigate = useNavigate();
  const [isOpen, setOpen] = useState(false);
  const actions: Action[] = [
    { icon: "settings", title: "Settings", run: () => navigate(paths.settings) },
    { icon: "broom", title: "Clean Up", run: () => navigate(paths.cleanUp) },
    { icon: "share", title: "Share From This Phone", run: () => navigate(paths.sharing) },
  ];
  return (
    <header className="flex-none px-3 pt-3 pb-1">
      <h1 className="sr-only">Fileso</h1>
      <div className="flex h-13 items-center rounded-full bg-quiet pr-0.5 pl-3">
        <Link
          to={paths.search}
          className="flex h-full min-w-0 flex-1 items-center gap-3.5 text-base text-ink-soft"
        >
          <Logo size={28} />
          <Icon name="search" size={20} />
          Search
        </Link>
        <BarButton icon="more" label="More Options" onClick={() => setOpen(true)} />
      </div>
      {isOpen && <Sheet label="More Options" actions={actions} onClose={() => setOpen(false)} />}
    </header>
  );
};

type BarButtonProps = Pick<Parameters<typeof IconButton>[0], "icon" | "label" | "disabled"> & {
  onClick: () => void;
};

export const BarButton: FC<BarButtonProps> = (props) => (
  <IconButton size={21} className="size-12 text-ink" {...props} />
);
