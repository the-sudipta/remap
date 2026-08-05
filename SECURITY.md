# Security Policy

## Supported versions

Until a stable release line is announced, only the newest published REMAP release is supported. Development snapshots and unofficial builds are not supported distributions.

## Reporting a vulnerability

Use the repository’s **Security** tab and private vulnerability-reporting feature when available. If private reporting is not enabled, open a minimal GitHub issue asking the maintainer for a private reporting route—do not include exploit details, student data, workbook content, credentials, or private paths in a public issue.

For ordinary non-sensitive bugs, use GitHub Issues. Security reports should include the affected version, operating system, reproducible synthetic steps, expected impact, and any proposed mitigation.

## Response expectations

The maintainer will try to acknowledge a complete private report within seven calendar days. This is a best-effort target, not a service-level agreement. Please allow a reasonable remediation window before public disclosure.

## Scope

Reports about arbitrary untrusted `.xlsx` parsing, path handling, unintended network communication, write-boundary bypass, backup/restoration, or disclosure of local workbook data are especially valuable. Social engineering, denial-of-service against third-party infrastructure, and reports requiring real student data are out of scope.
