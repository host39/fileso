import { detailsResponseSchema, type ServerDto, serverSchema } from "@fileso/contracts";
import { fetchJson } from "@web/api/client";

const server = detailsResponseSchema(serverSchema);

export async function fetchServer(): Promise<ServerDto> {
  return (await fetchJson("/server", server)).data;
}
