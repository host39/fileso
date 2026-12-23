import Button from "@web/components/Button/Button";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { Info } from "@web/components/Popup/Info";
import { useShell } from "@web/components/Shell/context";
import { KeptRow, useKeptUploads } from "@web/routes/transfers/KeptUploads";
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
  const { kept, refresh } = useKeptUploads(user !== null);
  const stuck = transfers.filter(needsAttention);
  const active = transfers.filter(isActive);
  const finished = transfers.filter((transfer) => transfer.state === "finished").reverse();

  return (
    <div className="min-h-0 flex-1 overflow-y-auto pb-28">
      <PageTitle page="Transfers" />
      <header className="flex flex-wrap items-center gap-1 px-6 pt-4.5">
        <h1 className="page-title">Transfers</h1>
        <Info text="Uploads and copies go on while you use other pages. Closing the browser tab stops uploads until you choose the file again. Your browser lists downloads itself." />
        <Button
          icon="check"
          className="ml-auto"
          disabled={finished.length === 0}
          onClick={clearFinished}
        >
          Clear Finished
        </Button>
      </header>
      {stuck.length + kept.length > 0 && (
        <Section title="Needs Attention" count={stuck.length + kept.length}>
          <Rows transfers={stuck} />
          {kept.map((item) => (
            <KeptRow key={item.upload.id} {...item} onChange={refresh} />
          ))}
        </Section>
      )}
      {active.length > 0 && (
        <Section title="In Progress" count={active.length}>
          <Rows transfers={active} />
        </Section>
      )}
      {finished.length > 0 && (
        <Section title="Finished">
          <Rows transfers={finished} />
        </Section>
      )}
      {transfers.length + kept.length === 0 && (
        <p className="hint px-6 pt-6">
          Nothing is being transferred. Drop files on a folder to upload them.
        </p>
      )}
    </div>
  );
};

const Rows: FC<{ transfers: Transfer[] }> = ({ transfers }) => (
  <>
    {transfers.slice(0, SHOWN).map((transfer) => (
      <TransferRow key={transfer.id} transfer={transfer} />
    ))}
    {transfers.length > SHOWN && (
      <li className="hint px-6 py-2.5">and {transfers.length - SHOWN} more</li>
    )}
  </>
);

export default TransfersPage;
