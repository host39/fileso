import type { FC } from "react";

export const Logo: FC<{ size?: number }> = ({ size = 26 }) => (
  <svg width={size} height={size} viewBox="0 0 104 104" aria-hidden="true" className="shrink-0">
    <rect width="104" height="104" rx="24" fill="#0E7C72" />
    <path d="M34 24h38v12H48v13h21v12H48v19H34z" fill="#FFFFFF" />
    <circle cx="86" cy="18" r="7" fill="#E07A5F" />
  </svg>
);
