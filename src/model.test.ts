import { describe, expect, it } from "vitest";
import { canCommit, selectedOverwriteCount, selectedWriteCount } from "./model";
import type { TransferReport } from "./types";

const report = {
  linkedCount: 2,
  isBlocked: false,
  details: {
    linked: [{ overwritesExisting: true }, { overwritesExisting: false }],
    possibleLinks: [
      { destinationRow: 9, overwritesExisting: true },
      { destinationRow: 10, overwritesExisting: false },
    ],
    nonLinks: [],
  },
} as unknown as TransferReport;

describe("review safety state", () => {
  it("keeps possible links unselected until the user chooses them", () => {
    expect(selectedWriteCount(report, new Set())).toBe(2);
  });

  it("counts overwrites only for included rows", () => {
    expect(selectedOverwriteCount(report, new Set([10]))).toBe(1);
    expect(selectedOverwriteCount(report, new Set([9]))).toBe(2);
  });

  it("blocks writing until overwrite consent is explicit", () => {
    expect(canCommit(report, new Set(), false)).toBe(false);
    expect(canCommit(report, new Set(), true)).toBe(true);
  });

  it("always blocks duplicate-key reports", () => {
    expect(canCommit({ ...report, isBlocked: true }, new Set(), true)).toBe(false);
  });
});
