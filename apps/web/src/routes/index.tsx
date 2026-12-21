import "@web/assets/styles/main.css";
import { Shell } from "@web/components/Shell/Shell";
import DevicesPage from "@web/routes/devices/page";
import FilesPage from "@web/routes/files/page";
import NotFoundPage from "@web/routes/not-found/page";
import path from "@web/routes/path";
import SettingsPage from "@web/routes/settings/page";
import SignInPage from "@web/routes/sign-in/page";
import StartPage from "@web/routes/start/page";
import TransfersPage from "@web/routes/transfers/page";
import { Route, Routes } from "react-router-dom";

export function AppRouter() {
  return (
    <Routes>
      <Route path={path.signIn} element={<SignInPage />} />
      <Route element={<Shell />}>
        <Route path={path.home} element={<StartPage />} />
        <Route path={path.files} element={<FilesPage />} />
        <Route path={path.deviceFiles} element={<FilesPage />} />
        <Route path={path.devices} element={<DevicesPage />} />
        <Route path={path.device(":device")} element={<DevicesPage />} />
        <Route path={path.transfers} element={<TransfersPage />} />
        <Route path={path.settings} element={<SettingsPage />} />
      </Route>
      <Route path={path.notFound} element={<NotFoundPage />} />
    </Routes>
  );
}
