// OPAQUE sign-in: the password never leaves the browser, not even as a hash the server could try
// to guess from. See https://github.com/atb00ker/rsauth/blob/main/docs/integration.md

import {
  type AccessTokenResponse,
  type AccessTokenScope,
  accessTokenListBodySchema,
  authRoutes,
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

export async function signIn(username: string, password: string): Promise<SignInResponse> {
  const opaque = await loadOpaque();
  const { clientLoginState, startLoginRequest } = opaque.client.startLogin({ password });
  const { data } = await fetchJson(authRoutes.opaqueLoginStart, opaqueLoginStartBodySchema, {
    method: "POST",
    body: { username, credentialRequest: startLoginRequest },
  });
  const login = opaque.client.finishLogin({
    clientLoginState,
    loginResponse: data.credentialResponse,
    password,
  });
  if (!login) throw new Error("The user name or the password is wrong.");
  const answer = await send(authRoutes.opaqueLoginFinish, {
    method: "POST",
    body: { login: data.login, credentialFinalization: login.finishLoginRequest },
  });
  if (answer.status === 202) {
    throw new Error("This account needs a second factor, which the web app does not support yet.");
  }
  return signInBodySchema.parse(await answer.json()).data;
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

export async function signOut(): Promise<void> {
  await send(authRoutes.logout, { method: "POST" });
}

export async function fetchAccessTokens(): Promise<AccessTokenResponse[]> {
  return (await fetchJson(authRoutes.accessTokens, accessTokenListBodySchema)).items;
}

export async function createAccessToken(
  name: string,
  scopes: AccessTokenScope[],
  expiresInDays: number
): Promise<CreatedAccessTokenResponse> {
  const body = { name, scopes, expiresInDays };
  const options = { method: "POST", body };
  return (await fetchJson(authRoutes.accessTokens, createdAccessTokenBodySchema, options)).data;
}

export async function revokeAccessToken(id: string): Promise<void> {
  await send(authRoutes.accessToken(id), { method: "DELETE" });
}
