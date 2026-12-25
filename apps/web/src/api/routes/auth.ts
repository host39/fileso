// OPAQUE sign-in: the password never leaves the browser, not even as a hash the server could try
// to guess from. See https://github.com/atb00ker/rsauth/blob/main/docs/integration.md

import {
  type AccessTokenResponse,
  type AccessTokenScope,
  accessTokenListBodySchema,
  authRoutes,
  bindToServer,
  type CreatedAccessTokenResponse,
  createdAccessTokenBodySchema,
  opaqueLoginStartBodySchema,
  opaqueRegisterStartBodySchema,
  type SetupStatusResponse,
  type SignInResponse,
  setupStatusBodySchema,
  signInBodySchema,
  type UserResponse,
  userBodySchema,
} from "@fileso/contracts";
import { fetchJson, send } from "@web/api/client";
import { deviceToken, keepDeviceToken } from "@web/auth/device";

/** Which server to ask, as whom. By default the one the page is from, with the page's session. */
export type Account = { base: string; token: string | null };

const HERE: Account = { base: "", token: null };

/** `origin` is where people open the server that `base` leads to. */
export type Server = { base: string; origin: string };

function bearer({ token }: Account): Record<string, string> {
  return token ? { Authorization: `Bearer ${token}` } : {};
}

/** Half a megabyte that only signing in needs. */
async function loadOpaque(): Promise<typeof import("@serenity-kit/opaque")> {
  const opaque = await import("@serenity-kit/opaque");
  await opaque.ready;
  return opaque;
}

export async function fetchSetup(): Promise<SetupStatusResponse> {
  return (await fetchJson(authRoutes.setup, setupStatusBodySchema)).data;
}

export async function fetchMe(): Promise<UserResponse> {
  return (await fetchJson(authRoutes.me, userBodySchema)).data;
}

export async function signIn(
  username: string,
  password: string,
  { base, origin }: Server = { base: "", origin: location.origin }
): Promise<SignInResponse> {
  const opaque = await loadOpaque();
  const { clientLoginState, startLoginRequest } = opaque.client.startLogin({ password });
  const start = base + authRoutes.opaqueLoginStart;
  const { data } = await fetchJson(start, opaqueLoginStartBodySchema, {
    method: "POST",
    body: {
      username,
      credentialRequest: startLoginRequest,
      device: deviceToken(origin, username),
    },
  });
  const login = opaque.client.finishLogin({
    clientLoginState,
    loginResponse: data.credentialResponse,
    password,
  });
  if (!login) throw new Error("The user name or the password is wrong.");
  const answer = await send(base + authRoutes.opaqueLoginFinish, {
    method: "POST",
    body: {
      login: data.login,
      credentialFinalization: login.finishLoginRequest,
      // Made for this server, so that no other can pass the sign-in on.
      serverProof: await bindToServer(origin, login.sessionKey),
    },
  });
  if (answer.status === 202) {
    throw new Error("This account needs a second factor, which Fileso cannot ask for yet.");
  }
  const signedIn = signInBodySchema.parse(await answer.json()).data;
  keepDeviceToken(origin, username, signedIn.device);
  return signedIn;
}

export type NewAccount = {
  username: string;
  password: string;
  setupToken: string;
};

/** Creates the first account, which owns the server. */
export async function register(account: NewAccount): Promise<SignInResponse> {
  const { username, password, setupToken } = account;
  const opaque = await loadOpaque();
  const { clientRegistrationState, registrationRequest } = opaque.client.startRegistration({
    password,
  });
  const { data } = await fetchJson(authRoutes.opaqueRegisterStart, opaqueRegisterStartBodySchema, {
    method: "POST",
    body: { username, registrationRequest },
  });
  const { registrationRecord } = opaque.client.finishRegistration({
    clientRegistrationState,
    registrationResponse: data.registrationResponse,
    password,
  });
  const answer = await fetchJson(authRoutes.opaqueRegisterFinish, signInBodySchema, {
    method: "POST",
    body: {
      registration: data.registration,
      displayName: username,
      setupToken,
      registrationRecord,
    },
  });
  return answer.data;
}

export async function signOut(account = HERE): Promise<void> {
  await send(account.base + authRoutes.logout, { method: "POST", headers: bearer(account) });
}

export async function fetchAccessTokens(): Promise<AccessTokenResponse[]> {
  return (await fetchJson(authRoutes.accessTokens, accessTokenListBodySchema)).items;
}

export async function createAccessToken(
  name: string,
  scopes: AccessTokenScope[],
  expiresInDays: number,
  account = HERE
): Promise<CreatedAccessTokenResponse> {
  const body = { name, scopes, expiresInDays };
  const options = { method: "POST", body, headers: bearer(account) };
  const path = account.base + authRoutes.accessTokens;
  return (await fetchJson(path, createdAccessTokenBodySchema, options)).data;
}

export async function revokeAccessToken(id: string): Promise<void> {
  await send(authRoutes.accessToken(id), { method: "DELETE" });
}
