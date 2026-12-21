import { describe } from "@web/api/client";
import { useSession } from "@web/auth/session";
import Button from "@web/components/Button/Button";
import { Icon } from "@web/components/Icon/Icon";
import { Logo } from "@web/components/Icon/Logo";
import { CenteredPage } from "@web/components/Layout/CenteredPage";
import type { ShellContext } from "@web/components/Shell/context";
import { Shortcuts } from "@web/components/Shell/Shortcuts";
import { Sidebar } from "@web/components/Shell/Sidebar";
import { TransferStrip } from "@web/components/Shell/TransferStrip";
import { DefaultLoading } from "@web/components/Suspense/DefaultLoading";
import SignInPage from "@web/routes/sign-in/page";
import { type FC, useState } from "react";
import { Outlet } from "react-router-dom";

/** The places on the left, a page beside them, and what is being transferred below. */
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
    <div className="flex h-dvh flex-col md:flex-row">
      <header className="flex items-center gap-2 bg-side px-3 py-2 text-white md:hidden">
        <button
          type="button"
          aria-label="Places"
          aria-expanded={isMenuOpen}
          className="flex size-9 items-center justify-center rounded-md hover:bg-side-hover"
          onClick={() => setMenuOpen(!isMenuOpen)}
        >
          <Icon name="menu" size={20} />
        </button>
        <Logo size={22} />
        <span className="text-base font-bold">Fileso</span>
      </header>
      <div
        className={`${isMenuOpen ? "flex" : "hidden"} fixed inset-0 top-[52px] z-10 bg-black/45 md:static md:flex md:bg-transparent`}
      >
        <Sidebar user={context.user} onNavigate={closeMenu} />
        <button
          type="button"
          aria-label="Close Places"
          className="flex-1 md:hidden"
          onClick={closeMenu}
        />
      </div>
      <div className="flex min-h-0 min-w-0 flex-1 flex-col">
        <main className="flex min-h-0 flex-1 flex-col overflow-y-auto">
          <Outlet context={context} />
        </main>
        <TransferStrip />
      </div>
      <Shortcuts />
    </div>
  );
};
