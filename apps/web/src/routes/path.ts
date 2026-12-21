const path = {
  home: "/",
  signIn: "/sign-in",
  files: "/files/:share/*",
  devices: "/devices",
  device: (id: string) => `/devices/${id}`,
  deviceFiles: "/devices/:device/files/:share/*",
  transfers: "/transfers",
  settings: "/settings",
  notFound: "*",
};

export default path;
