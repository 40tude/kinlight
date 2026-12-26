# Kinlight roadmap

Status: open

## History

* 2026-12-26 : CSV import (F-45) moved before `0.1.0`, into the beta.
* 2026-12-26 : Beta: independent decoder in Rust done, the JavaScript one moved to its own folder.
* 2026-12-26 : `beta.1`: the beta starts.
* 2026-12-26 : Beta: Safari is tested during the beta, no longer before it.
* 2026-12-26 : Beta: the freeze of the format moved to "Done so far (betas)".
* 2026-12-26 : Freeze of the format settled: no field added before it; a witness vault is added to `0.1.0`.
* 2026-12-26 : Core of the format settled; independent review after `0.1.0`, not blocking.
* 2026-12-26 : Freeze of the format: adding fields later is settled (open question 2).
* 2026-12-26 : Beta: the decision on the freeze of the format is to settle before the tests.
* 2026-12-26 : Beta: tests 3 to 12 and 16 to 18 done, moved to "Done so far (betas)".
* 2026-12-26 : Beta: the three lines of tests split into one line per test.
* 2026-12-24 : Beta: hand tries of `alpha.14` added.
* 2026-12-24 : `alpha.14`: size limits and 999 entries tagged.
* 2026-12-24 : Size limits and 999 entries decided and coded (F-50), moved to "Done so far".
* 2026-12-24 : The product is named Kinlight; "Done so far" split into alphas, betas and releases; the name and the address of the user guide are in betas.
* 2026-12-24 : `alpha.13`: newer version link and icon moved to "Done so far".
* 2026-12-24 : Newer version: a link to a page of the guide, decided and coded, not published.
* 2026-12-24 : First release published (`alpha.12`), moved to "Done so far".
* 2026-12-24 : Release to download decided and written (workflow, guide), first release on `alpha.12`.
* 2026-12-24 : Preliminary user guide published and its link tagged, moved to "Done so far". Added: know about a newer version.
* 2026-12-23 : Preliminary user guide decided and written.
* 2026-12-23 : Browser and people tests already done moved to "Done so far".
* 2026-12-23 : "Save the file again" decided, coded and moved to "Done so far".
* 2026-12-23 : Ticking the steps and the private note of a beneficiary are not planned, later versions renumbered.
* 2026-12-22 : Automated tests of the page moved to "Done so far".
* 2026-12-22 : Ticking the steps of a procedure moved before the beta, later versions renumbered.
* 2026-12-22 : CI workflows written.
* 2026-12-22 : CI and automated tests of the page are two lines, CI first.
* 2026-12-21 : Added the section "To place": spec items that no line of the roadmap covered.
* 2026-12-21 : Initial document: first draft to complete and agree on. Not decided yet.

## How to read this

* One line per feature, in the version where it is planned. **No dates**: the roadmap says what and in which order.
* Versions follow `docs/DEVELOPERS.md`, "Versioning": alphas and betas lead to `0.1.0`, then one minor version per main feature, then `1.0.0`.
* State: **done**, **in progress**, **to decide** (a product decision is missing), **planned**.
* Fixes alone are patches (`0.3.1`) and are not listed.
* Requirement ids (F-21, S-11...) are those of `docs/SPECIFICATION.md`. `#6` is a GitHub issue.
* Placement after `0.1.0` is a proposal in order of usefulness. Reorder freely.
* This file is a draft in `docs/open/`.

## Done so far (alphas)

| Feature | Source |
|---|---|
| Create a vault, passphrase drawn and typed back | F-43 |
| Open a vault, one view per person, wrong passphrase message | V-01 to V-06, S-10 |
| Owner edits entries, "Visible to", save with a new file name | F-40 to F-42 |
| Invite a person: invitation code, 4 control words, "Prove my identity" | I-01 to I-10 |
| Rename, edit and remove a beneficiary, entries given to others | V-08, V-03, S-08 |
| Lists, search and dropdowns for many entries and people | V-10 to V-12, F-46 |
| Plain text only, web address warning, damaged entries, late clock | F-47, F-48, S-14, A-04 |
| iPhone and iPad: the file says to use a computer or an Android phone | C-03 |
| No "Copy" button next to a password (decided on 2026-12-22) | E-05 |
| One vocabulary in the screens: "vault" inside Kinlight, "file" outside | `docs/archive/decisions.md`, "vault and file" |
| Under the first screen: program version, test notice, name of the owner | F-49 |
| Sample data in English | #1 |
| Update a vault to a newer page, from the creator page | A-10 |
| CI on GitHub: format, lints, Rust tests, Node.js decoder, page build, dependency audit | `docs/DEVELOPERS.md`, "Tests" |
| Automated tests of the page, first four scenarios, run by the CI (the later ones stay in the issue) | #6 |
| "Save the file again" under the message of a save | F-42 |
| Firefox tried by hand on a computer; on Android, Chrome or Edge | C-03 |
| First tries with real people (`alpha.3`), then simpler screens | I-08 |
| Preliminary user guide: owner, beneficiary and Q&A pages, illustrated, published online | #3 |
| The link "How to use Kinlight" under the first screen (`alpha.11`) | #3 |
| A GitHub release holds `kinlight_creator.html` and its checksum, with a way to report a problem (`alpha.12`) | `docs/DEVELOPERS.md`, "Releases" |
| "Is there a newer version of Kinlight?": a link under the first screen to a page of the guide (`alpha.13`) | A-10 |
| An icon in the browser tab: vault, creator file and user guide (`alpha.13`) | `docs/archive/decisions.md`, "icon" |
| Size limits: every field of an entry, the names, 999 entries (`alpha.14`) | F-50 |

## Done so far (betas)

| Feature | Source |
|---|---|
| The product is named Kinlight (decided on 2026-12-24) | `docs/archive/product_naming.md` |
| A final address for the user guide: `40tude.github.io/kinlight/` | #3, `docs/DEVELOPERS.md` |
| What the freeze of the format covers is decided, and the format is ready to be frozen (2026-12-26) | `docs/archive/decisions.md`, "Decided on 2026-12-26" |
| A second independent decoder, in Rust; each decoder folder runs on its own | `docs/STATUS.md`, "Decided on 2026-12-26, decoders" |

| # | Test done | Source |
|---|---|---|
| 3 | Computer, Chrome: create a vault, add an entry, invite a beneficiary, save, open the new file as this beneficiary | C-03 |
| 4 | Computer, Edge: the same steps as with Chrome | C-03 |
| 5 | Android phone, Chrome: open a vault received by mail, then the same file from "Downloads" | C-03 |
| 6 | Android phone, Edge: the same steps as with Chrome | C-03 |
| 7 | Android phone, as owner: edit an entry, save, find the new file and open it | C-03 |
| 8 | A second Android phone, older: open a vault and note the time it takes | C-03 |
| 9 | iPad: the file only shows the sentence that says to use a computer or an Android phone | C-03 |
| 10 | Spouse in the same room, no help: invitation on two devices. Note the time, the mistakes, and whether the 6 words are read aloud | I-08, I-09 |
| 11 | A person by phone, no help: invitation code, "Prove my identity", 4 control words. Note where they are stuck | I-08, I-09 |
| 12 | The same person, when the new file arrives: they open the new one, not the first one | I-08 |
| 16 | An owner sends the empty vault first, adds the beneficiary, then adds entries, ticks "Visible to" and sends the last version. The beneficiary sees these entries | I-08, V-02 |
| 17 | Phone, size limits: paste a too long text in "Notes" of an entry. The count asks to shorten it and nothing is saved | F-50 |
| 18 | Computer, size limits: rename a beneficiary with a first name of more than 100 characters. The name is refused | F-50 |

## Done so far (releases)

Nothing yet.

## Toward 0.1.0: alpha

Fake data only. Tag `0.1.0-alpha.N` when a feature is finished and tried.

No feature left: see "Done so far (alphas)".

## Toward 0.1.0: beta

Fake data only, given to people whom nobody helps. Tag `0.1.0-beta.N`.

* Import from CSV (a password manager) (F-45), designed in `docs/open/csv_import.md`
* Create a roadmap page for the web site to let people know what "may" come next
* Notes for the user guide, page "Prepare your CSV file" (`docs/open/csv_import.md`)
    * How to save a file as CSV UTF-8 in Excel, LibreOffice and Numbers (menus still to check)
    * UTF-8 only; separator `,`, `;` or tab, detected
    * First line: the names of the columns. A title or a web address is required, other columns can go to "Notes"
    * A spreadsheet can spoil a password when it opens a CSV file (Excel turns `0042` into `42`)
    * Remove duplicates in the spreadsheet before the import
    * Good practice: one import per person or per group of people
    * Nothing is added before the preview is confirmed: it is the way to test a file
    * Never use an online CSV checker: it receives every password
    * The CSV file holds the passwords in clear: never send it by email, check that no cloud holds a copy
    * Save the vault first, then delete the CSV file and empty the trash, also after an import that was given up

### Tests

| # | Feature | State | Source |
|---|---|---|---|
| 1 | Mac, Safari: open a vault, edit an entry, save, open the new file | planned | C-03 |
| 2 | Mac, Safari: the icon shows in the tab, for the vault file and for the user guide | planned | C-03 |
| 13 | The beneficiary, one week later: they open the vault with their paper and find one password | planned | I-08 |
| 14 | An owner who starts alone, with the user guide only: create a vault, add 5 entries, save | planned | I-08 |
| 15 | The same owner: invite one beneficiary, save, send the file. Check that they send the new one | planned | I-08, F-42 |



## 0.1.0: first release

Real data is allowed (decided on 2026-12-21).

| Feature | State | Source |
|---|---|---|
| The format `kinlight-v1` is frozen | planned | `docs/archive/decisions.md`, "Decided on 2026-12-26" |
| A witness vault that never changes, and a test that opens it with every later version | planned | `docs/archive/decisions.md`, "no field added before the freeze" |
| Complete user guide, tested by people who follow it alone | planned | #3 |
| Minimum browser versions written | planned | C-03 |
| Real people succeed again on the final screens | planned | I-08 |

## After 0.1.0: one main feature per version

Proposed order.

| Version | Main feature | State | Source |
|---|---|---|---|
| 0.2.0 | "Start here": priority entries shown first | planned | E-02, F-22 |
| 0.3.0 | The owner changes their own passphrase | planned | S-11 |
| 0.4.0 | Criticality red, orange, green, and a coverage table | planned | K-01, K-02 |
| 0.5.0 | Richer entries: 2FA, recovery codes, devices, phone unlock code, alerts | planned | 4.1, B-01 to B-04 |
| 0.6.0 | Dependencies between entries, warning on circular ones | planned | F-10, F-11 |
| 0.7.0 | Who sees what: a summary table, and a preview as one person | planned | V-07 |
| 0.8.0 | Templates per service, and standard procedures | planned | F-01 to F-05, F-23 |
| 0.9.0 | Built-in emergency procedure, owner deceased and phone destroyed | planned | 4.8 |
| 0.10.0 | Printable page for the vital secrets, and "how to open this vault" | planned | A-06, L-03, L-04 |
| 0.11.0 | Guided assistants for the owner | planned | W-01 to W-06 |
| later | Full text search and filters, welcome message, automatic lock after idle time, access that needs a second person, import from JSON or Markdown | ideas | F-46, E-06, `docs/open/ideas.md` |

## To place

Found by crossing this file with `docs/SPECIFICATION.md` on 2026-12-21. No line of the roadmap covered them. Each one needs a version, or an explicit "not planned". Nothing is placed yet.

### Features

| Feature | Source | Note |
|---|---|---|
| A step of a procedure cites an entry, and its secret shows in one click. Entry names unique, a missing reference flagged, references updated when an entry is renamed | F-20, use case 3 | "M" requirement, today a procedure is a numbered list only |
| Other entry types: offline secret, contract or insurance, useful contact, subscription, digital wish | 4.1 | Only the online account and the device are in 0.5.0 |
| Attachments (scan, PDF) and a maximum file size | 4.1, 6, 10 | Some webmails refuse above 20 to 25 MB |
| Other languages, French first, with a strings file added and the language chosen from the browser | F-44 (C) | The page is ready: all texts are in one file |
| Update reminder for the owner: frequency, channel without a server | use case 7, W-03 | Today the guide only advises "about once a year" |
| Deferred access: after a delay, a death certificate, or a copy left with a notary | section 3 | "Access that needs a second person" is only an idea in the last row above |
| Graph of the access path to each critical account | F-12 (C) | |
| Dated steps, such as "renew before March 15" | F-24 (C) | |
| "Cold access path": for each critical account, computed without the phone, flagged when none exists | 5.2 | Needs the 2FA fields of 0.5.0 and the dependencies of 0.6.0 |
| Guides to generate the recovery codes of the main services, and a "first power-on of the phone" procedure | 5.2 | Content more than code, close to the templates |
| How to document passkeys, physical keys and hardware wallets | 5.2 | A product question first |
| A paper copy of a passphrase at a notary, and sharing a secret among people | I-07, section 7 | To review: a lost passphrase is lost for good since 2026-12-20 |
| Dependencies copied into the repository with their licenses | L-06 | Today they are only pinned by `Cargo.lock` |

### Decisions and work that are not features

| Item | Source | Note |
|---|---|---|
| Check the trademark and the domain of the name Kinlight | section 11, `docs/archive/product_naming.md` | The name is chosen (2026-12-24), these checks are not done |
| Legal warning about signing in to the account of a deceased person | 5.2, 10 | Written in the guide, or shown by the page |
| Independent review of the cryptography and of the page | S-09, `docs/open/robustness_checked.md` | After `0.1.0`, does not block it (decided on 2026-12-26). Free or funded help to look for |
| Write the threat model | section 7 | Also a criterion of `1.0.0` |
| Emergency procedure for countries other than France | 4.8 | The text is valid for France only |
| Format and license of templates | F-04, 10 | Needed before 0.8.0 |
| Where the owner keeps the most recent file, and saving from a phone | section 6, #5 | For the guide, the page does nothing |
| Research: do French or European "digital will" services handle procedures? | section 9 | Not covered by the first study |
| Write the spec requirements for what the roadmap added: automatic lock, release to download | `docs/open/ROADMAP.md` | As A-09 was written for redistribution |

## Not planned

| Feature | Why | Source |
|---|---|---|
| Firefox for Android | It does not offer to open a local file (decided on 2026-12-23) | C-03 |
| Tick the steps of a procedure | A beneficiary cannot write in the vault, and progress kept elsewhere does not survive a new file (decided on 2026-12-23) | F-21 |
| A private note of a beneficiary | Same reason | F-30, F-31 |

## Toward 1.0.0

A promise, not a date. Proposed criteria, to complete:

* The format has not needed to change since `0.1.0`.
* An owner can move any older vault to the newest page.
* The user guide is complete, and real people used the tool with it.
* Real people have used real vaults for some time, and nobody lost data.
* An independent review of the cryptography and of the page was done (`docs/open/robustness_checked.md`). It does not block `0.1.0`. If it changes the format, a new version is published and the owners update their vault (limits in `docs/archive/decisions.md`, "independent review").
* Open points of the spec that touch safety are settled: threat model, legal warning.

## Open questions

1. Beta without a user guide: no, a preliminary one is required (decided on 2026-12-23).
2. What does the freeze of the format at `0.1.0` cover? Settled: fields may be added later, none is removed; the cryptography and the container are frozen as they are (`docs/archive/decisions.md`, "Decided on 2026-12-26"). No field is added before (all decided on 2026-12-26).
3. Update of a vault to a newer page: done in `alpha.9` (A-10).
4. Is the order after `0.1.0` right? Which of these belong before it (decision 1 of `docs/open/beta_readiness.md`)?
5. Where does each line of "To place" go, or is it not planned?
