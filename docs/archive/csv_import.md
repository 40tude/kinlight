# CSV import

Status: decided

## History

* 2026-12-27 : CSV import validated by the author, tests by hand closed; document archived.
* 2026-12-26 : Initial document: every product decision taken; code to do.
  Test plan written the same day.

## Question

How does an owner fill a vault from a CSV file (F-45), exported by a password manager or home made? Needed before
`0.1.0`: several hundred passwords are not typed by hand.

## Decision

Decided on 2026-12-26. Coded: the engine (`crates/kinlight-core/src/import.rs`, tests R in
`crates/kinlight-core/tests/import.rs`), the screens (`web/`, tests P in `e2e/tests/import.spec.js`) and the page
"Prepare your CSV file" of the user guide (`guide/prepare_csv.md`). Released in `v0.1.0-beta.2`. Validated on 2026-12-27: the tests by hand are closed, see `docs/STATUS.md`.

### Scope

- **CSV import (F-45) is done during the beta, before `0.1.0`.** It is too important to come after: several hundred
  passwords are not typed by hand. Its priority in the spec goes from (C) to (M).

### The path

Example: Mary opens her vault, still empty, and wants to import.

```text
Vault of Mary                                        [ Lock ]
[ Save ]
Beneficiaries ...

Entries
[ Add an entry ]   [ Import from a CSV file ]
No entry yet. ...
```

1. "Import from a CSV file", next to "Add an entry", for the owner only.
2. The window to choose a file opens at once, without a screen in between.
3. Screen of the columns, with a link "How to prepare your CSV file" to the user guide.
4. Preview. "Back" returns to the columns, "Cancel" gives up.
5. Back to the vault, with the summary and the reminder about the CSV file.

Rejected: a screen of explanations before the file is chosen (one more thing to read, the guide does it better); the
button only while the vault is empty (one also imports later, one file per person).

### Reading the file

Example: Mary types her table in Excel set to French and saves it as CSV. The separator is `;`, and the
column `étapes` holds line breaks.

- **UTF-8 only.** Another encoding refuses the file: "This file is not in UTF-8. Save it again as CSV UTF-8.", with a
  link to the page of the user guide.
- **The separator** (`,`, `;` or tab) is detected. A `;` is what Excel writes in most countries where decimals take a
  comma, not only in France.
- **Line breaks** between quotes are accepted.
- A checkbox **"The first line holds the column names"**, ticked by default.
- **A broken file** (a quote never closed, a file that is not text) is refused as a whole, with the line number. Nothing
  is imported.
- **User guide**: a page "Prepare your CSV file" (Excel, LibreOffice, Numbers), with the trap of Excel (`0042` becomes
  `42`) and the advice never to use an online CSV checker, which would receive every password. The preview of Kinlight
  is the way to test a file: nothing is added before the owner confirms.

Rejected: trying Windows-1252 when the file is not UTF-8 (accents can be wrong without any warning); letting the owner
choose the encoding or the separator; accepting only `,`; importing the readable lines of a broken file (passwords can
slide into the wrong field).

The export menus are still to check on real programs, above all Numbers.

### Empty lines, and a file with no line

Example: Mary's spreadsheet adds 40 lines `,,,,,` at the end of her CSV file.

- **A line whose values are all empty** is ignored without a word, and is not counted in "lines read".
- **A file with no line to import** (empty, or the column names only) is refused: "This file has no line to import."

Rejected: naming each empty line (40 messages that hide the real errors); counting them without naming them ("296
lines read" when Mary sees 256 filled ones).

### A line with more or fewer values than there are columns

Example: the columns are `title,login,password,notes`. Mary types `Bank,mary,abc,def,joint account`, whose password is
`abc,def`, without quotes: 5 values for 4 columns.

- **Too many values**: the line is left out and named in the preview, "line 12   5 values for 4 columns". The others
  are imported.
- **Too few**: the missing fields are empty, as when the last cells of a line are empty.
- **Extra values that are empty** (`a,b,c,d,,,`) are ignored: spreadsheets add them.

Rejected: refusing the whole file (one comma blocks 242 good lines); ignoring the extra values (the password is cut and
nobody knows); refusing short lines too (readable lines are lost).

Known limit: a comma forgotten in the middle of a short line shifts the values, and only the preview shows it.

### Sources and columns

Example: Mary exports her passwords from Chrome. Bob uses a little known manager whose columns are `site`,
`user` and `secret`.

- **One screen for every CSV.** The page reads the first line (the names of the columns), guesses which column goes
  to which field, and the owner can correct.
- **Fields**: Title, Web address, Login, Password, Notes and Procedure, each with the first value of the chosen column (the password
  hidden, with "Show").
- A name that is not recognised leaves the field empty, and the owner chooses the column (`secret` for Bob).
- "Preview" needs "Title" or "Web address" ("Password" is not required, see below). Without a title column, the title comes from the
  address.
- **Home made CSV files must work too**, with more columns or fewer columns than a browser export.

Rejected: asking first "Chrome, Edge, Firefox or Bitwarden?" (no help for Bob, breaks when a browser renames its
columns); choosing everything by hand (tedious, and the names can almost always be recognised).

The names of the columns of each browser are still to check on real exports made with fake accounts.

### More columns, fewer columns

Example: Mary keeps a table `service, adresse, login, mdp, contrat n°, téléphone, étapes`. Bob only has
`service, notes` ("Safe at the bank", "Key at Paul's").

- **"Procedure"** is one of the fields (`étapes` for Mary).
- **More columns**: the page lists them, and the owner ticks those to copy into "Notes", as `contrat n°: 4521`. None
  is ticked at first, and the page says what is left out.
- **Fewer columns**: the field stays empty. Only "Title" or "Web address" is required. **"Password" is not**, so Bob
  can import.

Rejected: leaving columns out without saying it (Mary believes her contract numbers are imported); copying every column
into "Notes" (browser exports add identifiers and dates, useless in hundreds of entries); keeping "Password" required.

### What is already there

Example: Mary's vault holds her car insurance, and Amazon with a procedure that she wrote. Her CSV holds the
motorbike insurance (same address and login, other notes), Amazon again, and 4 identical Google lines.

- **A line is skipped only when everything it brings is already in an entry**, letter for letter. Its empty fields do
  not count, nor does a title that the page made from the address. Nothing is cleaned up.
- The same rule applies between two lines of the file and between a line and the vault: the motorbike is added, Amazon
  is skipped, Google gives one entry.
- **An import only adds.** It never changes nor deletes an entry. So a changed password gives a second entry next to
  the old one, which keeps the procedure and "Visible to"; nobody sees the new one yet.
- **The summary names these entries**: "Check these entries, another one has the same web address and login: Amazon."
- **The summary is always shown**: "256 lines read, 243 entries added, 13 already in your vault."
- **No other search for duplicates**: cleaning up is up to the owner. The user guide advises to remove duplicates in
  the spreadsheet before the import, and warns that a spreadsheet can spoil a password when it opens a CSV.

Rejected: "Keep mine" or "Use the new password", line by line (the largest piece of code; first decided, then replaced
the same day); "same entry" as same web address and login only (the motorbike insurance is lost); strictly
identical fields, empty ones included (every entry with a procedure is added again); adding the new password without
saying it (the beneficiary only sees the old one, and nobody knows); comparing the site name only; making the vault
match the CSV (entries disappear with their procedures); a report of the duplicates.

### The preview is mandatory

- **Nothing is added before the owner has seen the preview** (a "dry run"), with no way to skip it.
- **The owner can give up until the last moment**: "Cancel" stays there until they confirm the import.

### The preview screen

Example: Mary has chosen her columns and presses "Preview".

```text
Preview of the import. Nothing is added yet.

256 lines read
243 entries to add
 13 already in your vault: the people you tick will see them too

Check these entries, another one has the same web address and login:
  Amazon
Columns left out: favorite

Entries to add   [ search           ]
  > Assurance moto     maaf.fr          mary@example.com
  v Google             google.com       mary@example.com
        Password  ........  [Show]
        Notes     contrat n°: 4521

Who can see these 243 new entries?
  [ ] RAZOWSKI, Bob
  [ ] SKYWALKER, Anna

Something wrong?                                   (bold)
Cancel, correct your CSV file, then import it again.

        [ Back ]   [ Cancel ]   [ Add 243 entries ]
```

- "Back" returns to the choice of the columns, "Cancel" gives up.
- The list shows 5 rows and scrolls in its box, as the entries of the vault do, with a search above from 5 entries
  (test by hand of 2026-12-26).
- A line of the list opens to check the accents and the columns. The password stays hidden until "Show".
- **The page kindly proposes to stop there**, to work on the CSV again and to start a new import.
- **No checkbox** to leave lines out: the owner corrects the file, or deletes the entry afterwards.
- After "Add", the same summary is shown. The file is written at "Save" only.

Rejected: checkboxes line by line (code and tests for little gain); numbers without the list (a wrong column goes
unseen); every password shown.

### "Visible to"

Confirmed on 2026-12-26: with beneficiaries, a batch added with nobody ticked blocks "Save", as any entry without a
reader does (V-03). The preview warns. Kept so, and watched with the beta testers. Rejected: everybody ticked at first
(Bob would see passwords that Mary did not choose to give); "Add" disabled while nobody is ticked (no way to add first
and share out later); saving entries without a reader (changes a rule of the whole vault).

Example: Mary has two beneficiaries, Bob and Anna, and 243 entries arrive. A new entry is seen by nobody.

```text
Who can see these 243 new entries?
  [ ] RAZOWSKI, Bob
  [ ] SKYWALKER, Anna
You can change this later, entry by entry or person by person.
```

- **One choice in the preview, for the whole batch.** Nobody is ticked at first. Without a beneficiary, the block is
  not there.
- **The people ticked also see the entries that are already in the vault.** Mary imports `bob.csv` for Bob, then
  `anna.csv` for Anna, and both hold Netflix: the second time Netflix is skipped, and Anna gets it too. The preview
  says it: "13 already in your vault: the people you tick will see them too." An import never takes a visibility
  away, and never changes the content of an entry.
- **User guide**: advise, as a good practice, one import per person or per group of people (one CSV file for Bob,
  another one for what Bob and Anna both see).

Rejected: nothing at the import (Mary has to find the new entries among the old ones); a "Just imported" filter on the
screen of a beneficiary (more code, gone when the file is opened again); a choice line by line in the preview.
For an entry already there, also rejected: leaving it as it is (Anna does not have Netflix and nobody notices); adding
it a second time (a duplicate, and a new password changes only one of them); naming them for the owner to tick.

### Limits

Example: Mary's vault holds 900 entries and her CSV brings 243 new ones: 99 places are free. One line has
notes of 15,000 characters, another one has no title and no address.

- **More than 999 entries**: nothing is imported. The preview says it and "Add" is disabled: "243 entries to add, only
  99 free places. Remove lines from your CSV file, or entries from your vault."
- **A line that cannot be imported** (a field too long, neither title nor web address) is left out and named in the
  preview, the others are imported. A text is never cut (F-50).

```text
2 lines cannot be imported:
  line 17   Notes too long (15,000 / 10,000)
  line 203  no title and no web address
```

- **A file above 10 MB** is refused without being read. A few hundred passwords weigh far less than 1 MB.

Rejected: importing the first 99 (an arbitrary cut, and Mary does not know which ones are missing); refusing the whole
file for one line too long; cutting the text.

### The CSV file left on the disk

Example: Mary exports from Edge. `passwords.csv`, with 243 passwords that anyone can read, stays in
"Downloads", sometimes copied to a cloud. A browser forbids Kinlight to delete it.

```text
256 lines read, 243 entries added, 13 already in your vault.

1. Save your vault.
2. Then delete your CSV file, and empty the trash: it holds your
   passwords in clear. Kinlight cannot delete it for you.
```

- **The message comes with the summary**, after "Add", and stays until "Save".
- **Save first**: if Mary deletes the CSV file and closes without saving, the import is lost.
- **User guide**: never send this file by email, check that no cloud holds a copy, and delete it also after an import
  that was given up, once done with it.

Rejected: a box "I have deleted the file" (the page can check nothing, people tick without reading); the user guide only
(the most serious risk of the import); a warning before the file is chosen (nothing to do yet).

### Tests

- **Every rule of the import has automated tests**, with made up CSV files.
- **Tests are added from the feedback** of the beta testers, then of the users. A reported file is rebuilt with made up
  data: the real CSV holds passwords in clear, and is never asked for nor kept.

## Decided while coding

Confirmed on 2026-12-26. Example: the vault holds three `google.com` accounts, the CSV file has a line with
`google.com` and no login, and Mary ticks Bob.

* **A line that several entries hold gives the ticked people one of them only**: the one exactly the same, else the
  first. Rejected: all of them (Bob would see passwords that the file never held).

## Choices made while coding, confirmed on 2026-12-26

* The title made from an address is its host as written: `www.` stays.
* A line break inside a value is stored as `\n`, as when it is typed in the page.
* When two new lines have the same web address and login, both are named in "Check these entries".

R30 is checked with the engine only: the two independent decoders read the sample vaults, not an imported one.

## To check

* The names of the columns of each browser, on real exports made with fake accounts. Edge checked on 2026-12-27:
  `name,url,username,password,note`.
* The export menus of Excel, LibreOffice and Numbers. Excel on Windows checked on 2026-12-27.
* Test files with sample passwords must not be taken for leaked secrets by GitGuardian. They are in
  `test-vectors/import/`, which it leaves out (exclusion checked on 2026-12-27).

## Test plan

Written on 2026-12-26, before the code. Made up data only: every password of a test file says that it is a sample
(`SAMPLE-1`), and no test prints a passphrase. A new report from a tester adds a line here and a test.

Three levels:

* **R**, Rust tests of the engine: no browser, fast, one per rule. Most cases.
* **P**, page tests (`e2e/`, Playwright): the path through the screens, on the built file.
* **H**, by hand: what needs a real program or a real phone.

### Reading the file (R)

| # | File | Expected |
|---|---|---|
| R1 | Separator `,`, then `;`, then tab, same content | Same entries |
| R2 | UTF-8 with accents, with and without BOM | Accents kept, the BOM is not part of the first column name |
| R3 | Windows-1252 with accents, then UTF-16 | Refused: not UTF-8 |
| R4 | Quoted values holding the separator, quotes doubled and line breaks | Kept as written |
| R5 | Line ends CRLF, then LF; last line without a line end | Same entries |
| R6 | A quote never closed | Whole file refused, line number given |
| R7 | A binary file renamed `.csv` | Whole file refused |
| R8 | Above 10 MB | Refused without being read |
| R9 | "First line holds the column names" unticked | The first line is imported |
| R36 | Lines `,,,,,` in the middle and at the end, and blank lines | Ignored, not counted in "lines read" |
| R37 | An empty file, the column names only, then empty lines only | Refused: "This file has no line to import." |
| R38 | A line with 5 values for 4 columns, an unquoted comma in the password | Left out and named with its line number, the others imported |
| R39 | A line with 2 values for 4 columns | Imported, the missing fields empty |
| R40 | A line with empty values after the last column | Imported as if they were not there |

### Columns (R)

| # | File | Expected |
|---|---|---|
| R10 | The column names of Chrome, Edge, Firefox and Bitwarden | Fields guessed without a correction |
| R11 | Unknown names (`site`, `user`, `secret`) | Fields left empty, those chosen by hand are used |
| R12 | More columns, some ticked | `name: value` in "Notes" after the existing note, the others reported as left out, an empty value adds nothing |
| R13 | `service, notes` only | Imported, no password |
| R14 | No title column | Title is the name of the site of the address |
| R15 | A column "Procedure" with several lines | One step per line |
| R16 | `0042`, spaces around a password, `=1+1`, `<img src=x>` | Kept letter for letter |

### What is already there (R)

| # | Vault and file | Expected |
|---|---|---|
| R17 | The same file imported twice | Second time: nothing added, all "already in your vault" |
| R18 | Entry with a procedure and a note written by hand, then the file again | Skipped |
| R19 | 4 identical lines | 1 entry, 3 already there |
| R20 | Car insurance in the vault, motorbike in the file (other notes) | Added |
| R21 | Password changed | Added, the old entry unchanged, named in "Check these entries" |
| R22 | Entry renamed by hand, file without a title column | Skipped: a made up title does not count |
| R23 | Entry renamed by hand, file with a title column | Added |
| R24 | No web address (title and login) | Same rules on the title |
| R25 | `https://www.example.com` in the vault, `example.com` in the file | Added: nothing is cleaned up |
| R26 | Any import | No existing entry is changed or removed |

### "Visible to" (R)

| # | Case | Expected |
|---|---|---|
| R27 | Nobody ticked | The new entries are seen by nobody |
| R28 | Bob ticked | Bob sees the new ones and the ones already there, and nothing else |
| R29 | Netflix already seen by Bob, imported again for Anna | Bob and Anna see it, once |
| R30 | The saved vault opened by Bob, by Anna and by the two independent decoders | Each sees what the preview said |

### Limits (R)

| # | Case | Expected |
|---|---|---|
| R31 | 900 entries, 99 new lines, then 100 | 99 accepted, 100 refused as a whole |
| R32 | 999 entries, a file that holds only known lines | Accepted: nothing to add, the ticks apply |
| R33 | Each field at its limit, then one character above | Imported, then left out and named with its line number |
| R34 | "Notes" above the limit only once the ticked columns are added | Left out and named |
| R35 | A line without title and web address | Left out and named |

### Screens (P)

| # | Case | Expected |
|---|---|---|
| P1 | Owner, then beneficiary | Only the owner has "Import from a CSV file" |
| P2 | File, columns, preview, "Add", save, open the file again | Entries there, summary with the right numbers |
| P3 | "Cancel" at the columns and at the preview, "Back" from the preview | Vault unchanged and not marked as changed |
| P4 | "Add", then "Lock and lose my changes" | Nothing imported |
| P5 | Preview | Passwords hidden until "Show"; without a beneficiary, no "Who can see" block |
| P6 | More than 999 entries | "Add" disabled, message with both numbers |
| P7 | Summary after "Add" | Reminder to save, then delete the CSV file; gone after "Save" |
| P8 | HTML in every column, column names included | Stays text (F-47) |
| P9 | A file that is not UTF-8 | Message and link to the user guide |
| P10 | The whole import | No network request |

### By hand (H)

| # | Case |
|---|---|
| H1 | Real exports of Chrome, Edge, Firefox and Bitwarden, made with fake accounts |
| H2 | A table saved by Excel (Windows and Mac), LibreOffice and Numbers, following the user guide |
| H3 | 999 lines on a computer, then on an Android phone: time, and the page stays usable |
| H4 | An Android phone: choose a CSV file in the file picker |
| H5 | A beta tester imports their own export, without help; only what stops them is noted, never the file |
