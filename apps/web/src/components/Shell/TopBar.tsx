import type { UserResponse } from "@fileso/contracts";
import { useSignOut } from "@web/auth/session";
import { IconButton } from "@web/components/Button/IconButton";
import { Icon } from "@web/components/Icon/Icon";
import { Logo } from "@web/components/Icon/Logo";
import { Menu, type MenuItem } from "@web/components/Popup/Menu";
import { showShortcuts } from "@web/components/Shell/Shortcuts";
import path from "@web/routes/path";
import { showSearch } from "@web/search/open";
import type { FC } from "react";
import { Link, useNavigate } from "react-router-dom";

type TopBarProps = {
  user: UserResponse | null;
  isMenuOpen: boolean;
  onMenu: () => void;
};

export const TopBar: FC<TopBarProps> = ({ user, isMenuOpen, onMenu }) => {
  const navigate = useNavigate();
  const signOut = useSignOut();
  const more: MenuItem[] = [
    { label: "Settings", icon: "settings", run: () => navigate(path.settings) },
    {
      label: "Keyboard Shortcuts",
      icon: "help",
      keys: ["Shift", "?"],
      run: showShortcuts,
    },
  ];
  return (
    <header className="flex h-16 flex-none items-center gap-2 px-3 md:pr-4 md:pl-0">
      <IconButton
        icon="menu"
        label="Places"
        aria-expanded={isMenuOpen}
        className="md:hidden"
        onClick={onMenu}
      />
      <Link to={path.home} className="flex flex-none items-center gap-2.5 md:w-62 md:pl-5">
        <Logo />
        <span className="hidden text-[22px] font-semibold sm:inline">Fileso</span>
      </Link>
      <button
        type="button"
        aria-keyshortcuts="Control+K"
        className="flex h-11 min-w-0 flex-1 items-center gap-3 rounded-full bg-quiet px-4 text-left text-base text-ink-soft hover:bg-quiet-strong md:max-w-[752px]"
        onClick={showSearch}
      >
        <Icon name="search" size={20} />
        <span className="flex-1">Search</span>
        <span aria-hidden="true" className="key hidden sm:inline">
          Ctrl K
        </span>
      </button>
      <div className="ml-auto flex flex-none items-center">
        {user ? (
          <Menu
            label="Account"
            title={user.displayName}
            className="mx-1 flex size-9 items-center justify-center rounded-full bg-accent text-[13px] font-semibold text-accent-label"
            header={
              <p className="max-w-72 border-b border-line px-4 pt-1 pb-2.5">
                <span className="block truncate font-semibold">{user.displayName}</span>
                <span className="hint block truncate">{user.username}</span>
              </p>
            }
            items={[{ label: "Sign Out", icon: "signOut", run: signOut }]}
          >
            {initials(user.displayName)}
          </Menu>
        ) : (
          <Link to={path.signIn} className="btn btn-main mr-1">
            Sign In
          </Link>
        )}
        <Menu label="More" title="More" className="btn-icon" items={more}>
          <Icon name="more" size={20} />
        </Menu>
      </div>
    </header>
  );
};

/** `JD` for John Doe, `A` for admin. */
function initials(name: string): string {
  const words = name.split(/\s+/).filter(Boolean);
  const letters = [words[0], words.length > 1 ? words.at(-1) : undefined];
  return letters
    .map((word) => [...(word ?? "")][0] ?? "")
    .join("")
    .toUpperCase();
}
