import { EntryIcon } from "@web/components/Icon/EntryIcon";
import { Icon } from "@web/components/Icon/Icon";
import { ProgressBar } from "@web/components/ProgressBar";
import type { FC, ReactNode } from "react";

type RowProps = {
  name: string;
  /** What happens to it, such as `to Media › Videos`. */
  route: string;
  progress: string;
  /** 0 to 1, `null` while unknown. */
  value: number | null;
  isStuck?: boolean;
  message: string | null;
  /** Buttons. */
  children: ReactNode;
};

export const Row: FC<RowProps> = (props) => {
  const { name, route, progress, value, isStuck, message, children } = props;
  return (
    <li className="flex flex-wrap items-center gap-x-4 gap-y-2 border-b border-line px-6 py-3.5">
      <EntryIcon entry={{ kind: "file", name }} size={24} />
      <div className="min-w-0 flex-[1_1_240px]">
        <p className="wrap-anywhere">
          <b className="font-semibold">{name}</b> <span className="hint">{route}</span>
        </p>
        <div className="max-w-[520px] py-2">
          <ProgressBar value={value} label={name} isStuck={isStuck} />
        </div>
        <p className="measure">{progress}</p>
        {message && (
          <p className="mt-2 flex items-start gap-2 text-problem-ink">
            <Icon name="warning" size={16} className="mt-0.5 flex-none" />
            {message}
          </p>
        )}
      </div>
      <div className="ml-auto flex flex-wrap items-center gap-1.5">{children}</div>
    </li>
  );
};
