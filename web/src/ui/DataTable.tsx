import type { Key, ReactNode } from "react";
import { cx } from "./cx";

const WRAP = "overflow-x-auto rounded-xl border border-line";
const TABLE = "w-full border-collapse text-left text-[13px]";

const TH =
  "whitespace-nowrap border-b border-line bg-surface-soft px-3 py-2.5 text-left text-[11px] font-semibold uppercase tracking-[0.08em] text-ink-faint";
const TH_COMPACT =
  "whitespace-nowrap border-b border-line bg-surface-soft px-2.5 py-2 text-left text-[10px] font-semibold uppercase tracking-[0.08em] text-ink-faint";
const TD = "border-b border-line/70 px-3 py-2.5 align-top";
const TD_COMPACT = "border-b border-line/70 px-2.5 py-2 align-top text-xs";

export const tableRowClass = "transition-colors hover:bg-brand-50/50";
export const tableDangerRowClass =
  "bg-danger-bg/50 transition-colors hover:bg-danger-bg/80";
export const tableMutedRowClass =
  "text-ink-faint transition-colors hover:bg-brand-50/30";

export interface TableRow {
  key?: Key;
  cells: ReactNode[];
  className?: string;
}

interface DataTableProps {
  headers: ReactNode[];
  rows: TableRow[];
  compact?: boolean;
  className?: string;
}

export function DataTable({ headers, rows, compact = false, className }: DataTableProps) {
  return (
    <div className={cx(WRAP, className)}>
      <table className={TABLE}>
        <thead>
          <tr>
            {headers.map((header, index) => (
              <th key={index} scope="col" className={compact ? TH_COMPACT : TH}>
                {header}
              </th>
            ))}
          </tr>
        </thead>
        <tbody className="[&>tr:last-child>td]:border-b-0">
          {rows.map((row, rowIndex) => (
            <tr key={row.key ?? rowIndex} className={row.className ?? tableRowClass}>
              {row.cells.map((cell, cellIndex) => (
                <td key={cellIndex} className={compact ? TD_COMPACT : TD}>
                  {cell}
                </td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
