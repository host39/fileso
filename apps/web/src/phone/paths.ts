import type { Group } from "@fileso/contracts";

const paths = {
  home: "/",
  folder: "/files/:share/*",
  group: "/groups/:group",
  groupOf: (group: Group) => `/groups/${group}`,
  search: "/search",
  cleanUp: "/clean-up",
  settings: "/settings",
};

export default paths;
