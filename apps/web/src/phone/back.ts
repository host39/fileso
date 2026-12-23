import { onBackButtonPress } from "@tauri-apps/api/app";
import { leave } from "@web/phone/bridge";
import { useEffect, useRef } from "react";
import { useNavigate } from "react-router-dom";

/** The back button of the phone closes what is open, then goes back, and leaves from the start. */
export function useBackButton(): void {
  const current = useNavigate();
  const navigate = useRef(current);
  navigate.current = current;
  useEffect(() => {
    const listener = onBackButtonPress(() => {
      const menu = document.querySelector<HTMLElement>("[role=menu]:popover-open");
      const dialog = [...document.querySelectorAll<HTMLDialogElement>("dialog[open]")].at(-1);
      if (menu) menu.hidePopover();
      else if (dialog) dialog.close();
      else if (history.state?.idx > 0) navigate.current(-1);
      else void leave();
    });
    return () => void listener.then((active) => active.unregister());
  }, []);
}
