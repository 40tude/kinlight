# CSV import

Status: open

## History

* 2026-12-26 : Initial document: every product decision taken; test plan and code to do.

## Question

How does an owner fill a vault from a CSV file (F-45), exported by a password manager or home made? Needed before
`0.1.0`: several hundred passwords are not typed by hand.

## Decision

Decided on 2026-12-26. Nothing is coded.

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

Something wrong? Cancel, correct your CSV file, then import it again.

        [ Back ]   [ Cancel ]   [ Add 243 entries ]
```

- "Back" returns to the choice of the columns, "Cancel" gives up.
- A line of the list opens to check the accents and the columns. The password stays hidden until "Show".
- **The page kindly proposes to stop there**, to work on the CSV again and to start a new import.
- **No checkbox** to leave lines out: the owner corrects the file, or deletes the entry afterwards.
- After "Add", the same summary is shown. The file is written at "Save" only.

Rejected: checkboxes line by line (code and tests for little gain); numbers without the list (a wrong column goes
unseen); every password shown.

### "Visible to"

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

## To check

* The names of the columns of each browser, on real exports made with fake accounts.
* The export menus of Excel, LibreOffice and Numbers.

## Test plan

To write before the code.
