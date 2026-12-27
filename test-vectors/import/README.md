# CSV files to try the import by hand

Fake data only. Used by the tests H of `docs/open/csv_import.md`, not by the automated tests. Each `.csv` made with
Excel is saved from the `.xlsx` of the same name.

| File | What it checks |
|---|---|
| `excel_no_accent` | A plain "CSV" with no accent: read, since such a file is also valid UTF-8 |
| `excel_not_utf8` | UTF-8 chosen in "Web Options", saved as plain "CSV": not UTF-8, refused |
| `excel_csv_utf8` | Saved as "CSV UTF-8", with accents: read correctly |
| `edge_export.csv` | An export of Edge with made up lines, saved again by Excel: a line `Column1;...` comes before the names of the columns |

This folder is under `test-vectors/`, which the GitGuardian check leaves out: the made up passwords raise no alert.
