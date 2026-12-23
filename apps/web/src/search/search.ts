import type { DeviceDto, EntryDto, ShareDto } from "@fileso/contracts";
import { useQueries } from "@tanstack/react-query";
import { isConnectionProblem } from "@web/api/client";
import { sharesQuery } from "@web/api/queries";
import { searchFolder } from "@web/api/routes/files";
import type { Place } from "@web/files/place";
import { arrange, PLAIN_VIEW, type View } from "@web/files/view";

/** The server, with `null` as its id, or a device. */
export type Machine = { id: string | null; name: string; online: boolean };

export type Hit = { place: Place; entry: EntryDto };

export type Results = {
  groups: { machine: Machine; hits: Hit[] }[];
  /** Machines that did not answer. */
  missing: Machine[];
  isSearching: boolean;
  /** Whether every folder was looked at. */
  isComplete: boolean;
};

export function machines(server: string, devices: readonly DeviceDto[]): Machine[] {
  return [
    { id: null, name: server, online: true },
    ...devices.map(({ id, name, online }) => ({ id, name, online })),
  ];
}

/** Looks in every share of `where`, or in `folder` only. */
export function useSearch(
  text: string,
  where: readonly Machine[],
  folder: Place | null,
  filter: Pick<View, "family" | "days">
): Results {
  const isOn = text.trim().length > 1;
  const online = where.filter((machine) => machine.online);
  const shares = useQueries({
    queries: online.map((machine) => ({
      ...sharesQuery(machine.id),
      enabled: isOn && folder === null,
    })),
  });
  const targets: { machine: Machine; place: Place }[] = folder
    ? online
        .filter((machine) => machine.id === folder.device)
        .map((machine) => ({ machine, place: folder }))
    : online.flatMap((machine, index) =>
        (shares[index]?.data ?? []).map(({ name }: ShareDto) => ({
          machine,
          place: { device: machine.id, share: name, path: "" },
        }))
      );
  const found = useQueries({
    queries: targets.map(({ place }) => ({
      queryKey: ["search", place, text],
      queryFn: ({ signal }: { signal: AbortSignal }) => searchFolder(place, text, signal),
      enabled: isOn,
      staleTime: 30_000,
    })),
  });

  const now = Date.now();
  const view = { ...PLAIN_VIEW, ...filter };
  const groups = online.map((machine) => ({
    machine,
    hits: targets.flatMap(({ machine: owner, place }, index) =>
      owner.id === machine.id
        ? arrange(found[index]?.data?.items ?? [], view, now).map((entry) => ({
            entry,
            place: { ...place, path: entry.path },
          }))
        : []
    ),
  }));
  const isLost = (machine: Machine, index: number) =>
    isConnectionProblem(shares[index]?.error) ||
    targets.some(({ machine: owner }, at) => owner.id === machine.id && found[at]?.error);
  return {
    groups: groups.filter(({ hits }) => hits.length > 0),
    missing: [...where.filter((machine) => !machine.online), ...online.filter(isLost)],
    isSearching: [...shares, ...found].some((query) => query.isFetching && query.isPending),
    isComplete: found.every((query) => query.data?.complete !== false),
  };
}
