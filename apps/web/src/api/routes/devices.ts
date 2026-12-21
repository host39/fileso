import {
  type DeviceDto,
  detailsResponseSchema,
  deviceSchema,
  listResponseSchema,
  type RegisteredDevice,
  registeredDeviceSchema,
} from "@fileso/contracts";
import { fetchJson, send } from "@web/api/client";

const devices = listResponseSchema(deviceSchema);
const registered = detailsResponseSchema(registeredDeviceSchema);

export async function fetchDevices(): Promise<DeviceDto[]> {
  return (await fetchJson("/devices", devices)).items;
}

export async function registerDevice(name: string): Promise<RegisteredDevice> {
  return (await fetchJson("/devices", registered, { method: "POST", body: { name } })).data;
}

export async function removeDevice(id: string): Promise<void> {
  await send(`/devices/${id}`, { method: "DELETE" });
}
