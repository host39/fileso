import type { FC, ReactNode } from "react";

type SectionProps = {
  title: string;
  /** Left out where the number does not matter. */
  count?: number;
  children: ReactNode;
};

export const Section: FC<SectionProps> = ({ title, count, children }) => (
  <section aria-label={title} className="pt-3">
    <h2 className="flex h-9 items-center gap-2 px-6 font-semibold text-ink-soft">
      {title}
      {count !== undefined && <span className="pill min-w-[22px] justify-center">{count}</span>}
    </h2>
    <ul>{children}</ul>
  </section>
);
