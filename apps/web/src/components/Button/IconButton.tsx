import { Icon, type IconName } from "@web/components/Icon/Icon";
import type { ButtonHTMLAttributes, FC } from "react";

type IconButtonProps = {
  icon: IconName;
  /** Its name, since it shows no text. */
  label: string;
  size?: number;
} & ButtonHTMLAttributes<HTMLButtonElement>;

export const IconButton: FC<IconButtonProps> = ({ icon, label, size, className, ...rest }) => (
  <button
    type="button"
    aria-label={label}
    title={label}
    className={`btn-icon ${className ?? ""}`}
    {...rest}
  >
    <Icon name={icon} size={size} />
  </button>
);
