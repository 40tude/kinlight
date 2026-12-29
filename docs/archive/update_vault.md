# Update an existing vault to a newer page

Status: decided

## History

* 2026-12-22 : Coded for `0.1.0-alpha.9` and moved to `archive/`.
* 2026-12-22 : Initial document: threats and nine decisions, taken one at a time with the author.

## Question

A vault file holds its own page, and "Save" copies that page. How does an owner get a fixed or newer page into an existing
vault, without typing the entries again and without opening a door to an attacker?

## Example

Mary created her vault with `alpha.6`, typed 40 entries and invited Bob. That page has a bug: "Edit" on a beneficiary does
nothing from 5 entries. The bug is fixed since, but every "Save" of Mary writes the old page again. Without an update, she
would have to create a new vault, type 40 entries and invite Bob again.

## Threats

Reading an old file is a small risk if the rules below are kept. The serious risk is a fake Kinlight.

### A fake "new Kinlight"

Mary receives a mail: "A bug is fixed, here is the new version, update your vault." The page looks real. She chooses her
file and types her passphrase, and the page sends everything to the attacker.

- The rule that forbids the network does not help: the attacker removes it from their page.
- A page cannot prove that it is genuine: a fake one shows the same proof.
- An attacker can do this without any update button, because the format is public. The button makes the move look normal.

Only measures outside the code reduce this risk: one official place to download from, with a checksum, and a sentence in
the guide: "Kinlight never sends you an update by mail. Only the owner updates, a beneficiary has nothing to download."
The risk remains.

### A trapped file chosen in the genuine page

| The attacker tries | Result | Condition |
|---|---|---|
| To put code in the old file | Nothing runs | The file is read with `DOMParser` (inert), and only text is taken from it |
| To get that code into the saved file | Impossible | Only the JSON written again by the engine is saved, never the original text |
| To forge a vault that opens as owner with Mary's passphrase | Impossible without her passphrase or her owner public key, which is not readable in the file | None |
| A huge file or extreme parameters | The page is slow, nothing leaks | Existing bounds on the key derivation, plus a maximum file size of 100 MiB |

### A genuine but old file

Mary removed Bob. Bob sends her an old file: "here is the latest one I have". She updates it and sends it to everybody: Bob
is a beneficiary again, and old passwords come back with a recent date. Everything is genuine, the cryptography sees
nothing. The page cannot know that a newer file exists. Decisions 3 and 5 reduce the risk.

A beneficiary can already alter an entry that they are able to read (`docs/FORMAT-v1.md`, section 9). The update changes
nothing to this, as long as Mary starts from her own file.

## Decision

Decided on 2026-12-22. The same text is summed up in `docs/archive/decisions_from_status.md`.

### 1. Where the update starts

The new creator file has a second button, "Update a vault I already have". Mary chooses a file of her own.

```text
+--------------------------------------+
| Kinlight vault                       |
| [ Create my vault ]                  |
|                  or                  |
| [ Update a vault I already have ]    |
| Choose the latest vault that you     |
| saved. Never use a file that someone |
| sent to you.                         |
+--------------------------------------+
```

Rules:

1. The old file is read as data, never run and never inserted in the page.
2. The saved file holds nothing from the old one, except what the engine decrypted and wrote again. A test with a trapped
   file checks it.
3. The screen says to choose a file that you saved.
4. The threat of a fake Kinlight is written in the specification and in the guide.

Rejected: an update from the network (the page forbids it), a developer command (Mary cannot run it), a button in every
vault to open another file (an old page would take the vault with its old code), and no update at all.

Until releases are published, the author gives the new creator file.

### 2. What is taken from the old file

The whole vault, nothing of the page.

```text
old file                              new file
+---------------------------+
| page (code, style, texts) |  --X--  page: the one of the new creator
| kinlight-vault block      |  ---->  vault, written again by the engine
| kinlight-owner block      |  - ->   shown only, then written again
| program version           |  - ->   compared only, see 9
+---------------------------+
```

Entries, procedures, beneficiaries and "Visible to" are kept, and so are the salt and the public keys: same passphrases,
nobody to invite again. A damaged entry follows the existing rule: the owner accepts the loss before saving.

Rejected: importing the entries into a new vault (new salt, so Bob must be invited again), choosing which entries to take
(one more screen, and a risk to forget some), and taking a part of the old page (the door for an attack).

### 3. A file that is not the latest

The vault opens on a screen that asks whether it is the latest one, with the file version, the beneficiaries and the
entries in the usual lists (folded or searchable from 5). Nothing is written before "Save".

```text
+------------------------------------------+
| NOT updated yet.                         |
| Is this your latest vault?               |
| File version: 20260112_093015 (UTC)      |
| Check it, then press Save.               |
|  [ Save ]     [ Choose another file ]    |
+------------------------------------------+
| Beneficiaries (7)                    [v] |
+------------------------------------------+
| Entries (40)      Search: [__________]   |
|   Bank                                   |
|   Email                                  |
+------------------------------------------+
```

Rejected: a separate control screen before the vault (it showed the same lists twice; the price of dropping it is that
Mary can press "Save" without reading the date), refusing old files (nothing says that a file is the latest), a warning
above some age (a vault one year old can be the latest), a sentence alone (it may not be read), and asking for two files
to compare them (heavy on a phone).

Limit: two files with the same people and the same number of entries differ only by their date.

### 4. Only the owner updates

The proof that the vault is Mary's is that her passphrase opens it as owner. The name under the screen proves nothing: it
is in clear and anyone can change it.

A beneficiary passphrase is refused, and no entry is shown:

```text
+------------------------------------------+
| Only the owner can update this vault.    |
| Keep your file: it still opens.          |
|  [ Choose another file ]                 |
+------------------------------------------+
```

The passphrase screen of the update only opens: no "Confirm your identity with the owner" block.

The "Wrong passphrase" message of this screen keeps the advice about spaces and leaves out "Prove my identity",
a button that the screen does not show.

Rejected: opening read-only for a beneficiary (Bob would believe that his vault is updated), and keeping the invitation
block (a guest would be invited from the wrong file).

### 5. Saving

The vault opens marked as not saved (screen of decision 3). The owner may edit before saving. Lock or close asks the usual
question about lost changes, and the old file stays as it was. After the save: "Your vault is updated."

Rejected: saving automatically (a file with old content and the newest date would exist before the owner saw it), saying
nothing (the owner leaves and believes that it is done), and "successfully updated" before the save (the owner stops
reading there).

### 6 and 7. The old file and the copies of the beneficiaries

One message after the save:

```text
+------------------------------------------+
| Your vault is updated.                   |
|                                          |
| New file:                                |
|   kinlight_vault_..._20261222_140000.html|
|                                          |
| Send it to:                              |
|   Beneficiaries (7)                  [v] |
|                                          |
| Open the new file once, then delete:     |
|   kinlight_vault_..._20260112_093015.html|
+------------------------------------------+
```

- The old name is the name of the chosen file, not the name of the page, which is the creator.
- "Open once, then delete", in this order: if the download failed, the old file is still there. The old file keeps the old
  page: editing and saving it would undo the update.
- All beneficiaries are named, although no view changed, because the page changed for all. This is an exception to the
  rule of 2026-12-18. The list is folded from 5. Without a beneficiary, this part is not shown. Later saves follow the
  usual rule.
- The guide, not the page, explains that old files still open without the latest fixes, and that other copies (USB,
  cloud) should be deleted too.

Rejected: keeping the old file as a backup (two files that look alike), giving the new file the same name (the browser adds
"(1)"), saying nothing, naming nobody or only the people whose view changed (nobody would be named), and a sentence
without names (the owner may forget one person).

### 8. A different format

| Period | Rule |
|---|---|
| Before release `0.1.0` (fake data only) | No conversion code. A vault that cannot be read is refused, and a new one is created |
| From release `0.1.0` | Every newer page reads every vault saved since `0.1.0`, and converts it **without loss** |

"0.1.0" is the version of the program, not of the format.

- No field is ever removed. A field that must go has its content moved, for example to the end of the notes. So there is no
  warning screen and no choice to make.
- The vault gets a format revision next to the format name: `"format": "kinlight-v1"` changes when everything is
  incompatible, `"revision": 1` grows when a field is added. It must exist from `0.1.0`.

Message of the update when the file cannot be read, until `0.1.0`:

```text
+------------------------------------------+
| This vault cannot be updated. The file   |
| is damaged, or was made with an older    |
| test version.                            |
|  [ Choose another file ]                 |
+------------------------------------------+
```

Example: in `alpha.3`, the file said `fiches` where it now says `entries`, under the same format name. "This file is
damaged" alone would send Mary to try all her copies.

Rejected: converting alpha vaults (code and tests for fake data), converting "at best" with losses that the owner accepts
(code and a screen for a case that can be forbidden), and using the program version as the format number (it changes when
the format does not).

This does not settle what the freeze of the format covers.

### 9. A page older than the vault

A page updates only vaults of its own version or older. It refuses a file with a newer program version or a newer format
revision.

```text
+------------------------------------------+
| This Kinlight is older than your vault.  |
|   Your vault:     0.3.0                  |
|   This Kinlight:  0.2.0                  |
| Get the latest Kinlight and try again.   |
|  [ Choose another file ]                 |
+------------------------------------------+
```

The program version of the chosen file is read in its page, as data (`data-version` of the footer). Vaults saved before
`alpha.8` have none and count as older. Versions compare as in Semantic Versioning: `alpha.10` is after `alpha.9`, and
before `beta.1`. The rule must exist in the first page that can update.

Rejected: warning and going on (it breaks "without loss"), comparing the format only (fixed bugs would come back without
a word), and checking nothing.

## Image

<img src="../assets/flow_09_update_vault.webp" alt="Update a vault: only the vault is taken from the old file, the page comes from the new creator" width="100%">
