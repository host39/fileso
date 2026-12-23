import { Icon, type IconName } from "@web/components/Icon/Icon";
import { Tile } from "@web/phone/components/Tile";
import type { FC, ReactNode } from "react";
import { Link } from "react-router-dom";

type SectionProps = {
  title: string;
  /** Beside the title. */
  end?: ReactNode;
  children: ReactNode;
};

export const Section: FC<SectionProps> = ({ title, end, children }) => (
  <section aria-label={title} className="px-3">
    <div className="flex min-h-12 items-center justify-between gap-3 px-1 pt-1">
      <h2 className="min-w-0 truncate text-[15px] font-medium">{title}</h2>
      {end}
    </div>
    {children}
  </section>
);

/** Rows on one white card. */
export const Card: FC<{ children: ReactNode }> = ({ children }) => (
  <ul className="overflow-hidden rounded-2xl bg-panel py-1.5">{children}</ul>
);

type CardRowProps = {
  icon: IconName;
  title: string;
  hint?: string;
  /** Where a tap leads, or what it does. Neither for a row that only tells something. */
  to?: string;
  onClick?: () => void;
  /** At the end. */
  children?: ReactNode;
};

export const CardRow: FC<CardRowProps> = ({ icon, title, hint, to, onClick, children }) => {
  const content = (
    <>
      <Tile icon={icon} />
      <span className="min-w-0 flex-1">
        <span className="block truncate text-[15px]/5 font-medium">{title}</span>
        {hint && <span className="hint block truncate text-[13px]/5">{hint}</span>}
      </span>
      {children}
    </>
  );
  const look = "flex min-h-15 w-full items-center gap-3.5 px-4 py-2 text-left";
  const touch = `${look} outline-offset-[-3px] active:bg-quiet`;
  return (
    <li>
      {to ? (
        <Link to={to} className={touch}>
          {content}
        </Link>
      ) : onClick ? (
        <button type="button" className={touch} onClick={onClick}>
          {content}
        </button>
      ) : (
        <div className={look}>{content}</div>
      )}
    </li>
  );
};

type BannerProps = { icon: IconName; title: string; hint: string; to: string; className: string };

/** A colored card that leads somewhere. */
export const Banner: FC<BannerProps> = ({ icon, title, hint, to, className }) => (
  <Link to={to} className={`mx-3 mt-3 flex items-center gap-4 rounded-2xl px-4 py-3 ${className}`}>
    <Icon name={icon} size={22} />
    <span className="min-w-0 flex-1">
      <span className="block text-[15px] font-medium">{title}</span>
      <span className="block truncate text-[13px] opacity-85">{hint}</span>
    </span>
    <Icon name="forward" />
  </Link>
);

export const Online: FC<{ isOnline: boolean }> = ({ isOnline }) =>
  isOnline ? (
    <span className="flex flex-none items-center gap-1.5 text-[13px] text-app">
      <span className="size-2 rounded-full bg-online" />
      Online
    </span>
  ) : (
    <span className="hint flex-none text-[13px]">Offline</span>
  );
