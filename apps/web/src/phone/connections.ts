import {
  type ConnectionDto,
  type ConnectionKind,
  type ConnectionRequest,
  connectionSchema,
  type DeviceKind,
  detailsResponseSchema,
  listResponseSchema,
} from "@fileso/contracts";
import { useQueries, useQuery } from "@tanstack/react-query";
import { fetchJson, send } from "@web/api/client";
import { queryClient, sharesQuery } from "@web/api/queries";
import { createAccessToken, signIn, signOut } from "@web/api/routes/auth";
import { fetchDevices } from "@web/api/routes/devices";
import { nameOf, type Place, parent, shareTitle } from "@web/files/place";
import { useStorages } from "@web/phone/library";

const connections = listResponseSchema(connectionSchema);
const connection = detailsResponseSchema(connectionSchema);

/** The one share of a server that is not a Fileso. */
export const ONLY_SHARE = "files";
/** As long as rsauth allows. */
const TOKEN_DAYS = 365;

export const KIND_NAMES: Record<ConnectionKind, string> = {
  fileso: "Fileso",
  smb: "SMB",
  sftp: "SFTP",
  ftp: "FTP",
  webdav: "WebDAV",
};

export function useConnections() {
  return useQuery({
    queryKey: ["connections"],
    queryFn: async ({ signal }) => (await fetchJson("/connections", connections, { signal })).items,
  });
}

/** Adds a connection, or changes the one with `id`. The server is tried first. */
export async function saveConnection(
  id: string | null,
  request: ConnectionRequest
): Promise<ConnectionDto> {
  const options = { method: id ? "PUT" : "POST", body: request };
  const saved = await fetchJson(id ? `/connections/${id}` : "/connections", connection, options);
  void queryClient.invalidateQueries();
  return saved.data;
}

export async function removeConnection(id: string): Promise<void> {
  await send(`/connections/${id}`, { method: "DELETE" });
  void queryClient.invalidateQueries();
}

/**
 * Signs in to a Fileso server. The phone keeps an access token of its own, which can be revoked
 * there, and never the password.
 */
export async function signInTo(
  { id, address }: ConnectionDto,
  username: string,
  password: string
): Promise<void> {
  const base = `/devices/${id}`;
  const server = { base, origin: new URL(address).origin };
  const { token } = await signIn(username, password, server);
  const account = { base, token };
  const name = `Fileso on ${phoneModel()}`;
  const created = await createAccessToken(name, ["read", "write"], TOKEN_DAYS, account);
  await send(`/connections/${id}/password`, { method: "PUT", body: { password: created.token } });
  void queryClient.invalidateQueries();
  // It would end by itself, only later.
  await signOut(account).catch(() => {});
}

/** `Pixel 8`, from what a web view tells about itself. */
export function phoneModel(agent = navigator.userAgent): string {
  return /Android [^;]+; ([^;)]+?)(?: Build|;|\))/.exec(agent)?.[1] ?? "My Phone";
}

/** A device of the owner, behind one of the Fileso servers. */
export type Peer = {
  id: string;
  name: string;
  kind: DeviceKind;
  online: boolean;
  server: ConnectionDto;
};

/** The devices of every Fileso server. `id` works wherever a device does. */
export function usePeers(): Peer[] {
  const { data = [] } = useConnections();
  const servers = data.filter(({ kind, locked }) => kind === "fileso" && !locked);
  return useQueries({
    queries: servers.map((server) => ({
      queryKey: ["devices", server.id],
      queryFn: () => fetchDevices(`/devices/${server.id}`),
      refetchInterval: 15_000,
    })),
    combine: (results) =>
      results.flatMap(({ data: devices = [] }, index) => {
        const server = servers[index];
        if (!server) return [];
        return devices.map(({ id, name, kind, online }) => ({
          id: `${server.id}.${id}`,
          name,
          kind,
          online,
          server,
        }));
      }),
  });
}

/** Whether a Fileso server answers, and with how many shares. */
export function useServerStates(servers: readonly ConnectionDto[]) {
  return useQueries({
    queries: servers.map(({ id }) => ({ ...sharesQuery(id), refetchInterval: 30_000 })),
  });
}

export type Names = {
  device: (device: string | null) => string;
  /** The share, or for a server without any, the server. */
  share: (place: Place) => string;
  /** `Home Server › Photos › 2015` */
  route: (place: Place) => string;
};

/** What a person calls the places files are in. */
export function useNames(): Names {
  const { data: storages = [] } = useStorages();
  const { data: servers = [] } = useConnections();
  const peers = usePeers();
  const device = (id: string | null) =>
    id === null
      ? "This Phone"
      : ([...servers, ...peers].find((known) => known.id === id)?.name ?? "Unknown Device");
  const isOnly = ({ device: id }: Place) =>
    servers.some((server) => server.id === id && server.kind !== "fileso");
  const share = (place: Place) => {
    if (place.device === null) {
      return storages.find((storage) => storage.share === place.share)?.name ?? place.share;
    }
    return isOnly(place) ? device(place.device) : shareTitle(place.share);
  };
  const route = (place: Place) => {
    const start = place.device === null || isOnly(place) ? [] : [device(place.device)];
    return [...start, share(place), ...place.path.split("/").filter(Boolean)].join(" › ");
  };
  return { device, share, route };
}

/** The folder something is in, for people. */
export function folderName(place: Place, names: Names): string {
  const folder = parent(place) ?? place;
  return folder.path ? nameOf(folder) : names.share(folder);
}

/** Whether files can be changed here. Asks only servers that have such shares. */
export function useReadOnly(place: Place | null): boolean {
  const device = place?.device ?? null;
  const { data = [] } = useQuery({ ...sharesQuery(device), enabled: device !== null });
  return data.some(({ name, access }) => name === place?.share && access === "read_only");
}
