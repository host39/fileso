import type { Group } from "@fileso/contracts";

const paths = {
  home: "/",
  /** Opens the storage of the phone. */
  files: "/files",
  network: "/network",
  folder: "/files/:share/*",
  remoteFolder: "/devices/:device/files/:share/*",
  /** The shares of a Fileso server or of a device behind it. */
  device: "/devices/:device",
  deviceOf: (device: string) => `/devices/${device}`,
  transfers: "/transfers",
  sharing: "/sharing",
  group: "/groups/:group",
  groupOf: (group: Group) => `/groups/${group}`,
  search: "/search",
  cleanUp: "/clean-up",
  settings: "/settings",
};

export default paths;
