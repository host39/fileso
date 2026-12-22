import { Icon, type IconName } from "@web/components/Icon/Icon";
import type { FC, ReactNode } from "react";
import { useNavigate } from "react-router-dom";

type TopBarProps = {
  title: string;
  subtitle?: string;
  /** In place of the button that goes back. */
  start?: ReactNode;
  /** Buttons at the end. */
  children?: ReactNode;
  className?: string;
};

export const TopBar: FC<TopBarProps> = (props) => {
  const { title, subtitle, start, children, className = "border-line bg-panel" } = props;
  return (
    <header className={`flex h-14 flex-none items-center gap-0.5 border-b px-1 ${className}`}>
      {start ?? <BackButton />}
      <div className="min-w-0 flex-1 pl-1">
        <h1 className="truncate text-lg/6 font-semibold">{title}</h1>
        {subtitle && <p className="truncate text-xs opacity-70">{subtitle}</p>}
      </div>
      {children}
    </header>
  );
};

type BarButtonProps = { icon: IconName; label: string; onClick: () => void; disabled?: boolean };

export const BarButton: FC<BarButtonProps> = ({ icon, label, ...rest }) => (
  <button
    type="button"
    aria-label={label}
    title={label}
    className="flex size-11 flex-none items-center justify-center rounded-full active:bg-black/10 disabled:opacity-40"
    {...rest}
  >
    <Icon name={icon} size={21} />
  </button>
);

const BackButton: FC = () => {
  const navigate = useNavigate();
  return <BarButton icon="back" label="Back" onClick={() => navigate(-1)} />;
};
