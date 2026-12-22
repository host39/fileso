import type { Group } from "@fileso/contracts";

const paths = {
  home: "/",
  folder: "/files/:share/*",
  remoteFolder: "/devices/:device/files/:share/*",
  /** The shares of a Fileso server or of a device behind it. */
  device: "/devices/:device",
  deviceOf: (device: string) => `/devices/${device}`,
  devices: "/devices",
  transfers: "/transfers",
  sharing: "/sharing",
  group: "/groups/:group",
  groupOf: (group: Group) => `/groups/${group}`,
  search: "/search",
  cleanUp: "/clean-up",
  settings: "/settings",
};

export default paths;
