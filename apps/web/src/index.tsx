import { QueryClientProvider } from "@tanstack/react-query";
import { queryClient, refreshFolder } from "@web/api/queries";
import { followOtherTabs } from "@web/auth/token";
import { ErrorBoundary } from "@web/components/Error/ErrorBoundary";
import { Notices } from "@web/components/Notices";
import { parent } from "@web/files/place";
import { AppRouter } from "@web/routes";
import { applyAppearance } from "@web/state/settings";
import { guardClosing, onArrival } from "@web/transfers/queue";
import React from "react";
import ReactDOM from "react-dom/client";
import { BrowserRouter } from "react-router-dom";

applyAppearance();
followOtherTabs();
guardClosing();
onArrival((target) => {
  const folder = parent(target);
  if (folder) void refreshFolder(folder);
});

const container = document.getElementById("root");
if (container) {
  ReactDOM.createRoot(container).render(
    <React.StrictMode>
      <QueryClientProvider client={queryClient}>
        <BrowserRouter>
          <ErrorBoundary>
            <AppRouter />
            <Notices />
          </ErrorBoundary>
        </BrowserRouter>
      </QueryClientProvider>
    </React.StrictMode>
  );
}
