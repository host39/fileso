import { Icon } from "@web/components/Icon/Icon";
import type { View } from "@web/files/view";
import type { FC, Ref } from "react";

type FiltersProps = {
  view: View;
  onChange: (view: View) => void;
  finder: Ref<HTMLInputElement>;
};

const MB = 1_000_000;

/** The choices behind each chip: the value in the view and what a person reads. */
const FAMILIES = [
  ["any", "Kind: Any"],
  ["folder", "Folders"],
  ["video", "Videos"],
  ["audio", "Audio"],
  ["image", "Images"],
  ["document", "Documents"],
  ["archive", "Archives"],
] as const;
const DAYS = [
  [0, "Modified: Any"],
  [1, "Last 24 Hours"],
  [7, "Last 7 Days"],
  [30, "Last 30 Days"],
  [365, "Last 12 Months"],
] as const;
const SIZES = [
  [0, "Size: Any"],
  [10 * MB, "Over 10 MB"],
  [100 * MB, "Over 100 MB"],
  [1000 * MB, "Over 1 GB"],
] as const;
const ORDERS = [
  ["name", false, "Name"],
  ["name", true, "Name, Z to A"],
  ["modified", true, "Newest"],
  ["modified", false, "Oldest"],
  ["size", true, "Largest"],
  ["size", false, "Smallest"],
  ["kind", false, "Kind"],
] as const;

export const Filters: FC<FiltersProps> = ({ view, onChange, finder }) => {
  const order = ORDERS.findIndex(
    ([sort, descending]) => sort === view.sort && descending === view.descending
  );
  return (
    <div className="flex items-center gap-1.5 overflow-x-auto border-b border-line bg-panel px-4 py-2">
      <label className="chip flex items-center gap-1.5 focus-within:border-accent">
        <Icon name="search" size={13} />
        <input
          ref={finder}
          type="search"
          aria-label="Find in this folder"
          placeholder="Find in Folder"
          className="w-32 bg-transparent outline-none sm:w-44"
          value={view.text}
          onChange={(event) => onChange({ ...view, text: event.target.value })}
          onKeyDown={(event) => event.key === "Escape" && event.currentTarget.blur()}
        />
      </label>
      <Chip
        label="Kind"
        options={FAMILIES.map(([, name]) => name)}
        value={FAMILIES.findIndex(([family]) => family === view.family)}
        onChange={(index) => onChange({ ...view, family: FAMILIES[index]?.[0] ?? "any" })}
      />
      <Chip
        label="Modified"
        options={DAYS.map(([, name]) => name)}
        value={DAYS.findIndex(([days]) => days === view.days)}
        onChange={(index) => onChange({ ...view, days: DAYS[index]?.[0] ?? 0 })}
      />
      <Chip
        label="Size"
        options={SIZES.map(([, name]) => name)}
        value={SIZES.findIndex(([size]) => size === view.size)}
        onChange={(index) => onChange({ ...view, size: SIZES[index]?.[0] ?? 0 })}
      />
      <span className="ml-auto" />
      <Chip
        label="Sort"
        options={ORDERS.map(([, , name]) => `Sort: ${name}`)}
        value={order}
        isPlain
        onChange={(index) => {
          const [sort, descending] = ORDERS[index] ?? ORDERS[0];
          onChange({ ...view, sort, descending });
        }}
      />
    </div>
  );
};

type ChipProps = {
  label: string;
  options: string[];
  /** The index of the chosen option. The first one is the usual. */
  value: number;
  onChange: (index: number) => void;
  isPlain?: boolean;
};

const Chip: FC<ChipProps> = ({ label, options, value, onChange, isPlain }) => (
  <select
    aria-label={label}
    className={`chip ${value > 0 && !isPlain ? "border-accent bg-accent-soft text-accent-ink" : ""}`}
    value={value}
    onChange={(event) => onChange(Number(event.target.value))}
  >
    {options.map((option, index) => (
      <option key={option} value={index}>
        {option}
      </option>
    ))}
  </select>
);
