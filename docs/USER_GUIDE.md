# REMAP User Guide

## REMAP কী করে?

REMAP একটি Source Excel file থেকে Student ID মিলিয়ে একটি নির্দিষ্ট mark নেয় এবং Destination Excel file-এর নির্দিষ্ট mark column-এ বসায়।

দুই file-এর:

- filename একই হতে হবে না;
- column সংখ্যা একই হতে হবে না;
- column position একই হতে হবে না;
- student row order একই হতে হবে না।

Profile-এ save করা **header name** একই থাকলেই REMAP প্রয়োজনীয় column খুঁজে পাবে।

## Important words

- **Source / Copy from:** যে master workbook-এ marks আছে। REMAP এটি read করে, save করে না।
- **Destination / Copy to:** যে official workbook-এর target mark column পূরণ হবে।
- **Matching header:** সাধারণত `Student ID`; দুই file-এর একই student চিনতে ব্যবহৃত হয়।
- **Mark header:** Source-এ যে numeric mark copy হবে, Destination-এ যে column fill হবে।
- **Profile:** reusable recipe containing these header names. It stores no student data.

## First-time setup

1. Open **Profiles** → **Create profile**.
2. Choose a representative Source `.xlsx` sample.
3. Select the worksheet if the file has multiple sheets.
4. Choose the Source matching header, Source mark header, and optional name header.
5. Repeat for a representative Destination sample.
6. Give the profile a recognizable name, such as `Section J — Midterm`.
7. Keep **Exact Student ID only** unless you truly need possible text-match suggestions.
8. Save the profile.

Only the header names and settings are saved. The sample file paths, students, and marks are not stored in the profile.

## Every transfer

1. Choose the correct saved profile.
2. Choose the current Source file.
3. Choose the current Destination file.
4. Confirm the appropriate worksheet if either workbook has more than one.
5. Select **Analyze & review**. No file changes during this step.
6. Review:
   - **Exact matches:** included automatically.
   - **Possible matches:** unchecked; approve only recognized pairs individually.
   - **Unmatched rows:** left unchanged.
   - **Duplicates:** block writing until fixed in Excel.
7. If any selected Destination cell already has a value, explicitly allow replacement after reviewing it.
8. Select **Back up & write**.
9. REMAP creates a backup, writes numeric values, reopens the Destination, and verifies each write.

## If something goes wrong

- **Header not found:** edit the profile if the actual header name changed, or choose the correct worksheet.
- **Duplicate Student ID:** open the identified workbook and inspect the reported rows. REMAP will not decide between duplicates.
- **No numeric mark:** enter or correct the Source mark in Excel, save, and analyze again.
- **Destination locked:** close the workbook in Excel and try again.
- **Old `.xls` file:** use Save As in Excel/LibreOffice and choose `.xlsx`.
- **Need to undo:** open the timestamped original from the Destination’s `.remap_backups` folder.

## Privacy checklist before reporting a bug

Never attach a real grade workbook publicly. Remove student names, IDs, marks, institutional logos, local paths, and any other private information. Reproduce the problem with a small synthetic workbook whenever possible.
