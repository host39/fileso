import { useQuery } from "@tanstack/react-query";
import { describe } from "@web/api/client";
import { sharesQuery } from "@web/api/queries";
import { Card, Section } from "@web/phone/components/Card";
import { ConnectionMenu } from "@web/phone/components/ConnectionMenu";
import { PasteBar } from "@web/phone/components/PasteBar";
import { Shares } from "@web/phone/components/Shares";
import { BarButton, TopBar } from "@web/phone/components/TopBar";
import { useConnections, useNames } from "@web/phone/connections";
import { type FC, useState } from "react";
import { useParams } from "react-router-dom";

/** The shares of a Fileso server, or of a device behind one. */
export const DevicePage: FC = () => {
  const { device = "" } = useParams();
  const names = useNames();
  const { data: connections } = useConnections();
  const { data: shares = [], error, isPending } = useQuery(sharesQuery(device));
  const [isOpen, setOpen] = useState(false);
  const connection = connections?.find(({ id }) => id === device);
  return (
    <div className="flex h-full flex-col">
      <TopBar title={names.device(device)} subtitle={connection?.address ?? "My Devices"}>
        {connection && <BarButton icon="more" label="More Options" onClick={() => setOpen(true)} />}
      </TopBar>
      <main className="min-h-0 flex-1 overflow-y-auto">
        {shares.length > 0 ? (
          <Section title="Shares">
            <Card>
              <Shares device={device} shares={shares} />
            </Card>
          </Section>
        ) : (
          <p className="hint p-6 text-center">
            {error ? describe(error) : isPending ? "Asking for the shares." : "Nothing is shared."}
          </p>
        )}
      </main>
      <PasteBar folder={null} present={[]} />
      {isOpen && connection && (
        <ConnectionMenu connection={connection} onClose={() => setOpen(false)} />
      )}
    </div>
  );
};
