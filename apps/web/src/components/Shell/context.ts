import type { UserResponse } from "@fileso/contracts";
import { useOutletContext } from "react-router-dom";

export type ShellContext = {
  /** `null` for someone on the local network without an account. */
  user: UserResponse | null;
};

export function useShell(): ShellContext {
  return useOutletContext<ShellContext>();
}
