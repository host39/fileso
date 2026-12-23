import { Icon, type IconName } from "@web/components/Icon/Icon";
import type { ButtonHTMLAttributes, FC } from "react";

type ButtonProps = {
  variant?: "plain" | "main" | "danger" | "bare" | "soft";
  icon?: IconName;
} & ButtonHTMLAttributes<HTMLButtonElement>;

const VARIANTS = {
  plain: "",
  main: "btn-main",
  danger: "btn-danger",
  bare: "btn-bare",
  soft: "btn-soft",
};

const Button: FC<ButtonProps> = (props) => {
  const { children, className = "", variant = "plain", icon, type = "button", ...rest } = props;
  return (
    <button type={type} className={`btn ${VARIANTS[variant]} ${className}`} {...rest}>
      {icon && <Icon name={icon} size={16} />}
      {children}
    </button>
  );
};

export default Button;
