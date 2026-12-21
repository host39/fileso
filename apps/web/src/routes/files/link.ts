import type { EntryDto } from "@fileso/contracts";
import { useQuery } from "@tanstack/react-query";
import { fetchLink } from "@web/api/routes/files";
import type { Place } from "@web/files/place";

/** An address the browser can load `entry` from, for a picture or a player. */
export function useLink(place: Place, entry: EntryDto, enabled = true) {
  const { device, share, path } = place;
  const { data, error } = useQuery({
    queryKey: ["link", device, share, path, entry.revision],
    queryFn: () => fetchLink(place),
    staleTime: 60 * 60 * 1000,
    enabled,
  });
  return { url: data, error };
}
