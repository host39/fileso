import {
  detailsResponseSchema,
  type Sharing,
  type SharingStatus,
  sharingStatusSchema,
} from "@fileso/contracts";
import { useQuery } from "@tanstack/react-query";
import { fetchJson } from "@web/api/client";
import { queryClient } from "@web/api/queries";

const status = detailsResponseSchema(sharingStatusSchema);
const KEY = ["sharing"];

export function useSharing() {
  return useQuery({
    queryKey: KEY,
    queryFn: async ({ signal }) => (await fetchJson("/sharing", status, { signal })).data,
  });
}

export async function changeSharing(sharing: Sharing): Promise<SharingStatus> {
  const { data } = await fetchJson("/sharing", status, { method: "PUT", body: sharing });
  queryClient.setQueryData(KEY, data);
  void queryClient.invalidateQueries({ queryKey: ["devices"] });
  return data;
}
