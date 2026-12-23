# Kinlight — Status

Single source of truth for progress. Read it at the start of every work session,
update it (and commit) at the end.

**Last update:** 2026-12-23
**Current phase:** V1 alpha (last tag `v0.1.0-alpha.9`), still far from the beta (criteria below, first real-user tests in `docs/tests/20261217_test_alpha_v3.md`), fake data only: Rust core and CLI decoder done, WASM bindings done, the page creates a vault, opens it, lets the owner edit and save the entries, and invites a person from start to finish.

## Done

- Spec (US English): `docs/SPECIFICATION.md`.
- CI on GitHub: format, lints, Rust tests, Node.js decoder and page build on Windows, Linux and the minimum versions,
  plus `cargo audit`. See "CI" below.
- V(-1): StatiCrypt single-file test passed (email, phone, USB). Tag `proto-v-1`.
- V0: JS multi-view mockup (one file, per-person views, Argon2id + AES-GCM) passed the
  go/no-go (email, Chrome mobile < 1 s, USB Linux, OneDrive, independent decoder). Tag `proto-v0`.
- Public repo https://github.com/40tude/kinlight with Cargo workspace skeleton.
- `CLAUDE.md` + this file.
- V1 format `kinlight-v1`, documented in `docs/FORMAT-v1.md`.
- `kinlight-core`: key derivation, entry encryption, one slot per person, JSON container,
  owner edits, passphrase generator, invitation code and 4 control words. 60 tests, clippy clean.
- `docs/DEVELOPERS.md`: guide for a developer new to the project.
- `test-vectors/v1`: sample vault, expected content, and a Node.js decoder that shares no code
  with the Rust crates.
- `kinlight-cli`: `kinlight <FILE>` opens an HTML or JSON vault, asks for the passphrase without
  showing it, and prints what this person can see. Tested on `test-vectors/v1`. The hidden input
  itself has no automated test.
- `kinlight-wasm`: everything the UI needs from the core (opening, owner edits, passphrase generator,
  invitation, saving). Errors reach the page as codes, such as `wrong_passphrase`. Tested natively;
  the whole life of a vault was also checked by hand in WebAssembly, under Node.js,
  and the saved file was read by the independent decoder.

## In progress

- `web/` UI. Done: one strings file (`web/strings.en-US.json`), lock screen, view of the
  entries, "Create my vault" screen (F-43), editing by the owner (F-40, F-41), "Visible to" checkboxes
  (V-01 to V-03), save (F-42), invitation of a guest and addition by the owner (I-01 to I-04, I-06, I-09, V-08 for
  the addition, V-09), editing and removing a beneficiary (V-08, S-08), dropdown and folded list of people (V-10), lists and search for many
  entries (V-11, F-46 titles only), check of the invitation code (I-10), damaged entries (S-14), engine in a Web Worker, network requests forbidden by the
  page itself. `cargo run -p xtask -- dist <vault.json>` builds the single HTML file; without a vault,
  it builds a blank page that offers to create one.
- Opening was checked by hand in Chrome and Edge on a PC, and on an old Galaxy (4 GB): typing and
  pasting the 6 words, locking, then opening as another person all work.
- Creation was checked in headless Chrome with a phone-sized screen, from the blank page to the
  downloaded file, which opens in the page, in `kinlight-cli` and in `decode.mjs`. Then tried by the author
  on a Galaxy S25 (see below).
- Editing and saving were checked the same way on 2026-12-16: add, edit, delete, several saves in a row,
  "Visible to" and a refused entry, the view of each beneficiary, a damaged entry, unsaved changes, a
  device with a late clock, a browser without workers, and HTML in every field. Each saved file opens in
  the page, in `kinlight-cli` and in `decode.mjs`. Automated tests of the page since 2026-12-22 (`e2e/`).
- The invitation was checked the same way on 2026-12-17: the whole story from the creation to the guest who
  opens the new file, a guest who closes the page and comes back, a wrong word typed back, a damaged code,
  a code of another vault, a name already used, a code used twice, a second guest, 11 beneficiaries, a refused
  clipboard, unsaved changes while adding a person, a browser without workers, a damaged vault. Each saved
  file opens in the page, in `kinlight-cli` and in `decode.mjs`.
- Tried by hand on a Galaxy S25 on 2026-12-17 (night): the link in a mail opens in Chrome and in Edge, a saved
  attachment opens, a guest opens the new vault, and all of it worked. The two weak points are not about the page:
  the saved attachment is hard to find again, and a page cannot be installed as an app (see "Decided on 2026-12-17,
  phone"). Not tried yet: the old Galaxy with the latest screens, a relative, a remote person.
- Renaming, removing and the dropdown were checked in headless Chrome on 360 px on 2026-12-18: duplicate name,
  cancel, removal with and without an heir, a saved and an unsaved person, the refused save, 7 and 13
  beneficiaries, search, and the saved file opened by a removed and a remaining person.
- Fixed on 2026-12-20, after alpha.7: "Edit" on a beneficiary did nothing from 5 entries (`askEdit` read the list of
  entries before it existed). The check of 2026-12-18 had not covered that case. Reproduced and checked in headless
  Chrome with 3, 4 and 5 entries, then tried by hand. A file saved before the fix keeps the bug: it carries its own
  page.

- Changes for alpha.5 (feedback F1 to F9) are coded and were checked in headless Chrome, on a computer and on a
  360 px screen, on 2026-12-18. Tagged `v0.1.0-alpha.5`. Hand tests to do are listed in
  `docs/tests/20261218_test_alpha_v4.md`.
- On 2026-12-20, after alpha.5: new lock screen with "Prove my identity", and the entries shown as a list from 5.
  Checked in headless Chrome (computer and 360 px). The list was tried by hand on a PC and adjusted (5 rows, a new
  entry arrives closed, search). The new guest screens were tried by hand and accepted. The last screen of the
  creation is shorter ("Your vault is saved"). The iPhone message was tried on an iPhone, and the search of the list
  by hand on a PC. Tagged `v0.1.0-alpha.6`.

## Next (V1)

0. Automated tests of the page (#6), run by the CI: the first 4 scenarios are written in `e2e/`, the later ones are listed in the issue
   (`docs/archive/page_tests.md`).
1. `web/` UI + `xtask` producing one self-contained HTML. To try on a phone: the update of a vault
   (tried on a PC only), above all finding the old file in the file picker.
2. Real-user tests: invitation with spouse (in person) and a remote person (by phone). They must
   check the imposed 6-word passphrase (typing errors, time, non-English speakers, spec S-04) and
   that nobody confuses the control words with the passphrase (spec I-09).
3. Real-user test of the owner: after a save, do they read the message, and which file do they open the
   next time? It must be the new one. The page cannot delete the old file, a browser forbids it.

## Decided on 2026-12-22 (guiding principles: a separate document)

Example: somebody proposes to send the file through a small server, and the answer should take one line.

- **The guiding principles have their own document**, `docs/PRINCIPLES.md`, linked from `README.md`,
  `docs/DEVELOPERS.md` and `CLAUDE.md`.
- **Seven principles** (validated on 2026-12-23): one file; built for decades, assuming that a browser still opens an
  HTML file with JavaScript; no homemade cryptography; made for the worst day; the owner decides; the page does not
  spread secrets; be honest about the limits.
- Rejected: a section of `docs/DEVELOPERS.md`, of the specification, of `CLAUDE.md` or of `README.md`, and "Warn rather
  than block" as a principle, it is a way of guiding the owner, case by case.

## Decided on 2026-12-23 (use it with care)

Example: after a divorce, Mary removes her former partner, whose old copy still opens.

- **The advice on how to use a vault is written now**, without waiting for the guide: `docs/WHY_TRUST.md`, "Use it with
  care". **3 to 5 beneficiaries** is usually enough (was "about 5" in the backlog). The warning above 10 does not change.
- Rejected: waiting for the user guide.

## Decided on 2026-12-23 (who calls to compare the control words)

Example: a hacker sends Mary their own invitation code in the name of Bob, then calls her. The 4 control words match.

- **The owner makes the call, at a number that they had before the invitation**, never one given in the message.
- Written in `docs/DEVELOPERS.md`, "Who calls whom" (with the table of attacks) and in `docs/WHY_TRUST.md`, "Use it
  with care". The reasons for each algorithm are added to `docs/DEVELOPERS.md`.
- The source, `docs/archive/back_to_crypto.md`, is translated, shortened and archived.
- Rejected: a new document with the whole translation, it would double `docs/DEVELOPERS.md`; archiving it without
  taking anything over, the rule would be lost.
- **The screen says it**: `person.compare_intro` starts with "Call the person yourself, at a number you already had".
  Spec 4.10 (step 4) and I-04 say the same. Rejected: a warning box, more to read; a box to tick, ticked without
  thinking.

## Decided on 2026-12-23 (a beneficiary writes nothing: no ticks, no notes)

Example: Bob follows the procedure of the bank. Three days later, Mary sends a new file where step 2 has changed.

- **No ticking of the steps (spec F-21): not planned.** A procedure is a text of the owner, shown as a numbered list.
- **No private note of a beneficiary (spec F-30, F-31): not planned.** The "Procedure" and "Notes" fields of an entry
  stay: the owner writes there what to do and what to know.
- Why: a beneficiary cannot write in the vault. Anything kept elsewhere is lost, or no longer matches, when the owner
  sends a new file. Asking a beneficiary to export and reload it at each new file is too much.
- This replaces "tickable procedures before the beta" (2026-12-22) and removes that criterion of the beta.
- Rejected: ticks or notes that last until the page is closed (they look as if they were kept); the storage of the
  browser (unreliable for a local file, lost with another device); a file to export and reload; a button that prints the
  steps with empty boxes (the paper can hold secrets and goes out of date); only postponing them after `0.1.0` (a later
  version would meet the same problem).

## Decided on 2026-12-23 (save the file again)

Example: Mary adds Bob and presses "Save", but her phone downloads nothing. She presses "Save" again: she gets a file,
and the message no longer says to send it to Bob.

- **"Save the file again" under the message of a save**, also after the update of a vault. It downloads the same file,
  with the same name, and the message stays. The end of the creation already had this button.
- Rejected: counting on "Save" (the list of the people to send the file to disappears); dropping the line of the
  roadmap (the need is real if a download fails).
- No need to see a download fail on a phone first: the button is cheap.

## Decisions

Full text, with examples and rejected options: `docs/archive/decisions.md`, under the same titles. A new decision is
first written here in a "Decided on" section, and moves there at the next tag.

| Date | Topic | In short |
|---|---|---|
| 2026-12-22 | tests of the page: end to end | Playwright on the built file, four configurations, no passphrase in the output |
| 2026-12-22 | tickable procedures before the beta | Replaced on 2026-12-23: no ticking |
| 2026-12-22 | CI: when it runs | Push to `main`, pull requests, by hand; Windows, Linux, minimum versions; weekly `cargo audit` |
| 2026-12-22 | update a vault to a newer page | The new creator file reads the old vault; owner only |
| 2026-12-22 | sample data in English | Sample data, tests and examples in English |
| 2026-12-22 | under the first screen | Version, test notice and name of the owner |
| 2026-12-22 | vault and file | "vault" inside Kinlight, "file" outside |
| 2026-12-22 | no copy button for a password | The page never puts a secret in the clipboard |
| 2026-12-21 | version names | Semantic Versioning; real data from `0.1.0` |
| 2026-12-20 | lost passphrase, new versions, iPhone | A lost passphrase is lost; iPhone not supported in V1 |
| 2026-12-20 | iPhone: findings | The mail preview runs no JavaScript; Shortcuts workaround, not for users |
| 2026-12-20 | less to read, after the alpha session | Shorter guest screens |
| 2026-12-20 | the list of entries | A list from 5 entries, sorted by title |
| 2026-12-20 | the guest who comes back for the call | New lock screen, "Prove my identity" |
| 2026-12-18 | feedback from the hand tests of alpha.4 | Invitation code check, many entries, folded list of people |
| 2026-12-18 | remove and rename a beneficiary | What the confirmation says; entries that nobody would see |
| 2026-12-18 | whom to send the new file to | After a save, name everyone whose view changed |
| 2026-12-18 | order and display of names | "LAST, First", sorted by last name |
| 2026-12-17 | the guest's screens | First version of the guest screens, partly replaced on 2026-12-20 |
| 2026-12-17 | text only | Entries hold plain text only |
| 2026-12-17 | web address | A badly formed address warns, does not block |
| 2026-12-17 | phone | No installable page, no icon made by the page |
| 2026-12-17 | first vault of a guest | The guest can delete it |
| 2026-12-17 | alpha | Who tests, fake data only, criteria for the beta |
| 2026-12-17 | no copy button for the passphrase | The words are copied by hand |
| 2026-12-16 | invitation screens | What travels, two choices on the lock screen, add then save |
| 2026-12-16 | save | Late clock; the page reopens the last saved vault |
| 2026-12-16 | wrong passphrase | Advice about spaces, nothing else |
| 2026-12-16 | creation screen | "save", names of the files, the owner name cannot change |
| 2026-12-16 | language | US English everywhere, all texts in one file |
| 2026-12-16 | V1 core | HPKE, X25519, 6 words, Argon2id 64 MiB and 3 passes, damaged entries |

## Backlog

- For the user guide (#3): take over "Use it with care" of `docs/WHY_TRUST.md`, with 3 to 5 beneficiaries.
- Written guide for owners and beneficiaries: list every account, invite people, when to send an update,
  which file to keep.
- Test on Firefox (desktop + mobile) and Safari (macOS).

## Open decisions

- Guest screen without "Type my passphrase again" and without the advice about other words: to confirm after the real-user tests.
- Beta without a preliminary user guide?
- Link to an online user guide: whether the guide is online at all. Proposal: one link, under the first screen only, no
  link per screen (an old file keeps its links for years).
- What freezing the format at `0.1.0` covers (the cryptography and the container, and whether entries may gain optional fields).

## Log

- 2026-12-23: "Save the file again" under the message of a save and of an update, with a check in the second page test. Tried by hand after a save; not after an update.
- 2026-12-23: A beneficiary writes nothing: ticking the steps (F-21) and private notes (F-30, F-31) are not planned. Docs updated, diagrams checked, no change.
- 2026-12-23: CI failed at random on the leak test ("Bob" spelled by the Base64 of a ciphertext). The test now ignores the ciphertexts.
- 2026-12-23: The screen that compares the control words and the spec now say that the owner calls, at a known number.
- 2026-12-23: Who calls to compare the control words decided and documented. `back_to_crypto.md` translated and archived.
- 2026-12-23: "Use it with care" added to `docs/WHY_TRUST.md`.
- 2026-12-23: The pitch moved to `docs/WHY_TRUST.md`, reviewed and linked from `README.md`.
- 2026-12-23: Seven guiding principles validated, `docs/PRINCIPLES.md`.
- 2026-12-23: Developer guide checked against the code: six gaps fixed, above all the steps to add a field to an entry.
- 2026-12-23: Past decisions moved to `docs/archive/decisions.md`, one line each kept here.
- 2026-12-23: README rewritten for a visitor of the repository. Stale notes of this file fixed.
- 2026-12-23: Table of contents in the developer guide. Guiding principles: own document, draft in `docs/open/`, none validated yet.
- 2026-12-22: The first four page tests run. `page_tests.md` archived.
- 2026-12-22: Fourth page test written: HTML pasted in every field stays text (F-47). Seen to fail with the page
  broken on purpose. No flaw found.
- 2026-12-22: Third page test written: with 5 entries, edit then removal of a beneficiary (V-03, S-08). Seen to fail
  with the page broken on purpose; no passphrase in the output.
- 2026-12-22: Page test green in the CI. Measured: Linux job 1 min 27 s; Windows job 6 min 22 s, of which 4 min to
  install the browsers. `e2e/README.md` added.
- 2026-12-22: First page test written (`e2e/`): Playwright works with the page in the four configurations. The output
  folder of the tests is not kept, because it can hold a typed passphrase.
- 2026-12-22: Automated tests of the page discussed and decided, not coded (`docs/archive/page_tests.md`).
- 2026-12-22: Tickable procedures placed before the beta in the roadmap. Roadmap path and sample data language fixed in the docs.
- 2026-12-22: CI decided and written (checks on Windows, Linux and the minimum versions; `cargo audit`). Minimum Rust
  is 1.89, not 1.88. Green on GitHub, then dependencies cached between runs.
- 2026-12-22: Tag `v0.1.0-alpha.9`: update of a vault to a newer page, tried by hand. Encryption chapter in the developer guide.
- 2026-12-22: Update of a vault to a newer page coded (`Cargo.toml` at `0.1.0-alpha.9`, format revision 1). Checked in headless Chrome, not tried by hand; no tag.
- 2026-12-22: Update of a vault to a newer page designed and decided, not coded (`docs/archive/update_vault.md`, spec A-10 and S-15, diagram 9).
- 2026-12-22: Tag `v0.1.0-alpha.8`: "vault" and "file", version and owner under the first screen, sample data in English. Issue #1 closed.
- 2026-12-22: No "Copy" button next to a password (spec E-05). Interface says "vault" inside Kinlight and "file" outside. Program version, test notice and owner name under the first screen. Sample data in English, vault regenerated.
- 2026-12-21: Version names decided (see "Decided on 2026-12-21"). Old tags renamed to `v0.1.0-alpha.N`, `Cargo.toml` at `0.1.0-alpha.8`.
- 2026-12-20: Full review before the beta (`docs/open/beta_readiness.md`). Decided: a lost passphrase is not recoverable; changes reach people only with a new file; iPhone settled for now.
- 2026-12-20: Author confirms that `v0.1.0-alpha.3` was tested with real people. Next session: full review of what is left before the beta (features and tests).
- 2026-12-20: Fixed "Edit" on a beneficiary with 5 entries or more, tried by hand. Diagrams checked, no change. No tag.
- 2026-12-20: Alpha session: less to read for a guest (screen "Your invitation" removed, shorter code screen, clearer hint). Checked in headless Chrome, not tried by hand yet. Tag `v0.1.0-alpha.7`.
- 2026-12-20: iPhone: the mail preview runs no JavaScript. A Shortcuts workaround works but is not acceptable for users. iPhone and iPad left out of V1; the blank page is replaced by a message.
- 2026-12-20: From 5 entries, the vault screen is a list sorted by title. Tried by hand on a PC, then adjusted.
- 2026-12-20: Real tests: a guest who comes back was stuck on the lock screen. New lock screen, "Prove my identity", control words only at the second visit. Checked in headless Chrome (computer and 360 px), not tried by hand; no tag yet.
- 2026-12-20: Hand tests passed (guest screens, list and search, iPhone message). Tag `v0.1.0-alpha.6`.
- 2026-12-19: Tag `v0.1.0-alpha.5` on `21b54e2`.
- 2026-12-18: Feedback from hand tests coded for alpha.5: check of the invitation code, search and "Tick all" for many entries, "Edit" a beneficiary, folded list, smaller buttons on a computer.
- 2026-12-18: Tag `v0.1.0-alpha.4` on `2670e2d`: rename and remove beneficiaries, dropdown of people, send reminder, names as "LAST, First", `entry` in the file format.
- 2026-12-18: Three diagrams added to `encryption_flow.drawio` (which code runs what, from source to one file, life of a vault), shown in `docs/DEVELOPERS.md`, whose numbered list now follows the numbers of the first diagram.
- 2026-12-18: The owner renames and removes beneficiaries; dropdown of people from 5; lists show "LAST, First"; after a save, the page names everyone whose view changed. Checked in headless Chrome, not tried by hand yet. Automated page tests: https://github.com/40tude/kinlight/issues/6
- 2026-12-18: Alpha test 2 passed (owner on a Galaxy S25 Ultra, guest on a PC): add a person, save, send the new file, open it as the guest. It works, but handling files on the phone is painful. Next: test 3, with real people.
- 2026-12-18: Five encryption diagrams in `docs/assets/encryption_flow.drawio` (source of truth: who does what, key chain, vault anatomy, invitation, save and the two vaults). `docs/assets/export_diagrams.ps1` rebuilds the `flow_NN_*.webp` images, which are shown in `docs/DEVELOPERS.md` and `docs/open/add_beneficiary.md`.
- 2026-12-18: Renamed in the code and the sample vault: Pierre is now Bob RAZOWSKI (examples and tests), and `fiche` is now `entry` everywhere, file format included (`"entries"`, ids `e_...`, `kinlight-v1/entry/` in the authenticated data). Vaults saved before this date no longer open, which is allowed until `0.1.0` (fake data only). Sample vault regenerated, passphrases unchanged.
- 2026-12-18: `docs/` reorganized (see `docs/README.md`). The specification was translated to US English and renamed `docs/SPECIFICATION.md`; requirement ids and text keys are unchanged.

- 2026-12-17: Tag `v0.1.0-alpha.3` on `d17e46f`: simpler guest screens, text-only entries, web address warning, fixes.
- 2026-12-17: Bug fixed: the question "Lock and lose my changes" stayed on screen after a save. The vault screen is now drawn again after each save.
- 2026-12-17: The 5 guest screens written in the interface and checked on 360 px. Tag `v0.1.0-alpha.2` set on them; `v0.1.0-alpha.1` stays on the commit before.
- 2026-12-17: Alpha phase started, tag `v0.1.0-alpha.1`. Criteria for the beta decided.
- 2026-12-17: Invitation screens written and checked in headless Chrome: guest, owner, message after the save.
- 2026-12-16: Invitation screens discussed step by step and decided.
- 2026-12-16: The owner edits the entries, chooses who sees them and saves a new file. Rules for a late
  clock and for a lock after a save decided and documented.
- 2026-12-16: Vault files carry the name of the owner, blank page renamed `kinlight_creator.html`. The
  spec in this repository becomes the only one.
- 2026-12-16: "Create my vault" screen, blank page built by `xtask dist` without a vault. Advice about
  spaces added to the wrong passphrase message.
- 2026-12-16: The page works on an old Galaxy. Developer guide completed for `web/` and `xtask`.
- 2026-12-16: First page in `web/`: opens a vault, read only. `xtask dist` builds the single file.
- 2026-12-16: en-US labels of the spec validated, `invite.start` provisionally.
- 2026-12-16: Argon2id 64 MiB / 3 passes confirmed after the phone measurements. `web/` can start.
- 2026-12-16: `kinlight-wasm` written and tested. Opening time measured on a PC and two phones.
- 2026-12-16: "Entry / Entries" chosen as the English word for *fiche*.
- 2026-12-16: Spec synced with the language decision (F-44) and the V1 core decisions; this file and
  `CLAUDE.md` brought in line.
- 2026-12-16: Texts of the `web/` UI grouped in one file from the start, US English only for now.
- 2026-12-16: `kinlight-cli` written and tested. Messages and interfaces switch to US English.
- 2026-12-16 — Developer guide started.
- 2026-12-16 — Passphrases generated and imposed on everyone (6 words, English BIP-39). Damaged fiches block nobody; spec section 7 rewritten for V1.
- 2026-12-16 — `kinlight-core` written and tested, format documented, test vectors cross-checked
  by an independent decoder.
- 2026-12-16 — Repo public, tags `proto-v-1`, `proto-v0`. V1 = Rust -> WASM core decided.
  Coding moves to Claude Code in VS Code; decisions stay in the claude.ai project. Added CLAUDE.md + STATUS.md.
