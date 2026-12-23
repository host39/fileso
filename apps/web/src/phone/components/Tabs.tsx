import { Icon, type IconName } from "@web/components/Icon/Icon";
import paths from "@web/phone/paths";
import { isActive, needsAttention, useArrivals, useTransfers } from "@web/phone/transfers";
import type { FC } from "react";
import { Link, useLocation } from "react-router-dom";

type Tab = { title: string; icon: IconName; to: string; holds: RegExp };

const TABS: Tab[] = [
  { title: "Home", icon: "home", to: paths.home, holds: /^\/$/ },
  { title: "Files", icon: "folder", to: paths.files, holds: /^\/(files|groups|search)/ },
  { title: "Network", icon: "server", to: paths.network, holds: /^\/(network|devices)/ },
  { title: "Transfers", icon: "transfers", to: paths.transfers, holds: /^\/transfers/ },
];

/** The four parts of the app. Pages that belong to none of them do without. */
export const Tabs: FC = () => {
  const { pathname } = useLocation();
  const transfers = useTransfers();
  useArrivals(transfers);
  const isStuck = transfers.some(needsAttention);
  const isBusy = isStuck || transfers.some(isActive);
  const current = TABS.find(({ holds }) => holds.test(pathname));
  if (!current) return null;
  return (
    <nav aria-label="Fileso" className="flex h-18 flex-none border-t border-line bg-page">
      {TABS.map((tab) => {
        const { title, icon, to } = tab;
        const isCurrent = tab === current;
        return (
          <Link
            key={title}
            to={to}
            aria-current={isCurrent ? "page" : undefined}
            className={`flex flex-1 flex-col items-center justify-center gap-1 text-xs font-medium ${isCurrent ? "" : "text-ink-soft"}`}
          >
            <span
              className={`relative flex h-7.5 w-15 items-center justify-center rounded-full ${isCurrent ? "bg-accent-soft text-accent-ink" : ""}`}
            >
              <Icon name={icon} size={20} />
              {isBusy && to === paths.transfers && (
                <span
                  className={`absolute top-1 right-3.5 size-2 rounded-full ${isStuck ? "bg-problem" : "bg-accent"}`}
                />
              )}
            </span>
            {title}
          </Link>
        );
      })}
    </nav>
  );
};

type AddButtonProps = { label: string; onClick: () => void };

/** The button that floats above a page. The page around it is `relative`. */
export const AddButton: FC<AddButtonProps> = ({ label, onClick }) => (
  <button
    type="button"
    aria-label={label}
    title={label}
    className="absolute right-4.5 bottom-5 z-[1] flex size-15 items-center justify-center rounded-[18px] bg-accent-soft text-accent-ink shadow-[0_3px_10px_rgb(0_0_0/0.25)] active:brightness-95"
    onClick={onClick}
  >
    <Icon name="plus" size={24} />
  </button>
);
