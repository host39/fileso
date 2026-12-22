import { type ErrorResponse, errorResponseSchema } from "@fileso/contracts";
import { getToken, setToken } from "@web/auth/token";
import { log } from "@web/logging";

type ResponseSchema<T> = {
  parse: (body: unknown) => T;
};

export class ApiError extends Error {
  constructor(
    readonly status: number,
    readonly body: ErrorResponse
  ) {
    super(body.error);
    this.name = "ApiError";
  }

  get code(): string | undefined {
    return this.body.code;
  }
}

/** The server, or the way to it, did not answer. Trying again can help. */
export function isConnectionProblem(error: unknown): boolean {
  if (error instanceof ApiError) return [408, 429, 502, 503, 504].includes(error.status);
  return error instanceof TypeError;
}

/** What to tell a person about a failure. */
export function describe(error: unknown): string {
  if (error instanceof ApiError) return error.message;
  if (isConnectionProblem(error)) return "The server cannot be reached.";
  return error instanceof Error ? error.message : "Something went wrong.";
}

export function requestHeaders(): Record<string, string> {
  const token = getToken();
  return token ? { Authorization: `Bearer ${token}` } : {};
}

/** What a proxy means when the server behind it is down or still starting. */
const NO_ANSWER = [502, 503, 504];

/** The error in an answer that is not a success. A session that ended signs out every screen. */
export function failure(status: number, text: string, path: string): ApiError {
  let body: ErrorResponse = {
    error: NO_ANSWER.includes(status)
      ? "The server is not answering. Try again in a moment."
      : `The server answered with status ${status}.`,
  };
  try {
    body = errorResponseSchema.parse(JSON.parse(text));
  } catch {
    // Not from Fileso, for example the page of a proxy.
  }
  log("warn", "web.api.request.failed", {
    path: path.split("?")[0],
    status,
    code: body.code,
    requestId: body.requestId,
  });
  if (status === 401 && body.code === "UNAUTHORIZED") setToken(null);
  return new ApiError(status, body);
}

export type RequestOptions = {
  method?: string;
  body?: unknown;
  headers?: Record<string, string>;
  signal?: AbortSignal;
};

let base = "/api";

/** The app on a phone reaches its own files under another address. */
export function setBase(address: string): void {
  base = address;
}

export function addressOf(path: string): string {
  return base + path;
}

/** Sends a request below `/api`. Resolves with any answer that is a success. */
export async function send(path: string, options: RequestOptions = {}): Promise<Response> {
  const headers: Record<string, string> = { ...requestHeaders(), ...options.headers };
  if (options.body !== undefined) headers["Content-Type"] = "application/json";
  const response = await fetch(addressOf(path), {
    method: options.method,
    headers,
    body: options.body === undefined ? undefined : JSON.stringify(options.body),
    signal: options.signal,
  });
  if (!response.ok) throw failure(response.status, await response.text(), path);
  return response;
}

export async function fetchJson<T>(
  path: string,
  schema: ResponseSchema<T>,
  options?: RequestOptions
): Promise<T> {
  const response = await send(path, options);
  return schema.parse(await response.json());
}
