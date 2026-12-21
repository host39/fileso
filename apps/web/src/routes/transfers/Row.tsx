import { Icon, type IconName } from "@web/components/Icon/Icon";
import { ProgressBar } from "@web/components/ProgressBar";
import type { FC, ReactNode } from "react";

type RowProps = {
  icon: IconName;
  name: string;
  /** What happens to it, such as `upload to media › Videos`. */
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
  const { icon, name, route, progress, value, isStuck, message, children } = props;
  return (
    <li className="flex flex-wrap items-start gap-3 px-4 py-3">
      <span
        className={`hidden size-[30px] items-center justify-center rounded-md bg-panel-hover sm:flex ${isStuck ? "text-danger" : ""}`}
      >
        <Icon name={icon} />
      </span>
      <div className="min-w-0 flex-[1_1_300px]">
        <div className="mb-1.5 flex flex-wrap justify-between gap-x-3">
          <span className="min-w-0 wrap-anywhere">
            <b className="font-semibold">{name}</b> <span className="hint">{route}</span>
          </span>
          <span className="hint font-mono text-xs">{progress}</span>
        </div>
        <ProgressBar value={value} label={name} isStuck={isStuck} />
        {message && (
          <p className="mt-1.5 rounded bg-warn-soft px-2.5 py-1.5 text-warn">{message}</p>
        )}
      </div>
      <div className="flex flex-wrap gap-1.5">{children}</div>
    </li>
  );
};
