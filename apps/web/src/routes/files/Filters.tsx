import { Icon } from "@web/components/Icon/Icon";
import { ChipMenu } from "@web/components/Popup/ChipMenu";
import { Menu } from "@web/components/Popup/Menu";
import { DAYS, FAMILIES, optionNames, pickOption, SIZES } from "@web/files/options";
import type { View } from "@web/files/view";
import type { FC } from "react";

type FiltersProps = {
  view: View;
  onChange: (view: View) => void;
};

const ORDERS = [
  ["name", false, "Name"],
  ["name", true, "Name, Z To A"],
  ["modified", true, "Newest"],
  ["modified", false, "Oldest"],
  ["size", true, "Largest"],
  ["size", false, "Smallest"],
  ["kind", false, "Kind"],
] as const;

export const Filters: FC<FiltersProps> = ({ view, onChange }) => {
  const order = ORDERS.findIndex(
    ([sort, descending]) => sort === view.sort && descending === view.descending
  );
  return (
    <div className="flex h-11 flex-none items-center gap-2 overflow-x-auto pr-5 pl-6">
      <ChipMenu
        label="Kind"
        options={optionNames(FAMILIES)}
        value={FAMILIES.findIndex(([family]) => family === view.family)}
        onChange={(index) => onChange({ ...view, family: pickOption(FAMILIES, index) })}
      />
      <ChipMenu
        label="Modified"
        options={optionNames(DAYS)}
        value={DAYS.findIndex(([days]) => days === view.days)}
        onChange={(index) => onChange({ ...view, days: pickOption(DAYS, index) })}
      />
      <ChipMenu
        label="Size"
        options={optionNames(SIZES)}
        value={SIZES.findIndex(([size]) => size === view.size)}
        onChange={(index) => onChange({ ...view, size: pickOption(SIZES, index) })}
      />
      <Menu
        label="Sort"
        className="chip ml-auto border-transparent"
        items={ORDERS.map(([sort, descending, label], index) => ({
          label,
          isChosen: index === order,
          run: () => onChange({ ...view, sort, descending }),
        }))}
      >
        {ORDERS[order]?.[2] ?? "Sort"}
        <Icon name="down" size={14} />
      </Menu>
    </div>
  );
};
