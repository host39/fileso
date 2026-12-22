import { describe } from "@web/api/client";
import { notify } from "@web/state/notices";

/** Says so when something a person asked for fails. */
export function attempt(work: Promise<void>): Promise<void> {
  return work.catch((error: unknown) => notify("warning", "That Did Not Work", describe(error)));
}
