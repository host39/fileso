import Button from "@web/components/Button/Button";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { useShell } from "@web/components/Shell/context";
import { KeptUploads } from "@web/routes/transfers/KeptUploads";
import { Section } from "@web/routes/transfers/Section";
import { TransferRow } from "@web/routes/transfers/TransferRow";
import {
  clearFinished,
  isActive,
  needsAttention,
  type Transfer,
  useTransfers,
} from "@web/transfers/queue";
import type { FC } from "react";

/** More rows would only slow the page down. */
const SHOWN = 100;

const TransfersPage: FC = () => {
  const { user } = useShell();
  const transfers = useTransfers();
  const finished = transfers.filter((transfer) => transfer.state === "finished").reverse();

  return (
    <>
      <PageTitle page="Transfers" />
      <header className="page-head">
        <div>
          <h1 className="page-title">Transfers</h1>
          <p className="hint mt-1 max-w-2xl">
            Uploads and copies keep going while you use other pages. Closing the browser tab stops
            uploads until you choose the file again. Your browser lists downloads itself.
          </p>
        </div>
        <Button icon="check" disabled={finished.length === 0} onClick={clearFinished}>
          Clear Finished
        </Button>
      </header>
      <div className="flex w-full max-w-[1130px] flex-col gap-4 p-4 sm:p-6">
        <Group title="Needs Attention" transfers={transfers.filter(needsAttention)} />
        <Group title="In Progress" transfers={transfers.filter(isActive)} />
        <KeptUploads isOwner={user !== null} />
        <Group title="Finished" transfers={finished} />
        {transfers.length === 0 && (
          <p className="hint">
            Nothing is being transferred. Drop files on a folder to upload them.
          </p>
        )}
      </div>
    </>
  );
};

const Group: FC<{ title: string; transfers: Transfer[] }> = ({ title, transfers }) =>
  transfers.length > 0 && (
    <Section title={title} count={transfers.length}>
      {transfers.slice(0, SHOWN).map((transfer) => (
        <TransferRow key={transfer.id} transfer={transfer} />
      ))}
      {transfers.length > SHOWN && (
        <li className="hint px-4 py-2.5">and {transfers.length - SHOWN} more</li>
      )}
    </Section>
  );

export default TransfersPage;
