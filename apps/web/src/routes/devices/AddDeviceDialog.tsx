import type { DeviceKind, RegisteredDevice } from "@fileso/contracts";
import { describe } from "@web/api/client";
import { queryClient, useDevices } from "@web/api/queries";
import { registerDevice } from "@web/api/routes/devices";
import Button from "@web/components/Button/Button";
import { FormError } from "@web/components/Dialog/ConfirmDialog";
import { Dialog } from "@web/components/Dialog/Dialog";
import { Icon } from "@web/components/Icon/Icon";
import { Secret } from "@web/components/Secret";
import { KIND_NAMES } from "@web/routes/devices/kinds";
import { type FC, type FormEvent, useId, useState } from "react";

const SHARES = `[[share]]
name = "inbox"
path = "/home/me/Inbox"
access = "read_write"`;

/** A phone adds itself, from the app. */
const KINDS: DeviceKind[] = ["desktop", "laptop", "server"];

/** Names the device, then shows its key once with what to do on the device. */
export const AddDeviceDialog: FC<{ onClose: () => void }> = ({ onClose }) => {
  const form = useId();
  const [error, setError] = useState<string | null>(null);
  const [added, setAdded] = useState<RegisteredDevice | null>(null);

  const submit = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    const form = new FormData(event.currentTarget);
    try {
      setAdded(await registerDevice(String(form.get("name")), form.get("kind") as DeviceKind));
      await queryClient.invalidateQueries({ queryKey: ["devices"] });
    } catch (caught) {
      setError(describe(caught));
    }
  };

  if (added) return <Instructions added={added} onClose={onClose} />;
  return (
    <Dialog
      title="Add Device"
      onClose={onClose}
      footer={
        <>
          <Button variant="bare" onClick={onClose}>
            Cancel
          </Button>
          <Button type="submit" form={form} variant="main">
            Add
          </Button>
        </>
      }
    >
      <form id={form} onSubmit={submit}>
        <label>
          <span className="field-label">Name</span>
          <input
            required
            name="name"
            maxLength={64}
            autoComplete="off"
            placeholder="Laptop"
            className="field"
          />
        </label>
        <fieldset className="mt-4">
          <legend className="field-label">Kind</legend>
          <div className="flex gap-2">
            {KINDS.map((kind, index) => (
              <label
                key={kind}
                className="flex h-20 flex-1 cursor-pointer flex-col items-center justify-center gap-1.5 rounded-xl border border-line font-medium has-checked:border-transparent has-checked:bg-accent-soft has-checked:text-accent-ink has-focus-visible:outline-2 has-focus-visible:outline-accent"
              >
                <input
                  type="radio"
                  name="kind"
                  value={kind}
                  defaultChecked={index === 0}
                  className="sr-only"
                />
                <Icon name={kind} size={22} />
                {KIND_NAMES[kind]}
              </label>
            ))}
          </div>
        </fieldset>
        <p className="hint mt-4">
          Adding a device shares nothing by itself. You choose the folders on the device.
        </p>
        <FormError message={error} />
      </form>
    </Dialog>
  );
};

const Instructions: FC<{ added: RegisteredDevice; onClose: () => void }> = ({ added, onClose }) => {
  const { device, key } = added;
  const devices = useDevices(true);
  const isOnline = devices.data?.some(({ id, online }) => id === device.id && online);
  return (
    <Dialog
      title={`Connect ${device.name}`}
      className="max-w-[620px]"
      onClose={onClose}
      footer={
        <Button variant="main" onClick={onClose}>
          Done
        </Button>
      }
    >
      <p className="notice-read-only mb-3">
        Fileso shows this key only now. If it gets lost, remove the device and add it again.
      </p>
      <Secret label="1. Save the key as /etc/fileso-device/key" text={key} />
      <Secret label="2. List the folders in /etc/fileso-device/shares.toml" text={SHARES} />
      <Secret
        label="3. Start the program"
        text={`FILESO_SERVER=${location.origin} \\
${location.protocol === "http:" ? "ALLOW_HTTP=true \\\n" : ""}DEVICE_KEY_FILE=/etc/fileso-device/key \\
SHARES_FILE=/etc/fileso-device/shares.toml \\
STATE_DIR=$HOME/.local/state/fileso-device \\
fileso-device`}
      />
      <p className="hint">
        The{" "}
        <a
          href="https://github.com/host39/fileso/blob/main/docs/devices.md"
          target="_blank"
          rel="noreferrer"
          className="underline"
        >
          guide
        </a>{" "}
        has the installation and a systemd service.
      </p>
      <p role="status" className="mt-3 rounded-xl bg-accent-soft px-3.5 py-2.5 text-accent-ink">
        {isOnline ? `${device.name} is connected.` : `Waiting for ${device.name} to connect.`}
      </p>
    </Dialog>
  );
};
