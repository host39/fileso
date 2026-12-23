import { useQuery } from "@tanstack/react-query";
import { sharesQuery } from "@web/api/queries";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { useShell } from "@web/components/Shell/context";
import { folderUrl } from "@web/files/place";
import { useSettings } from "@web/state/settings";
import type { FC } from "react";
import { Navigate } from "react-router-dom";

/** Goes to the last folder or the first share. */
const StartPage: FC = () => {
  const { user } = useShell();
  const { openOnStart, lastFolder } = useSettings();
  const shares = useQuery(sharesQuery(null));

  if (openOnStart === "last" && lastFolder) return <Navigate to={lastFolder} replace />;
  const [first] = shares.data ?? [];
  if (first) {
    return <Navigate to={folderUrl({ device: null, share: first.name, path: "" })} replace />;
  }
  return (
    <section className="m-auto max-w-md p-6 text-center">
      <PageTitle />
      <h1 className="page-title">
        {shares.error ? "Files Are Not Available" : "Nothing Shared Yet"}
      </h1>
      <p className="hint mt-2">
        {shares.isPending
          ? "Looking for shares."
          : (shares.error?.message ??
            (user
              ? "List the folders to share in the server's shares file and restart the server. You can also add a device under Manage Devices."
              : "Sign in to see more."))}
      </p>
    </section>
  );
};

export default StartPage;
