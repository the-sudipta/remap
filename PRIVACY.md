# Privacy and Data Handling

## Product design

REMAP is designed as a local-first desktop application:

- no REMAP account is required;
- no REMAP-operated server receives workbook content;
- no analytics or telemetry SDK is included;
- no advertising SDK is included;
- selected workbooks are processed on the local computer;
- the Source workbook is not saved by the transfer engine; and
- backups are created locally beside the Destination in `.remap_backups`.

## Locally stored information

Profiles are stored in the operating system’s application configuration area.
They contain profile labels, worksheet preferences, header names, matching
settings, and timestamps. They do not intentionally store workbook paths,
student rows, student identities, or marks.

The operating system, file picker, antivirus software, backup software, cloud-
synced folders, crash tools installed by the user, or the user’s organization
may independently process files or metadata. Those systems are outside REMAP’s
control.

## User responsibilities

Users are responsible for lawful authority, device security, folder sharing,
retention, deletion, institutional policy, and the final workbook. A local-first
design reduces network exposure but does not make a computer or folder private
by itself.

## Bug reports

Never submit real workbooks, backups, student names, IDs, marks, institutional
exports, screenshots containing records, credentials, or private local paths.
Use small synthetic workbooks and redact screenshots before sharing them.

## Future changes

If a future version introduces networking, telemetry, accounts, crash upload,
or cloud integration, this document and the user interface must be updated
before release with clear disclosure and any legally required consent.
