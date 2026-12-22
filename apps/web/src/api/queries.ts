import { QueryClient, queryOptions, useQuery } from "@tanstack/react-query";
import { isConnectionProblem } from "@web/api/client";
import { fetchDevices } from "@web/api/routes/devices";
import { fetchFolder, fetchShares } from "@web/api/routes/files";
import type { Place } from "@web/files/place";

export const queryClient = new QueryClient({
  defaultOptions: {
    queries: {
      staleTime: 5000,
      retry: (failures, error) => failures < 2 && isConnectionProblem(error),
    },
  },
});

const folderKey = ({ device, share, path }: Place) => ["folder", device, share, path];

export function sharesQuery(device: string | null) {
  return queryOptions({
    queryKey: ["shares", device],
    queryFn: ({ signal }) => fetchShares(device, signal),
  });
}

export function folderQuery(folder: Place) {
  return queryOptions({
    queryKey: folderKey(folder),
    queryFn: ({ signal }) => fetchFolder(folder, signal),
  });
}

export function refreshFolder(folder: Place): Promise<void> {
  return queryClient.invalidateQueries({ queryKey: folderKey(folder) });
}

/** The devices, kept up to date because they come and go. */
export function useDevices(isOwner: boolean) {
  return useQuery({
    queryKey: ["devices"],
    queryFn: () => fetchDevices(),
    refetchInterval: 15_000,
    enabled: isOwner,
  });
}
