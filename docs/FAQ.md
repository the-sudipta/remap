# Frequently Asked Questions

## Do the two Excel files need the same filename?

No. Filenames may change on every run.

## Must the workbooks have the same number or order of columns?

No. REMAP locates the configured columns by their header names. Unrelated columns can be added, removed, or moved as long as the required headers still exist and are unambiguous.

## Must students be in the same row order?

No. REMAP links rows using the configured identity header, such as Student ID.

## Does REMAP automatically accept similar identifiers?

No. Optional possible matches are review suggestions and remain excluded until selected individually.

## Can REMAP overwrite marks already in the destination?

Only after showing the affected rows and receiving explicit overwrite consent.

## Does REMAP upload spreadsheets?

No. The current application has no account, analytics, telemetry, REMAP server, or cloud-upload requirement. Operating-system and GitHub behaviour outside the application remain subject to their own policies.

## What files are supported?

Modern `.xlsx` workbooks. Save legacy `.xls` workbooks as `.xlsx` using Excel or LibreOffice first.

## What happens if saving fails?

REMAP creates a timestamped destination backup before writing. A save or verification failure triggers restoration from that backup.

## Is the source code open source?

No. The repository is source-visible proprietary software. Viewing the repository does not grant permission to compile, run, modify, redistribute, or reuse the source. See [LICENSE](../LICENSE).

## May I use an official REMAP release?

Yes, for the limited purposes and under the conditions stated in [EULA.md](../EULA.md). Commercial, hosted, redistributed, or modified uses require written permission.
