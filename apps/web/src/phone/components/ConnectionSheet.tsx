import type { ConnectionDto, ConnectionKind, ConnectionRequest } from "@fileso/contracts";
import { ApiError, describe } from "@web/api/client";
import Button from "@web/components/Button/Button";
import { FormError } from "@web/components/Dialog/ConfirmDialog";
import { allowNetwork } from "@web/phone/bridge";
import { SheetFrame } from "@web/phone/components/Sheet";
import { KIND_NAMES, removeConnection, saveConnection, signInTo } from "@web/phone/connections";
import { Toggle } from "@web/routes/settings/fields";
import { type FC, type FormEvent, type InputHTMLAttributes, useState } from "react";

type ConnectionSheetProps = {
  /** The one to change, or `null` for a new one. */
  connection: ConnectionDto | null;
  onClose: () => void;
};

const TITLES = { add: "Add Connection", change: "Change Connection" };
const KINDS: ConnectionKind[] = ["fileso", "smb", "sftp", "ftp", "webdav"];
const PORTS: Partial<Record<ConnectionKind, number>> = { smb: 445, sftp: 22, ftp: 21 };

const READABLE = "Without encryption, others on the network can read the password and the files.";

/** What a server showed instead of something this phone trusts by itself. */
type Stranger = { fingerprint: string; changed: boolean };

/** Adds or changes a connection to another server. */
export const ConnectionSheet: FC<ConnectionSheetProps> = ({ connection, onClose }) => {
  const title = connection ? TITLES.change : TITLES.add;
  const [kind, setKind] = useState<ConnectionKind>(connection?.kind ?? "fileso");
  const [saves, setSaves] = useState(connection?.savesPassword ?? true);
  const [encrypted, setEncrypted] = useState(connection?.encrypted ?? true);
  const [error, setError] = useState<string | null>(null);
  const [stranger, setStranger] = useState<Stranger | null>(null);
  const [isBusy, setBusy] = useState(false);

  const submit = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    const request: ConnectionRequest = {
      ...readFields(kind, new FormData(event.currentTarget)),
      encrypted,
      savesPassword: saves,
      fingerprint: stranger?.fingerprint ?? null,
    };
    setError(null);
    setBusy(true);
    try {
      await allowNetwork();
      await (kind === "fileso" ? connectFileso : saveConnection)(connection?.id ?? null, request);
      onClose();
    } catch (caught) {
      const found = strangerOf(caught);
      setStranger(found);
      if (!found) setError(describe(caught));
      setBusy(false);
    }
  };

  return (
    <SheetFrame label={title} onClose={onClose}>
      <form className="px-4 pt-3" onSubmit={submit} onChange={() => setStranger(null)}>
        <h2 className="mb-3 text-xl font-medium">{title}</h2>
        {!connection && (
          <div className="-mx-4 mb-3 flex gap-2 overflow-x-auto px-4">
            {KINDS.map((one) => (
              <button
                key={one}
                type="button"
                aria-pressed={kind === one}
                className="chip h-9 aria-pressed:border-transparent aria-pressed:bg-accent-soft aria-pressed:text-accent-ink"
                onClick={() => {
                  setKind(one);
                  setStranger(null);
                  setError(null);
                }}
              >
                {one === "fileso" ? "Fileso Server" : KIND_NAMES[one]}
              </button>
            ))}
          </div>
        )}
        <Fields kind={kind} connection={connection} />
        {kind === "ftp" && (
          <Line label="Encrypt With TLS" isOn={encrypted} onChange={setEncrypted}>
            {!encrypted && READABLE}
          </Line>
        )}
        <Line
          label={kind === "fileso" ? "Stay Signed In" : "Save Password On This Phone"}
          isOn={saves}
          onChange={setSaves}
        />
        <FormError message={error} />
        {stranger && <StrangerWarning stranger={stranger} />}
        <div className="mt-3 flex gap-2.5">
          <Button className="h-12 flex-1 text-[15px]" onClick={onClose}>
            Cancel
          </Button>
          <Button
            type="submit"
            variant="main"
            disabled={isBusy}
            className="h-12 flex-1 text-[15px]"
          >
            {isBusy ? "Connecting" : stranger ? "Trust and Connect" : "Connect"}
          </Button>
        </div>
      </form>
    </SheetFrame>
  );
};

/** What differs between the kinds of servers. */
const Fields: FC<{ kind: ConnectionKind; connection: ConnectionDto | null }> = (props) => {
  const { kind, connection } = props;
  const isWeb = isWebKind(kind);
  const [isPlain, setPlain] = useState(isPlainAddress(connection?.address ?? ""));
  return (
    <>
      <Field label="Name" name="name" maxLength={64} defaultValue={connection?.name} />
      <div className="flex gap-2.5">
        <Field
          key={isWeb ? "web" : "host"}
          label={isWeb ? "Address" : "Host"}
          name="address"
          inputMode="url"
          placeholder={isWeb ? "https://files.example.com" : "192.168.1.20"}
          defaultValue={connection?.address}
          onChange={({ target }) => setPlain(isPlainAddress(target.value))}
        />
        {PORTS[kind] && (
          <Field
            key={kind}
            label="Port"
            name="port"
            type="number"
            min={1}
            max={65535}
            className="w-26 flex-none"
            defaultValue={connection?.port ?? PORTS[kind]}
          />
        )}
      </div>
      {isWeb && isPlain && <p className="-mt-1.5 mb-3 text-xs text-problem-ink">{READABLE}</p>}
      {kind === "smb" && (
        <Field label="Share" name="folder" placeholder="photos" defaultValue={connection?.folder} />
      )}
      {(kind === "sftp" || kind === "ftp") && (
        <Field
          label="Folder"
          name="folder"
          required={false}
          placeholder="Where the server starts"
          defaultValue={connection?.folder}
        />
      )}
      <div className="flex gap-2.5">
        <Field
          label="Username"
          name="user"
          required={kind === "sftp"}
          defaultValue={connection?.user}
        />
        <Field
          label="Password"
          name="password"
          type="password"
          required={kind === "fileso" && !connection}
          placeholder={connection && !connection.locked ? "Unchanged" : undefined}
        />
      </div>
      {kind === "fileso" && (
        <p className="hint mb-3 text-xs">
          Fileso only keeps an access token for this phone, not your password. With a second factor
          on the account, leave the user name empty and enter an access token from the server's
          settings as the password.
        </p>
      )}
    </>
  );
};

const StrangerWarning: FC<{ stranger: Stranger }> = ({ stranger }) => (
  <div role="alert" className="mt-3 rounded-xl bg-problem-soft px-3.5 py-2.5 text-problem-ink">
    <p>
      {stranger.changed
        ? "This server is not the one you connected to before. Someone may be in between, or it was set up again."
        : "This phone cannot tell whether this is really your server."}{" "}
      Compare this fingerprint with the one on the server before you go on.
    </p>
    <p className="mt-1.5 font-mono text-xs break-all select-text">{stranger.fingerprint}</p>
  </div>
);

type FieldProps = { label: string } & InputHTMLAttributes<HTMLInputElement>;

const Field: FC<FieldProps> = ({ label, className = "min-w-0 flex-1", ...input }) => (
  <label className={`mb-3 block ${className}`}>
    <span className="field-label">{label}</span>
    <input
      required
      autoComplete="off"
      autoCapitalize="none"
      spellCheck={false}
      className="field h-11 text-[15px]"
      {...input}
    />
  </label>
);

type LineProps = {
  label: string;
  isOn: boolean;
  onChange: (isOn: boolean) => void;
  children?: string | false;
};

const Line: FC<LineProps> = ({ label, isOn, onChange, children }) => (
  <div className="flex min-h-12 items-center justify-between gap-3">
    <span>
      {label}
      {children && <span className="block text-xs text-problem-ink">{children}</span>}
    </span>
    <Toggle label={label} isOn={isOn} onChange={onChange} />
  </div>
);

const isPlainAddress = (address: string) => /^\s*http:/i.test(address);

const isWebKind = (kind: ConnectionKind) => kind === "fileso" || kind === "webdav";

function readFields(kind: ConnectionKind, form: FormData) {
  const text = (name: string) => String(form.get(name) ?? "").trim();
  const address = text("address");
  return {
    kind,
    name: text("name"),
    address: isWebKind(kind) && !address.includes("://") ? `https://${address}` : address,
    port: Number(text("port")) || null,
    folder: text("folder"),
    user: text("user"),
    // Spaces around it can be part of it.
    password: String(form.get("password") ?? "") || null,
  };
}

function strangerOf(error: unknown): Stranger | null {
  if (!(error instanceof ApiError) || error.code !== "REMOTE_NOT_TRUSTED") return null;
  const { fingerprint, changed } = error.body.details ?? {};
  return typeof fingerprint === "string" ? { fingerprint, changed: changed === true } : null;
}

/** With a user name the password is of an account, and without one it is an access token. */
async function connectFileso(id: string | null, request: ConnectionRequest): Promise<void> {
  const { user, password } = request;
  if (!user || !password) {
    await saveConnection(id, request);
    return;
  }
  const saved = await saveConnection(id, { ...request, password: null });
  try {
    await signInTo(saved.id, user, password);
  } catch (error) {
    if (!id) await removeConnection(saved.id);
    throw error;
  }
}
