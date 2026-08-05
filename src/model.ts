import type { TransferReport } from "./types";

export function selectedOverwriteCount(report: TransferReport, selectedPossibleRows: Set<number>): number {
  const exact = report.details.linked.filter((row) => row.overwritesExisting).length;
  const possible = report.details.possibleLinks.filter(
    (row) => selectedPossibleRows.has(row.destinationRow) && row.overwritesExisting,
  ).length;
  return exact + possible;
}

export function selectedWriteCount(report: TransferReport, selectedPossibleRows: Set<number>): number {
  return report.linkedCount + selectedPossibleRows.size;
}

export function canCommit(
  report: TransferReport,
  selectedPossibleRows: Set<number>,
  overwriteConfirmed: boolean,
): boolean {
  if (report.isBlocked || selectedWriteCount(report, selectedPossibleRows) === 0) return false;
  return selectedOverwriteCount(report, selectedPossibleRows) === 0 || overwriteConfirmed;
}
