import type { ShareAccess } from "@fileso/contracts";
import { AccessPill } from "@web/components/AccessPill";
import { IconButton } from "@web/components/Button/IconButton";
import { Icon } from "@web/components/Icon/Icon";
import { Info } from "@web/components/Popup/Info";
import { Menu, type MenuItem } from "@web/components/Popup/Menu";
import { folderUrl, type Place, shareTitle } from "@web/files/place";
import type { FolderActions } from "@web/routes/files/keys";
import path from "@web/routes/path";
import { changeSettings, useSettings } from "@web/state/settings";
import type { FC } from "react";
import { Link, useNavigate } from "react-router-dom";

type HeaderProps = {
  place: Place;
  /** The name of the device that holds the folder, `null` for the server. */
  machine: string | null;
  /** `null` until it is known. */
  access: ShareAccess | null;
  canPaste: boolean;
  actions: FolderActions;
};

/** Steps shown before the folder itself. The ones above them are in a menu. */
const STEPS = 2;

export const Header: FC<HeaderProps> = ({ place, machine, access, canPaste, actions }) => {
  const { showDetails } = useSettings();
  return (
    <header className="flex flex-none items-center gap-2 pt-4 pr-5 pl-5 pb-3">
      <Path
        place={place}
        machine={machine}
        items={folderMenu(place, access === "read_write", canPaste, actions)}
      />
      {access === "read_only" && (
        <span className="flex flex-none items-center">
          <AccessPill access={access} />
          <Info
            text={`You can open, download and copy from ${shareTitle(place.share)}. Changes are turned off in the ${machine ? "device" : "server"}'s config.`}
          />
        </span>
      )}
      <span className="ml-auto" />
      <ViewSwitch />
      <IconButton
        icon="info"
        label="Details"
        aria-pressed={showDetails}
        className="hidden aria-pressed:bg-accent-soft aria-pressed:text-accent-ink lg:inline-flex"
        onClick={() => changeSettings({ showDetails: !showDetails })}
      />
    </header>
  );
};

function folderMenu(
  place: Place,
  canWrite: boolean,
  canPaste: boolean,
  actions: FolderActions
): MenuItem[] {
  return [
    {
      label: "New Folder",
      icon: "newFolder",
      keys: ["Alt", "N"],
      isDisabled: !canWrite,
      run: actions.newFolder,
    },
    {
      label: "Upload Files",
      icon: "upload",
      keys: ["Ctrl", "U"],
      isDisabled: !canWrite,
      run: actions.upload,
    },
    {
      label: "Paste",
      icon: "paste",
      keys: ["Ctrl", "V"],
      isDisabled: !canWrite || !canPaste,
      run: actions.paste,
    },
    { label: "Select All", icon: "check", keys: ["Ctrl", "A"], run: actions.selectAll },
    {
      label: "Up One Folder",
      icon: "up",
      keys: ["Alt", "Up"],
      isDisabled: !place.path,
      run: actions.up,
    },
  ];
}

type PathProps = Pick<HeaderProps, "place" | "machine"> & { items: MenuItem[] };

/** The title of the page: the folder, with the way to it. */
const Path: FC<PathProps> = ({ place, machine, items }) => {
  const navigate = useNavigate();
  const names = place.path.split("/").filter(Boolean);
  const steps = [
    ...(machine !== null && place.device
      ? [{ name: machine, url: path.device(place.device) }]
      : []),
    { name: shareTitle(place.share), url: folderUrl({ ...place, path: "" }) },
    ...names.map((name, index) => ({
      name,
      url: folderUrl({ ...place, path: names.slice(0, index + 1).join("/") }),
    })),
  ];
  const [current] = steps.slice(-1);
  const above = steps.slice(0, -1);
  const hidden = above.slice(0, -STEPS);
  return (
    <nav aria-label="Path" className="flex min-w-0 items-center gap-1 text-[22px]">
      {hidden.length > 0 && (
        <>
          <Menu
            label="Folders Above"
            title="Folders Above"
            className="btn-icon size-8"
            items={hidden.map(({ name, url }) => ({
              label: name,
              icon: "folder",
              run: () => navigate(url),
            }))}
          >
            <Icon name="more" className="rotate-90" />
          </Menu>
          <Arrow />
        </>
      )}
      {above.slice(-STEPS).map(({ name, url }) => (
        <span key={url} className="hidden min-w-0 items-center gap-1 sm:flex">
          <Link to={url} className="hint truncate rounded px-0.5 hover:text-ink">
            {name}
          </Link>
          <Arrow />
        </span>
      ))}
      <h1 className="min-w-0">
        <Menu
          label={`${current?.name}, Folder Menu`}
          className="flex max-w-full items-center gap-2 rounded-lg px-1 font-medium hover:bg-quiet"
          items={items}
        >
          <span className="truncate">{current?.name}</span>
          <Icon name="down" size={16} />
        </Menu>
      </h1>
    </nav>
  );
};

const Arrow: FC = () => <Icon name="forward" size={16} className="text-ink-soft" />;

const VIEWS = [
  ["list", "List View"],
  ["grid", "Grid View"],
] as const;

const ViewSwitch: FC = () => {
  const { view } = useSettings();
  return (
    <fieldset aria-label="View" className="segments flex-none">
      {VIEWS.map(([option, label]) => (
        <button
          key={option}
          type="button"
          aria-pressed={view === option}
          aria-label={label}
          title={label}
          onClick={() => changeSettings({ view: option })}
        >
          <Icon name={option} />
        </button>
      ))}
    </fieldset>
  );
};
