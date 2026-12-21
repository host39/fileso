import Button from "@web/components/Button/Button";
import { Icon } from "@web/components/Icon/Icon";
import { dismiss, useNotices } from "@web/state/notices";
import type { FC } from "react";

export const Notices: FC = () => (
  <div
    aria-live="polite"
    className="pointer-events-none fixed right-4 bottom-14 z-20 flex w-[360px] max-w-[calc(100vw-32px)] flex-col gap-2"
  >
    {useNotices().map(({ id, tone, title, text }) => (
      <div
        key={id}
        className="pointer-events-auto flex items-start gap-2.5 rounded-lg bg-side p-3 text-white shadow-xl"
      >
        <Icon
          name={tone === "warning" ? "warning" : "info"}
          size={17}
          className={tone === "warning" ? "text-[#e6b866]" : "text-[#7fd6c6]"}
        />
        <div className="min-w-0 flex-1 wrap-break-word">
          <p className="font-semibold">{title}</p>
          {text && <p className="mt-0.5 text-[#dbe2e6]">{text}</p>}
        </div>
        <Button
          icon="close"
          label="Dismiss"
          variant="bare"
          className="-mt-1 -mr-1 text-white hover:bg-side-hover"
          onClick={() => dismiss(id)}
        />
      </div>
    ))}
  </div>
);
