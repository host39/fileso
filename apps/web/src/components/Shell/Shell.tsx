import { describe } from "@web/api/client";
import { useSession } from "@web/auth/session";
import Button from "@web/components/Button/Button";
import { CenteredPage } from "@web/components/Layout/CenteredPage";
import type { ShellContext } from "@web/components/Shell/context";
import { Shortcuts } from "@web/components/Shell/Shortcuts";
import { Sidebar } from "@web/components/Shell/Sidebar";
import { TopBar } from "@web/components/Shell/TopBar";
import { TransferPanel } from "@web/components/Shell/TransferPanel";
import { DefaultLoading } from "@web/components/Suspense/DefaultLoading";
import SignInPage from "@web/routes/sign-in/page";
import { Search } from "@web/search/Search";
import { type FC, useState } from "react";
import { Outlet } from "react-router-dom";

/** The search on top, the places on the left and a page beside them. */
export const Shell: FC = () => {
  const session = useSession();
  const [isMenuOpen, setMenuOpen] = useState(false);

  if (session.status === "loading") return <DefaultLoading />;
  if (session.status === "signed out") return <SignInPage />;
  if (session.status === "unreachable") {
    return (
      <CenteredPage>
        <h1 className="page-title">Fileso Cannot Be Reached</h1>
        <p className="hint my-3">{describe(session.error)}</p>
        <Button variant="main" icon="retry" onClick={session.retry}>
          Try Again
        </Button>
      </CenteredPage>
    );
  }

  const context: ShellContext = {
    user: session.status === "signed in" ? session.user : null,
  };
  const closeMenu = () => setMenuOpen(false);

  return (
    <div className="flex h-dvh flex-col">
      <TopBar user={context.user} isMenuOpen={isMenuOpen} onMenu={() => setMenuOpen(!isMenuOpen)} />
      <div className="flex min-h-0 flex-1">
        <div
          className={`${isMenuOpen ? "flex" : "hidden"} fixed inset-0 top-16 z-10 bg-black/45 md:static md:flex md:bg-transparent`}
        >
          <Sidebar user={context.user} onNavigate={closeMenu} />
          <button
            type="button"
            aria-label="Close Places"
            className="flex-1 md:hidden"
            onClick={closeMenu}
          />
        </div>
        <main className="flex min-w-0 flex-1 flex-col overflow-hidden rounded-t-[20px] bg-panel md:mr-4 md:mb-4 md:rounded-[20px]">
          <Outlet context={context} />
        </main>
      </div>
      <TransferPanel />
      <Search user={context.user} />
      <Shortcuts />
    </div>
  );
};
