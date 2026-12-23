import type { Group } from "@fileso/contracts";
import { useQuery } from "@tanstack/react-query";
import { describe } from "@web/api/client";
import Button from "@web/components/Button/Button";
import { ConfirmDialog } from "@web/components/Dialog/ConfirmDialog";
import { ProgressBar } from "@web/components/ProgressBar";
import { count, formatSize } from "@web/files/format";
import { Section } from "@web/phone/components/Card";
import { TopBar } from "@web/phone/components/TopBar";
import { deleteAll, type Found, keyOf, sizeOf } from "@web/phone/entries/found";
import { CLUTTER, GROUPS } from "@web/phone/groups";
import { fetchWholeGroup, usedOf, useStorages, useSummary } from "@web/phone/library";
import paths from "@web/phone/paths";
import { type FC, useState } from "react";
import { Link } from "react-router-dom";

const HINTS: Partial<Record<Group, string>> = {
  large_files: "Over 1 GB",
  old_downloads: "Not changed in 90 days",
  installers: "Not needed after installing",
};

/** Finds what takes space. Nothing is selected until someone does it. */
export const CleanUpPage: FC = () => {
  const { data: summary, error } = useSummary();
  const [chosen, setChosen] = useState<readonly Group[]>([]);
  /** What the dialog names. The groups may load again while it is open, and nothing brings a file back. */
  const [asked, setAsked] = useState<readonly Found[]>();
  const { data: groups = [], isFetching } = useQuery({
    queryKey: ["library", "clutter", chosen],
    queryFn: ({ signal }) => Promise.all(chosen.map((group) => fetchWholeGroup(group, signal))),
  });
  const doomed = unique(groups.flat());
  const freed = sizeOf(doomed);
  const { data: storages = [] } = useStorages();
  const used = storages.reduce((sum, storage) => sum + usedOf(storage), 0);
  const deleteText =
    freed > 0 ? `Delete ${formatSize(freed)}` : `Delete ${count(doomed.length, "Item")}`;

  const toggle = (group: Group) =>
    setChosen(
      chosen.includes(group) ? chosen.filter((other) => other !== group) : [...chosen, group]
    );

  const remove = async (doomed: readonly Found[]) => {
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
      <TopBar title="Clean Up" subtitle="This Phone" />
      <main className="min-h-0 flex-1 overflow-y-auto pb-4">
        <div className="mx-3 mt-1 rounded-2xl bg-panel px-4.5 py-4">
          <p className="hint">Selected To Delete</p>
          <p className="pb-3 text-[34px]/11 font-medium">{formatSize(freed)}</p>
          <ProgressBar
            value={used > 0 ? freed / used : 0}
            label="Part of the used storage"
            isStuck
          />
          <p className="hint pt-2 text-[13px]">
            {freed > 0
              ? `From ${formatSize(used)} to ${formatSize(used - freed)} used`
              : "Review what is in a group before you delete it."}
          </p>
        </div>
        <Section title="Found On This Phone">
          {error && <p className="px-1">{describe(error)}</p>}
          {!summary && !error && <p className="hint px-1">Looking through the phone.</p>}
          {summary && (
            <ul className="divide-y divide-line rounded-2xl bg-panel">
              {CLUTTER.map((group) => {
                const { title } = GROUPS[group];
                const found = summary.find((other) => other.group === group);
                const noun = group === "empty_folders" ? "folder" : "file";
                return (
                  <li key={group} className="flex items-center gap-3 px-4.5 py-3">
                    <label className="flex min-w-0 flex-1 items-center gap-4">
                      <input
                        type="checkbox"
                        className="size-5.5"
                        disabled={!found?.count}
                        checked={chosen.includes(group)}
                        onChange={() => toggle(group)}
                      />
                      <span className="min-w-0">
                        <span className="block text-[15px] font-medium">{title}</span>
                        <span className="hint block text-[13px]">
                          {[HINTS[group], count(found?.count ?? 0, noun)]
                            .filter(Boolean)
                            .join(" · ")}
                        </span>
                      </span>
                    </label>
                    <span className="flex flex-col items-end">
                      <span className="measure">{formatSize(found?.size ?? 0)}</span>
                      <Link to={paths.groupOf(group)} className="py-1 font-medium text-accent-ink">
                        Review
                      </Link>
                    </span>
                  </li>
                );
              })}
            </ul>
          )}
        </Section>
      </main>
      <div className="flex-none p-4">
        <Button
          variant="danger"
          icon="delete"
          disabled={doomed.length === 0 || isFetching}
          className="h-13 w-full text-base"
          onClick={() => setAsked(doomed)}
        >
          {deleteText}
        </Button>
      </div>
      {asked && (
        <ConfirmDialog
          title={`Delete ${count(asked.length, "Item")}`}
          action="Delete"
          onClose={() => setAsked(undefined)}
          onConfirm={() => remove(asked)}
        >
          <p>
            {formatSize(sizeOf(asked))} in {chosen.map((group) => GROUPS[group].title).join(", ")}{" "}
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
