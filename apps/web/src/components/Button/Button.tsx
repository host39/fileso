import { Icon, type IconName } from "@web/components/Icon/Icon";
import type { ButtonHTMLAttributes, FC } from "react";

type ButtonProps = {
  variant?: "plain" | "main" | "danger" | "bare";
  icon?: IconName;
  /** The name of a button that shows only its icon. */
  label?: string;
} & ButtonHTMLAttributes<HTMLButtonElement>;

const VARIANTS = { plain: "", main: "btn-main", danger: "btn-danger", bare: "btn-bare" };

const Button: FC<ButtonProps> = ({
  children,
  className = "",
  variant = "plain",
  icon,
  label,
  type = "button",
  ...rest
}) => (
  <button
    type={type}
    aria-label={label}
    title={label}
    className={`btn ${VARIANTS[variant]} ${children ? "" : "btn-icon"} ${className}`}
    {...rest}
  >
    {icon && <Icon name={icon} size={14} />}
    {children}
  </button>
);

export default Button;
