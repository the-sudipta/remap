export type MatchingMode = "exact" | "exact_then_fuzzy";

export interface WorkbookMapping {
  sheetName: string | null;
  headerRowHint: number | null;
  keyHeader: string;
  valueHeader: string;
  nameHeader: string | null;
}

export interface Profile {
  schemaVersion: number;
  id: string;
  name: string;
  createdAt: string;
  updatedAt: string;
  lastUsedAt: string | null;
  source: WorkbookMapping;
  destination: WorkbookMapping;
  matching: { mode: MatchingMode; fuzzyThreshold: number };
}

export interface HeaderColumn {
  columnIndex: number;
  columnLetter: string;
  label: string;
}

export interface SheetPreview {
  sheetName: string;
  headerRow: number;
  highestColumn: number;
  highestRow: number;
  headers: HeaderColumn[];
  rows: { rowNumber: number; cells: string[] }[];
}

export interface ResolvedMapping {
  sheetName: string;
  headerRow: number;
  keyColumn: number;
  keyColumnLetter: string;
  valueColumn: number;
  valueColumnLetter: string;
  nameColumn: number | null;
  nameColumnLetter: string | null;
}

export interface LinkedRow {
  destinationRow: number;
  sourceRow: number;
  key: string;
  name: string;
  mark: number;
  existingValue: string;
  overwritesExisting: boolean;
}

export interface PossibleLink {
  destinationRow: number;
  sourceRow: number;
  destinationKey: string;
  destinationName: string;
  sourceKey: string;
  sourceName: string;
  score: number;
  mark: number;
  existingValue: string;
  overwritesExisting: boolean;
}

export interface NonLink {
  destinationRow: number;
  key: string;
  name: string;
  reason: string;
}

export interface DuplicateKey { key: string; rows: number[] }

export interface TransferReport {
  runAt: string;
  profileId: string;
  profileName: string;
  sourcePath: string;
  destinationPath: string;
  backupPath: string | null;
  sourceMapping: ResolvedMapping;
  destinationMapping: ResolvedMapping;
  linkedCount: number;
  possibleLinkCount: number;
  nonLinkCount: number;
  overwriteCount: number;
  writtenCount: number;
  isBlocked: boolean;
  duplicateSourceKeys: DuplicateKey[];
  duplicateDestinationKeys: DuplicateKey[];
  blankSourceKeyRows: number[];
  blankDestinationKeyRows: number[];
  warnings: string[];
  details: {
    linked: LinkedRow[];
    possibleLinks: PossibleLink[];
    nonLinks: NonLink[];
  };
}

export interface TransferRequest {
  sourcePath: string;
  destinationPath: string;
  profile: Profile;
  sourceSheetOverride: string | null;
  destinationSheetOverride: string | null;
}
