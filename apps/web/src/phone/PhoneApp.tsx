import { setBase } from "@web/api/client";
import { queryClient } from "@web/api/queries";
import { useBackButton } from "@web/phone/back";
import { connect, onReturn } from "@web/phone/bridge";
import { TransferStrip } from "@web/phone/components/TransferStrip";
import { AccessPage } from "@web/phone/pages/AccessPage";
import { CleanUpPage } from "@web/phone/pages/CleanUpPage";
import { DevicePage } from "@web/phone/pages/DevicePage";
import { DevicesPage } from "@web/phone/pages/DevicesPage";
import { FolderPage } from "@web/phone/pages/FolderPage";
import { GroupPage, SearchPage } from "@web/phone/pages/GroupPage";
import { HomePage } from "@web/phone/pages/HomePage";
import { PhoneSettingsPage } from "@web/phone/pages/PhoneSettingsPage";
import { SharingPage } from "@web/phone/pages/SharingPage";
import { TransfersPage } from "@web/phone/pages/TransfersPage";
import paths from "@web/phone/paths";
import { type FC, useEffect, useState } from "react";
import { Navigate, Route, Routes } from "react-router-dom";

/** The app on a phone: its own files, and those of the servers it is connected to. */
export const PhoneApp: FC = () => {
  // `undefined` until the app answered, `null` while Android refuses access.
  const [address, setAddress] = useState<string | null>();
  const [error, setError] = useState<unknown>(null);
  useBackButton();

  useEffect(() => {
    // Access can be given or taken, and a card put in, while another app is in front.
    const refresh = async () => {
      try {
        const found = await connect();
        if (found) setBase(`${found}/api`);
        setAddress(found);
        void queryClient.invalidateQueries();
      } catch (caught) {
        setError(caught);
      }
    };
    void refresh();
    const listener = onReturn(refresh);
    return () => void listener.then((stop) => stop());
  }, []);

  if (error) return <p className="p-8 text-center">Fileso could not start: {String(error)}</p>;
  if (address === undefined) return null;
  if (address === null) return <AccessPage />;
  return (
    <div className="flex h-dvh flex-col [&>:first-child]:min-h-0 [&>:first-child]:flex-1">
      <Routes>
        <Route path={paths.home} element={<HomePage />} />
        <Route path={paths.folder} element={<FolderPage />} />
        <Route path={paths.remoteFolder} element={<FolderPage />} />
        <Route path={paths.device} element={<DevicePage />} />
        <Route path={paths.devices} element={<DevicesPage />} />
        <Route path={paths.transfers} element={<TransfersPage />} />
        <Route path={paths.sharing} element={<SharingPage />} />
        <Route path={paths.group} element={<GroupPage />} />
        <Route path={paths.search} element={<SearchPage />} />
        <Route path={paths.cleanUp} element={<CleanUpPage />} />
        <Route path={paths.settings} element={<PhoneSettingsPage />} />
        <Route path="*" element={<Navigate to={paths.home} replace />} />
      </Routes>
      <TransferStrip />
    </div>
  );
};
