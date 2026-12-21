import type { AccessTokenResponse, AccessTokenScope } from "@fileso/contracts";
import { useQuery } from "@tanstack/react-query";
import { describe } from "@web/api/client";
import { queryClient } from "@web/api/queries";
import { createAccessToken, fetchAccessTokens, revokeAccessToken } from "@web/api/routes/auth";
import Button from "@web/components/Button/Button";
import { ConfirmDialog, FormError } from "@web/components/Dialog/ConfirmDialog";
import { Dialog } from "@web/components/Dialog/Dialog";
import { Secret } from "@web/components/Secret";
import { formatDay } from "@web/files/format";
import { type FC, type FormEvent, useId, useState } from "react";

const KEY = ["access tokens"];

/** Passwords for programs that cannot sign in: file managers and scripts. */
export const AccessTokens: FC = () => {
  const tokens = useQuery({ queryKey: KEY, queryFn: fetchAccessTokens });
  const [isCreating, setCreating] = useState(false);
  const [doomed, setDoomed] = useState<AccessTokenResponse | null>(null);
  return (
    <>
      <div className="flex flex-wrap items-center justify-between gap-3 px-4 py-3">
        <p className="hint max-w-lg">
          A token lets a file manager such as Dolphin, or a script, reach your files. Use it in
          place of the password.
        </p>
        <Button icon="plus" onClick={() => setCreating(true)}>
          New Token
        </Button>
      </div>
      {tokens.error && <p className="hint px-4 py-3">{describe(tokens.error)}</p>}
      {tokens.data?.map((token) => (
        <div
          key={token.id}
          className="flex flex-wrap items-center justify-between gap-3 px-4 py-2.5"
        >
          <div className="min-w-0">
            <p className="font-medium wrap-anywhere">{token.name}</p>
            <p className="hint">
              {token.scopes.includes("write") ? "Read and write" : "Read only"}. Ends{" "}
              {formatDay(token.expiresAt)}.{" "}
              {token.lastUsedAt ? `Last used ${formatDay(token.lastUsedAt)}.` : "Never used."}
            </p>
          </div>
          <Button variant="danger" onClick={() => setDoomed(token)}>
            Revoke
          </Button>
        </div>
      ))}
      {isCreating && <NewTokenDialog onClose={() => setCreating(false)} />}
      {doomed && (
        <ConfirmDialog
          title={`Revoke ${doomed.name}`}
          action="Revoke"
          onClose={() => setDoomed(null)}
          onConfirm={async () => {
            await revokeAccessToken(doomed.id);
            await queryClient.invalidateQueries({ queryKey: KEY });
          }}
        >
          <p>Programs that use this token lose access at once.</p>
        </ConfirmDialog>
      )}
    </>
  );
};

const NewTokenDialog: FC<{ onClose: () => void }> = ({ onClose }) => {
  const form = useId();
  const [error, setError] = useState<string | null>(null);
  const [token, setToken] = useState<string | null>(null);

  const submit = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    const data = new FormData(event.currentTarget);
    const scopes: AccessTokenScope[] =
      data.get("access") === "write" ? ["read", "write"] : ["read"];
    try {
      const created = await createAccessToken(
        String(data.get("name")).trim(),
        scopes,
        Number(data.get("days"))
      );
      setToken(created.token);
      await queryClient.invalidateQueries({ queryKey: KEY });
    } catch (caught) {
      setError(describe(caught));
    }
  };

  if (token) {
    return (
      <Dialog
        title="Your New Token"
        onClose={onClose}
        footer={
          <Button variant="main" onClick={onClose}>
            Done
          </Button>
        }
      >
        <p className="mb-3 rounded-md bg-warn-soft px-3 py-2 text-warn">
          Fileso shows this token only now. Whoever has it can use your files.
        </p>
        <Secret label="Token" text={token} />
        <Secret
          label="Address for Dolphin"
          text={`${location.origin.replace(/^http/, "webdav")}/dav/`}
        />
        <Secret
          label="Address for Thunar"
          text={`${location.origin.replace(/^http/, "dav")}/dav/`}
        />
        <p className="hint">Any user name works. The token is the password.</p>
      </Dialog>
    );
  }
  return (
    <Dialog
      title="New Token"
      className="max-w-[420px]"
      onClose={onClose}
      footer={
        <>
          <Button onClick={onClose}>Cancel</Button>
          <Button type="submit" form={form} variant="main">
            Create
          </Button>
        </>
      }
    >
      <form id={form} className="flex flex-col gap-3" onSubmit={submit}>
        <label>
          <span className="field-label">Name</span>
          <input
            required
            name="name"
            maxLength={64}
            autoComplete="off"
            placeholder="Dolphin on my laptop"
            className="field"
          />
        </label>
        <label>
          <span className="field-label">Access</span>
          <select name="access" className="field">
            <option value="read">Read only</option>
            <option value="write">Read and write</option>
          </select>
        </label>
        <label>
          <span className="field-label">Ends After</span>
          <select name="days" className="field" defaultValue="90">
            <option value="30">30 days</option>
            <option value="90">90 days</option>
            <option value="365">1 year</option>
          </select>
        </label>
        <FormError message={error} />
      </form>
    </Dialog>
  );
};
