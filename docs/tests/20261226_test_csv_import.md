# Tests by hand of the CSV import

Feedback of the author, noted as it comes, then handled one by one. Design: `docs/archive/csv_import.md`. Fake data only.

## 2026-12-26, a simple file of 3 lines

| # | Screen | Feedback | State |
|---|---|---|---|
| F1 | Preview | Is there a list when 512 entries are imported? | fixed: 5 rows in a box that scrolls, with the search |
| F2 | Preview, bottom | "Something wrong?" on 2 lines, in bold, a little lower, with more room | fixed |
| F3 | User guide | UTF-8 is not always easy to find: show how Excel does it, with 2 pictures | the Excel route through "Web Options" tried with `test-vectors/import/excel_not_utf8.csv`: the file is not UTF-8. Replaced by one picture of the list of types, with "CSV UTF-8" |
| F4 | Preview | Excel file saved as "CSV UTF-8", with accents: read correctly | ok |
| H2 | Excel on Windows | `excel_csv_utf8.csv`, saved as "CSV UTF-8": columns guessed, warning and reminder shown. Excel on a Mac, LibreOffice and Numbers not tried | partly done |
| H1 | Edge | `edge_export.csv`: read and imported. Chrome, Firefox and Bitwarden not tried | partly done |
| H3 | S25 and PC | `lines_999.csv`, sent by mail to the phone: no problem, the list is very fast. The vault weighs 2,815 kB (2.88 MB on the S25). Times not measured | ok |
| H4 | S25 | The CSV file chosen on the phone | ok |

## 2026-12-27, `v0.1.0-beta.2`, a new vault

| # | Screen | Feedback | State |
|---|---|---|---|
| F5 | Vault, no entry yet | The two buttons float between two cards: make an "Entries" section like "Beneficiaries" | fixed |
| F6 | Vault, bottom | The information and links of the first screen | not done: they stay on the first screen only, as decided on 2026-12-22 |
