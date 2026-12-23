import type { Group } from "@fileso/contracts";
import { useInfiniteQuery } from "@tanstack/react-query";
import { describe } from "@web/api/client";
import { count } from "@web/files/format";
import { TopBar } from "@web/phone/components/TopBar";
import { Entries } from "@web/phone/entries/Entries";
import { GROUPS, isGroup } from "@web/phone/groups";
import { fetchGroup, PAGE } from "@web/phone/library";
import type { FC, ReactNode } from "react";
import { useParams, useSearchParams } from "react-router-dom";

/** Every image, every video and so on, wherever they are. */
export const GroupPage: FC = () => {
  const { group } = useParams();
  if (!isGroup(group)) return null;
  const { title } = GROUPS[group];
  return (
    <GroupList
      group={group}
      text=""
      bar={(total) => <TopBar title={title} subtitle={count(total, "item")} />}
    />
  );
};

export const SearchPage: FC = () => {
  const [query, setQuery] = useSearchParams();
  const text = query.get("text") ?? "";
  return (
    <GroupList group="all" text={text} bar={() => <TopBar title="Search" />}>
      <div className="flex-none px-3 pb-1">
        <input
          // biome-ignore lint/a11y/noAutofocus: the screen is only for typing here
          autoFocus
          type="search"
          aria-label="Part of the name"
          placeholder="Part of the name"
          autoCapitalize="none"
          className="h-13 w-full rounded-full bg-quiet px-5 text-base outline-offset-[-2px]"
          value={text}
          onChange={(event) => setQuery({ text: event.target.value }, { replace: true })}
        />
      </div>
    </GroupList>
  );
};

type GroupListProps = {
  group: Group;
  text: string;
  bar: (total: number) => ReactNode;
  children?: ReactNode;
};

const GroupList: FC<GroupListProps> = ({ group, text, bar, children }) => {
  const isWaiting = group === "all" && text.trim() === "";
  const { data, error, isPending, hasNextPage, isFetching, fetchNextPage } = useInfiniteQuery({
    queryKey: ["library", group, text],
    queryFn: ({ pageParam, signal }) => fetchGroup(group, text, pageParam, signal),
    initialPageParam: 0,
    getNextPageParam: (last, _, offset) => (offset + PAGE < last.total ? offset + PAGE : undefined),
    enabled: !isWaiting,
  });
  const found = data?.pages.flatMap((page) => page.items) ?? [];
  const total = data?.pages[0]?.total ?? 0;
  const emptyText = error
    ? describe(error)
    : isWaiting
      ? "Type a part of a file's name."
      : isPending
        ? "Looking through the phone."
        : "Nothing found.";
  return (
    <Entries
      folder={null}
      found={found}
      emptyText={emptyText}
      bar={bar(total)}
      tools={group === "all" && total > 0 && <span className="hint">{count(total, "item")}</span>}
      onEnd={() => hasNextPage && !isFetching && void fetchNextPage()}
    >
      {children}
    </Entries>
  );
};
