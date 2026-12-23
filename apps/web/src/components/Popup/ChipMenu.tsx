import { Icon } from "@web/components/Icon/Icon";
import { Menu } from "@web/components/Popup/Menu";
import type { FC } from "react";

type ChipMenuProps = {
  label: string;
  options: string[];
  /** The index of the chosen option. The first one is the usual. */
  value: number;
  onChange: (index: number) => void;
};

/** One choice among several. Filled while it is not the usual one. */
export const ChipMenu: FC<ChipMenuProps> = ({ label, options, value, onChange }) => (
  <Menu
    label={`${label}: ${options[value]}`}
    className={`chip ${value > 0 ? "chip-on" : ""}`}
    items={options.map((option, index) => ({
      label: option,
      isChosen: index === value,
      run: () => onChange(index),
    }))}
  >
    {value > 0 ? `${label}: ${options[value]}` : label}
    <Icon name="down" size={14} />
  </Menu>
);
