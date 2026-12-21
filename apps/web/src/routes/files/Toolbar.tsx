import type { ShareAccess } from "@fileso/contracts";
import { AccessPill } from "@web/components/AccessPill";
import Button from "@web/components/Button/Button";
import { Icon } from "@web/components/Icon/Icon";
import { folderUrl, type Place } from "@web/files/place";
import type { FolderActions } from "@web/routes/files/keys";
import path from "@web/routes/path";
import { changeSettings, useSettings } from "@web/state/settings";
import type { FC } from "react";
import { Link, useNavigate } from "react-router-dom";

type ToolbarProps = {
  place: Place;
  machine: string;
  /** `null` until it is known. */
  access: ShareAccess | null;
  canPaste: boolean;
  actions: FolderActions;
};

export const Toolbar: FC<ToolbarProps> = ({ place, machine, access, canPaste, actions }) => {
  const navigate = useNavigate();
  const canWrite = access === "read_write";
  return (
    <div className="flex flex-wrap items-center gap-2 border-b border-line bg-panel px-4 py-2.5">
      <div className="flex gap-0.5">
        <Button icon="back" label="Back" className="hidden sm:flex" onClick={() => navigate(-1)} />
        <Button
          icon="forward"
          label="Forward"
          className="hidden sm:flex"
          onClick={() => navigate(1)}
        />
        <Button icon="up" label="Up One Folder" disabled={!place.path} onClick={actions.up} />
      </div>
      <PathBar place={place} machine={machine} access={access} />
      <ViewSwitch />
      {canPaste && (
        <Button icon="paste" disabled={!canWrite} onClick={actions.paste}>
          Paste
        </Button>
      )}
      <Button icon="newFolder" disabled={!canWrite} onClick={actions.newFolder}>
        New Folder
      </Button>
      <Button icon="upload" variant="main" disabled={!canWrite} onClick={actions.upload}>
        Upload
      </Button>
    </div>
  );
};

const PathBar: FC<Pick<ToolbarProps, "place" | "machine" | "access">> = (props) => {
  const { place, machine, access } = props;
  const names = place.path.split("/").filter(Boolean);
  const steps = [
    { name: place.share, path: "" },
    ...names.map((name, index) => ({ name, path: names.slice(0, index + 1).join("/") })),
  ];
  return (
    <nav
      aria-label="Path"
      className="order-first flex h-8 min-w-0 flex-[1_1_100%] items-center gap-1.5 overflow-x-auto rounded-md border border-line bg-panel-soft px-2.5 whitespace-nowrap sm:order-none sm:flex-[1_1_320px]"
    >
      <Link className="hint" to={place.device ? path.device(place.device) : path.home}>
        {machine}
      </Link>
      {steps.map((step) => (
        <span key={step.path} className="flex items-center gap-1.5">
          <Icon name="forward" size={13} className="text-ink-soft" />
          {step.path === place.path ? (
            <span aria-current="page" className="font-semibold">
              {step.name}
            </span>
          ) : (
            <Link className="hint hover:text-ink" to={folderUrl({ ...place, path: step.path })}>
              {step.name}
            </Link>
          )}
        </span>
      ))}
      {access && <AccessPill access={access} />}
    </nav>
  );
};

const ViewSwitch: FC = () => {
  const { view } = useSettings();
  return (
    <fieldset
      aria-label="View"
      className="inline-flex overflow-hidden rounded-md border border-line-strong"
    >
      {(["details", "icons"] as const).map((option) => (
        <button
          key={option}
          type="button"
          aria-pressed={view === option}
          aria-label={option === "details" ? "Details View" : "Icons View"}
          title={option === "details" ? "Details View" : "Icons View"}
          className="flex h-[30px] w-[34px] items-center justify-center bg-panel hover:bg-panel-hover aria-pressed:bg-accent-soft aria-pressed:text-accent-ink"
          onClick={() => changeSettings({ view: option })}
        >
          <Icon name={option} />
        </button>
      ))}
    </fieldset>
  );
};
