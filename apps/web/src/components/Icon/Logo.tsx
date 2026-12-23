import icon from "@web/assets/images/fileso-icon.svg";
import iconDark from "@web/assets/images/fileso-icon-dark.svg";
import type { FC } from "react";

/** The app icon from `docs/brand`, in its version for the theme. */
export const Logo: FC<{ size?: number }> = ({ size = 34 }) => (
  <>
    <img src={icon} alt="" width={size} height={size} className="shrink-0 dark:hidden" />
    <img src={iconDark} alt="" width={size} height={size} className="hidden shrink-0 dark:block" />
  </>
);
