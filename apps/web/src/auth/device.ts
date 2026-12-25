// What a server knows this device by after a password sign-in. Attempts that send it have a lockout
// of their own, so a stranger who guesses cannot lock the person out here. It opens nothing by
// itself, and it stays after signing out.

import { readItem, writeItem } from "@web/state/storage";

const key = (origin: string, username: string) =>
  `fileso.device:${origin}:${username.toLowerCase()}`;

export function deviceToken(origin: string, username: string): string | undefined {
  return readItem(key(origin, username)) ?? undefined;
}

export function keepDeviceToken(
  origin: string,
  username: string,
  token: string | null | undefined
): void {
  if (token) writeItem(key(origin, username), token);
}
