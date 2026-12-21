import type { UserResponse } from "@fileso/contracts";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { ApiError } from "@web/api/client";
import { fetchMe, signOut } from "@web/api/routes/auth";
import { fetchShares } from "@web/api/routes/files";
import { getToken, setToken, useToken } from "@web/auth/token";
import { log } from "@web/logging";
import { clearAll } from "@web/transfers/queue";

export type Session =
  | { status: "loading" }
  | { status: "signed out" }
  /** No account, but on a network that some shares are open to. */
  | { status: "neighbor" }
  | { status: "signed in"; user: UserResponse }
  | { status: "unreachable"; error: Error; retry: () => void };

export function useSession(): Session {
  const token = useToken();
  const me = useQuery({ queryKey: ["me", token], queryFn: fetchMe, enabled: token !== null });
  const open = useQuery({
    queryKey: ["open shares"],
    queryFn: () => fetchShares(null),
    enabled: token === null,
  });
  if (token !== null) {
    if (me.data) return { status: "signed in", user: me.data };
    if (me.error) return { status: "unreachable", error: me.error, retry: me.refetch };
    return { status: "loading" };
  }
  if (open.data) return { status: "neighbor" };
  if (open.error instanceof ApiError && open.error.status === 401) return { status: "signed out" };
  if (open.error) return { status: "unreachable", error: open.error, retry: open.refetch };
  return { status: "loading" };
}

/** Ends the session on the server and forgets everything this page knows. */
export function useSignOut(): () => Promise<void> {
  const client = useQueryClient();
  return async () => {
    clearAll();
    try {
      await signOut();
    } catch (error) {
      // The session still ends here. On the server it expires by itself.
      log("warn", "web.auth.sign-out.failed", { reason: String(error) });
    }
    if (getToken()) setToken(null);
    client.clear();
  };
}
