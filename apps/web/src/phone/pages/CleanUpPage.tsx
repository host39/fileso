import type { Group } from "@fileso/contracts";
import { useQuery } from "@tanstack/react-query";
import { describe } from "@web/api/client";
import { ConfirmDialog } from "@web/components/Dialog/ConfirmDialog";
import { Icon } from "@web/components/Icon/Icon";
import { count, formatSize } from "@web/files/format";
import { Tile } from "@web/phone/components/Tile";
import { TopBar } from "@web/phone/components/TopBar";
import { deleteAll, type Found, keyOf, sizeOf } from "@web/phone/entries/found";
import { CLUTTER, GROUPS } from "@web/phone/groups";
import { fetchWholeGroup, useSummary } from "@web/phone/library";
import paths from "@web/phone/paths";
import { type FC, useState } from "react";
import { Link } from "react-router-dom";

const HINTS: Partial<Record<Group, string>> = {
  large_files: "Over 1 GB",
  old_downloads: "Not changed in 90 days",
  installers: "Not needed once the app is installed",
  empty_folders: "Without anything in them",
};

/** Finds what takes space. Nothing is selected until someone does it. */
export const CleanUpPage: FC = () => {
  const { data: summary, error } = useSummary();
  const [chosen, setChosen] = useState<readonly Group[]>([]);
  const [isAsking, setAsking] = useState(false);
  const { data: groups = [], isFetching } = useQuery({
    queryKey: ["library", "clutter", chosen],
    queryFn: ({ signal }) => Promise.all(chosen.map((group) => fetchWholeGroup(group, signal))),
  });
  const doomed = unique(groups.flat());

  const toggle = (group: Group) =>
    setChosen(
      chosen.includes(group) ? chosen.filter((other) => other !== group) : [...chosen, group]
    );

  const remove = async () => {
    await deleteAll(doomed.filter(({ entry }) => entry.kind === "file"));
    // Not recursive: something may have been put into them meanwhile.
    await deleteAll(
      doomed.filter(({ entry }) => entry.kind === "folder"),
      false
    );
    setChosen([]);
  };

  return (
    <div className="flex h-full flex-col">
      <TopBar title="Clean Up" />
      <main className="min-h-0 flex-1 overflow-y-auto">
        <div className="border-b border-line bg-panel px-4 py-4">
          <p className="hint">Selected to Delete</p>
          <p className="text-3xl font-semibold">{formatSize(sizeOf(doomed))}</p>
          <p className="hint mt-1 text-xs">Review what is in a group before you delete it.</p>
        </div>
        <h2 className="list-heading">Found on This Phone</h2>
        {error && <p className="px-4">{describe(error)}</p>}
        {!summary && !error && <p className="hint px-4">Looking through the phone.</p>}
        {summary &&
          CLUTTER.map((group) => {
            const { title, icon, color } = GROUPS[group];
            const found = summary.find((other) => other.group === group);
            return (
              <div key={group} className="list-row gap-3 bg-panel px-4 py-1.5">
                <label className="flex min-w-0 flex-1 items-center gap-3">
                  <input
                    type="checkbox"
                    className="size-5"
                    disabled={!found?.count}
                    checked={chosen.includes(group)}
                    onChange={() => toggle(group)}
                  />
                  <Tile icon={icon} color={color} />
                  <span className="min-w-0">
                    <span className="block font-medium">{title}</span>
                    <span className="hint block text-xs">
                      {HINTS[group]}, {found?.count ?? 0} found
                    </span>
                  </span>
                </label>
                <span className="text-right">
                  <span className="block font-mono text-xs">{formatSize(found?.size ?? 0)}</span>
                  <Link to={paths.groupOf(group)} className="text-accent-ink underline">
                    Review
                  </Link>
                </span>
              </div>
            );
          })}
      </main>
      <div className="flex-none border-t border-line bg-panel p-4">
        <button
          type="button"
          disabled={doomed.length === 0 || isFetching}
          className="flex h-12 w-full items-center justify-center gap-2 rounded-lg bg-[#a3241a] text-base font-medium text-white disabled:opacity-40"
          onClick={() => setAsking(true)}
        >
          <Icon name="delete" size={18} />
          Delete {doomed.length > 0 && count(doomed.length, "Item")}
        </button>
      </div>
      {isAsking && (
        <ConfirmDialog
          title={`Delete ${count(doomed.length, "Item")}`}
          action="Delete"
          onClose={() => setAsking(false)}
          onConfirm={remove}
        >
          <p>
            {formatSize(sizeOf(doomed))} in {chosen.map((group) => GROUPS[group].title).join(", ")}{" "}
            will be deleted for good. There is no trash to get anything back from.
          </p>
        </ConfirmDialog>
      )}
    </div>
  );
};

/** A large old download is in two groups. */
function unique(found: readonly Found[]): Found[] {
  return [...new Map(found.map((one) => [keyOf(one.place), one])).values()];
}
