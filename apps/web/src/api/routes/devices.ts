import {
  type DeviceDto,
  type DeviceKind,
  detailsResponseSchema,
  deviceSchema,
  listResponseSchema,
  type RegisteredDevice,
  registeredDeviceSchema,
} from "@fileso/contracts";
import { fetchJson, send } from "@web/api/client";

const devices = listResponseSchema(deviceSchema);
const registered = detailsResponseSchema(registeredDeviceSchema);

/** The devices of a server, by default of the one the page is from. */
export async function fetchDevices(base = ""): Promise<DeviceDto[]> {
  return (await fetchJson(`${base}/devices`, devices)).items;
}

export async function registerDevice(name: string, kind: DeviceKind): Promise<RegisteredDevice> {
  const body = { name, kind };
  return (await fetchJson("/devices", registered, { method: "POST", body })).data;
}

export async function removeDevice(id: string): Promise<void> {
  await send(`/devices/${id}`, { method: "DELETE" });
}
