import type { UploadDto } from "@fileso/contracts";
import { useQueries } from "@tanstack/react-query";
import { describe } from "@web/api/client";
import { useDevices } from "@web/api/queries";
import { fetchFolder } from "@web/api/routes/files";
import { cancelUpload, fetchUploads, finishUpload } from "@web/api/routes/uploads";
import Button from "@web/components/Button/Button";
import { formatProgress, formatSize } from "@web/files/format";
import { child, freeName, label, nameOf, type Place, parent } from "@web/files/place";
import { Row } from "@web/routes/transfers/Row";
import { Section } from "@web/routes/transfers/Section";
import { notify } from "@web/state/notices";
import { resumeUpload, useTransfers } from "@web/transfers/queue";
import { fileSource } from "@web/transfers/source";
import { type FC, useRef } from "react";

type Kept = { upload: UploadDto; target: Place };

/** Uploads the server still holds that this page is not sending, for example after a reload. */
export const KeptUploads: FC<{ isOwner: boolean }> = ({ isOwner }) => {
  const own = new Set(useTransfers().map((transfer) => transfer.upload));
  const devices = useDevices(isOwner);
  const online = (devices.data ?? []).filter((device) => device.online).map(({ id }) => id);
  const { kept, refresh } = useQueries({
    queries: [null, ...online].map((device) => ({
      queryKey: ["uploads", device],
      queryFn: async () => (await fetchUploads(device)).map((upload) => toKept(device, upload)),
      refetchInterval: 10_000,
    })),
    combine: (results) => ({
      kept: results.flatMap((result) => result.data ?? []),
      refresh: () => {
        for (const result of results) void result.refetch();
      },
    }),
  });
  const shown = kept.filter(({ upload }) => upload.status !== "finished" && !own.has(upload.id));
  if (shown.length === 0) return null;
  return (
    <Section title="Not Sending from This Page" count={shown.length}>
      {shown.map((item) => (
        <KeptRow key={item.upload.id} {...item} onChange={refresh} />
      ))}
    </Section>
  );
};

function toKept(device: string | null, upload: UploadDto): Kept {
  return { upload, target: { device, share: upload.share, path: upload.path } };
}

const KeptRow: FC<Kept & { onChange: () => void }> = ({ upload, target, onChange }) => {
  const chooser = useRef<HTMLInputElement>(null);
  const { id, received, size, status, problem } = upload;
  const { device } = target;
  const name = nameOf(target);
  const folder = parent(target);

  const attempt = async (work: () => Promise<void>) => {
    try {
      await work();
    } catch (error) {
      notify("warning", "That Did Not Work", describe(error));
    }
    onChange();
  };

  const choose = (file: File | undefined) => {
    if (!file) return;
    if (file.size !== size) {
      notify(
        "warning",
        "Another File",
        `The upload is for a file of ${formatSize(size)}, and ${file.name} has ${formatSize(file.size)}.`
      );
      return;
    }
    resumeUpload(id, target, fileSource(file));
  };

  const keepBoth = async () => {
    if (!folder) return;
    const names = new Set((await fetchFolder(folder)).map((entry) => entry.name));
    await finishUpload(device, id, child(folder, freeName(name, names)).path, false);
  };

  return (
    <Row
      icon="upload"
      name={name}
      route={`upload to ${label(folder ?? target)}`}
      progress={formatProgress(received, size)}
      value={size > 0 ? received / size : 0}
      isStuck
      message={
        status === "blocked"
          ? (problem?.message ?? "The file could not be stored.")
          : `The server keeps what arrived. Choose ${name} again to go on from ${formatSize(received)}, unless another page is still sending it.`
      }
    >
      {status === "blocked" ? (
        <>
          <Button variant="main" onClick={() => attempt(keepBoth)}>
            Keep Both
          </Button>
          <Button
            variant="danger"
            onClick={() => attempt(() => finishUpload(device, id, target.path, true))}
          >
            Replace
          </Button>
        </>
      ) : (
        <Button icon="upload" variant="main" onClick={() => chooser.current?.click()}>
          Choose File Again
        </Button>
      )}
      <Button icon="close" onClick={() => attempt(() => cancelUpload(device, id))}>
        Cancel
      </Button>
      <input
        ref={chooser}
        type="file"
        hidden
        onChange={(event) => choose(event.target.files?.[0])}
      />
    </Row>
  );
};
