import { Icon } from "@web/components/Icon/Icon";
import { dismiss, useNotices } from "@web/state/notices";
import type { FC } from "react";

export const Notices: FC = () => (
  <div
    aria-live="polite"
    className="pointer-events-none fixed bottom-6 left-6 z-20 flex max-w-[calc(100vw-48px)] flex-col items-start gap-2 in-data-[app=phone]:right-4 in-data-[app=phone]:bottom-24 in-data-[app=phone]:left-4 in-data-[app=phone]:max-w-none"
  >
    {useNotices().map(({ id, tone, title, text, action }) => (
      <div
        key={id}
        className="pointer-events-auto flex max-w-xl items-center gap-3 rounded-xl bg-note py-2.5 pr-2 pl-4 text-white shadow-xl"
      >
        {tone === "warning" && <Icon name="warning" className="text-[#ff9a7e]" />}
        <p className="min-w-0 flex-1 py-1 wrap-break-word">{text ? `${title}: ${text}` : title}</p>
        {action && (
          <button
            type="button"
            className="h-9 flex-none rounded-full px-3 font-medium text-[#a9c2f5] hover:bg-white/10"
            onClick={() => {
              dismiss(id);
              action.run();
            }}
          >
            {action.label}
          </button>
        )}
        <button
          type="button"
          aria-label="Dismiss"
          title="Dismiss"
          className="flex size-9 flex-none items-center justify-center rounded-full hover:bg-white/10"
          onClick={() => dismiss(id)}
        >
          <Icon name="close" />
        </button>
      </div>
    ))}
  </div>
);
