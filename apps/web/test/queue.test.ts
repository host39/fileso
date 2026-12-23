import { afterEach, expect, rs, test } from "@rstest/core";
import type { Place } from "@web/files/place";
import {
  addTransfers,
  cancel,
  clearAll,
  getTransfers,
  settle,
  type Transfer,
} from "@web/transfers/queue";

const target: Place = { device: null, share: "media", path: "Videos/clip.mp4" };
const from: Place = { device: null, share: "docs", path: "clip.mp4" };
const copy = { target, from, source: null, size: 3, overwrite: false };

type Request = { path: string; method: string; body: unknown };

/** Answers every request with what `answer` returns, and lists the requests. */
function serve(answer: (request: Request) => Response | Promise<Response>): Request[] {
  const requests: Request[] = [];
  rs.stubGlobal("fetch", async (url: string, init: RequestInit = {}) => {
    const body = init.body ? JSON.parse(String(init.body)) : null;
    const request = { path: String(url), method: init.method ?? "GET", body };
    requests.push(request);
    return answer(request);
  });
  return requests;
}

const taken = () =>
  Response.json({ error: "clip.mp4 already exists.", code: "ENTRY_EXISTS" }, { status: 409 });
const clip = {
  name: "clip.mp4",
  path: "Videos/clip.mp4",
  kind: "file",
  isLink: false,
  items: null,
  size: 3,
  modifiedAt: null,
  revision: "1",
};
const copied = () => Response.json({ data: { entry: clip, skipped: 0 } });

async function until(state: Transfer["state"]): Promise<Transfer> {
  await expect.poll(() => getTransfers()[0]?.state).toBe(state);
  const [transfer] = getTransfers();
  if (!transfer) throw new Error("no transfer");
  return transfer;
}

afterEach(() => {
  clearAll();
  rs.unstubAllGlobals();
});

test("a taken name waits for a decision, and replacing repeats the copy", async () => {
  const requests = serve(({ body }) =>
    (body as { overwrite?: boolean }).overwrite ? copied() : taken()
  );
  addTransfers([copy]);
  const { id } = await until("taken");
  expect(requests).toHaveLength(1);
  await settle(id, "replace");
  await until("finished");
  expect(requests).toHaveLength(2);
});

test("a copy that lost its connection is not repeated by itself", async () => {
  const requests = serve(() => Promise.reject(new TypeError("Failed to fetch")));
  addTransfers([copy]);
  const { message } = await until("failed");
  expect(message).toBe("The server cannot be reached.");
  expect(requests).toHaveLength(1);
});

test("only as many transfers run at once as the settings allow", async () => {
  serve(() => new Promise<Response>(() => {}));
  addTransfers([copy, copy, copy]);
  await until("running");
  expect(getTransfers().map(({ state }) => state)).toEqual(["running", "running", "waiting"]);
  await cancel(getTransfers()[0]?.id ?? 0);
  expect(getTransfers()).toHaveLength(2);
});
