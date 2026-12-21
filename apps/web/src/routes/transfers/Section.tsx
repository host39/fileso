import type { FC, ReactNode } from "react";

type SectionProps = { title: string; count: number; children: ReactNode };

export const Section: FC<SectionProps> = ({ title, count, children }) => (
  <section aria-label={title} className="card">
    <h2 className="border-b border-line px-4 py-2.5 text-sm font-semibold">
      {title} <span className="hint font-normal">{count}</span>
    </h2>
    <ul className="divide-y divide-line">{children}</ul>
  </section>
);
