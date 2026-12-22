import Button from "@web/components/Button/Button";
import { Logo } from "@web/components/Icon/Logo";
import { openAccessSettings } from "@web/phone/bridge";
import type { FC } from "react";

/** Before Android lets the app read files. */
export const AccessPage: FC = () => (
  <main className="flex min-h-dvh flex-col items-center justify-center gap-4 p-8 text-center">
    <Logo size={64} />
    <h1 className="text-2xl font-semibold">Your Files, on Your Phone</h1>
    <p className="hint max-w-xs">
      To show and change your files, Fileso needs Android's All Files Access. They stay on this
      phone unless you copy or share them yourself. There is no account.
    </p>
    <Button variant="main" className="h-12 px-6 text-base" onClick={openAccessSettings}>
      Allow Access
    </Button>
  </main>
);
