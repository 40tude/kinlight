# Kinlight — Status

Single source of truth for progress. Read it at the start of every work session,
update it (and commit) at the end.

**Last update:** 2026-12-29
**Current phase:** V1 beta (last tag `v0.1.0-beta.7`), CSV import (F-45), the automatic lock (E-07) and the French screens (F-44) released in the beta, tests left in `docs/open/ROADMAP.md`, fake data only: Rust core and CLI decoder done, WASM bindings done, the page creates a vault, opens it, lets the owner edit and save the entries, and invites a person from start to finish.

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
  owner edits, passphrase generator, invitation code and 4 control words. Import from a CSV file. Tested, clippy clean.
- `docs/DEVELOPERS.md`: guide for a developer new to the project.
- `test-vectors/v1`: sample vault, expected content, and two decoders that share no code with the Rust
  crates, in JavaScript (`js/`) and in Rust (`rust/`, a project of its own, HPKE by hand).
- `kinlight-cli`: `kinlight <FILE>` opens an HTML or JSON vault, asks for the passphrase without
  showing it, and prints what this person can see. Tested on `test-vectors/v1`. The hidden input
  itself has no automated test.
- `kinlight-wasm`: everything the UI needs from the core (opening, owner edits, passphrase generator,
  invitation, saving). Errors reach the page as codes, such as `wrong_passphrase`. Tested natively;
  the whole life of a vault was also checked by hand in WebAssembly, under Node.js,
  and the saved file was read by the independent decoder.
- Screens in French (F-44) and `docs/LOCALIZATION.md`, released in `v0.1.0-beta.6`: eighth page test, tried by the
  author on a computer and a phone.
- Automatic lock (E-07), released in `v0.1.0-beta.5`: seventh page test, tried by hand on a computer and a phone.
- CSV import (F-45), released in `v0.1.0-beta.2`: engine, screens, guide page, automated tests. Test files for the
  tries by hand in `test-vectors/import/`.

## In progress

- Online assistants (`docs/open/assistants.md`): skeleton with fake content, published with "under construction"
  banners. Left: the assistants in English, then in French. To settle: three choices made while coding, the fake
  assistants.
- User guide (#3) in `guide/`: home, owner, beneficiary and Q&A pages, a page about CSV files, 13 screenshots taken by a script, one diagram,
  publication workflow. Built with the Jekyll image of GitHub and checked at 360 px and on A4 (the beneficiary page
  holds on one sheet). Published on 2026-12-23 at https://www.40tude.fr/kinlight/. Tried with people on 2026-12-24:
  the main feedback is that it was "a bit frightening".
  The link "How to use Kinlight" is under the first screen (`v0.1.0-alpha.11`).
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
  phone"). Later tries, with a relative and a remote person too: beta tests 3 to 12 and 16 to 18 in
  `docs/open/ROADMAP.md`.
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

Still to try: report a problem with a GitHub issue (the e-mail way is tried).

Next: the online assistants in English (`docs/open/assistants.md`), in a session of their own.

Waiting: the answer of the tester about the icon in Safari (beta test 2), now that a PNG icon is there. The question of
Safari with empty quotation marks, and the refused download behind it, waits in issue #9: nothing changes for now.

CSV import is finished
(`docs/archive/decisions_from_status.md`, "CSV import is validated").
The roadmap page of the guide is published. The answers "I have a JSON file", "in 20 years" and "only after my death" are published.

1. Automated tests of the page (#6), run by the CI: nine scenarios are written in `e2e/`, the later ones are listed in
   the issue (`docs/archive/page_tests.md`).
2. To try on a phone: the update of a vault (tried on a PC only), above all finding the old file in the file picker.
3. Beta tests left (`docs/open/ROADMAP.md`): 2 (icon in Safari on a Mac) and 13 (the beneficiary opens the vault one
   week later).
4. Online assistants: write them in English, then translate them into French by following `docs/LOCALIZATION.md`.

## Decisions

Full text, with examples and rejected options: `docs/archive/decisions_from_status.md`, under the same titles. A new decision is
first written here in a "Decided on" section, and moves there at the next tag. Only the 20 newest lines stay here.

| Date | Topic | In short |
|---|---|---|
| 2026-12-29 | screenshots in the language of the page | Taken by the script in each language; English when one is missing |
| 2026-12-29 | one folder per language | English too; new addresses, nothing kept for the old ones |
| 2026-12-29 | the French words of the web site | titulaire, courriel, Q&R; the list in `LOCALIZATION.md` |
| 2026-12-29 | the user guide is translated into French now | Not at the end of the beta |
| 2026-12-29 | a password is never printed | Fixed before `0.1.0` (issue #10) |
| 2026-12-29 | the header of the web site | Logo, name and languages on their own line, not printed |
| 2026-12-29 | the web site chooses the language as the vault does | A list at the top right, the browser is followed |
| 2026-12-29 | images of the assistants | Optional, PNG or WebP, 500 KB, no real data |
| 2026-12-29 | who fills `last_modified_date` | The hook of the author; a contributor by hand |
| 2026-12-29 | template of an assistant | Mandatory sections, entry title with a prefix |
| 2026-12-29 | names of the folders of the assistants | `subject_provider`, country only when needed |
| 2026-12-29 | order of the list of assistants | Family, category, assistant |
| 2026-12-28 | translations of the web site | No translation shows English, one behind shows a banner |
| 2026-12-28 | assistants: a guided tour and specialized ones, the architecture first | Fake content first; one folder adds one |
| 2026-12-28 | the assistants are reached from the web site only | No link in the vault |
| 2026-12-28 | the first witness is made now, from the tag beta.6 | Then one at each release that adds a field |
| 2026-12-28 | the witness vault holds the whole file | The whole HTML file, not the JSON alone |
| 2026-12-28 | the user guide in French comes last | Replaced on 2026-12-29 |
| 2026-12-28 | a PNG icon for older browsers | PNG beside the SVG |
| 2026-12-28 | first screen | Logo above the cards, one title per card, owner name kept |

## Decided on 2026-12-29, the French name of a digital legacy vault

"coffre d'héritage numérique", not "coffre numérique à transmettre". The interface keeps « coffre » alone.

## Backlog

- User guide, CSV import (2026-12-26): one import per person or per group of people; remove duplicates before.
- User guide, good practice (written on 2026-12-26): few beneficiaries; send the vault by email; a
  beneficiary files these messages in a folder, without having to read or open them. Keep it simple (decided on
  2026-12-26): one folder per owner, every message about the vault goes there; only if room is needed, delete them all
  but the latest. Rejected: delete the previous one at each new file (one more thing to think about).
- Complete user guide for `0.1.0` (#3), after the tests with people.
- Test on Safari (macOS), including the icon in the tab, on the vault file and the user guide (an older Safari may not
  show an SVG icon). Firefox on a computer tried on 2026-12-23.

## Open decisions

- Printing (issue #10): how to block it, and whether the 6 words drawn at creation are blocked too.
- Web site: the three choices made while coding (`docs/open/assistants.md`), the emoji of the "under construction"
  banner.

## Log

The 10 newest entries. Older ones: `docs/archive/log_from_status.md`.

- 2026-12-29: STATUS.md kept short: at each tag, 10 log entries and 20 decision lines stay; older log entries are in
  `docs/archive/log_from_status.md`.
- 2026-12-29: French guide: "digital legacy vault" is now "coffre d'héritage numérique".
- 2026-12-29: Tag `v0.1.0-beta.7`: user guide in French, one folder per language, screenshots in the language of the
  page, new addresses of the guide. Page tests green (92) on a PC. Decisions moved to the archive.
- 2026-12-29: Branch `feat/guide_layout`: one folder per language in `guide/`, screenshots in French. Tried locally by the
  author, merged.
- 2026-12-29: User guide translated into French (8 pages), reviewed and tried locally by
  the author. `LOCALIZATION.md`: preparation
  and anchors added.
- 2026-12-29: Header of the web site as in the vault, tried locally by the author. Printing the vault shows a password in clear:
  issue #10, to fix before `0.1.0`.
- 2026-12-29: `docs/LOCALIZATION.md` explains how to translate the web site; every page of the guide got
  `last_modified_date`, so that a translation behind shows its banner.
- 2026-12-29: Online assistants and languages of the web site, on branch `feat/assistants`: decisions taken one by one,
  then a skeleton with fake content (`docs/open/assistants.md`). Built with the Jekyll image of GitHub and checked in a
  browser. Not tried by hand. Left: the cut French menu on a phone, three choices to confirm.
- 2026-12-28: Witness vault done: `test-vectors/witness/0.1.0-beta.6/`, made with the page of that tag, two Rust tests
  and a ninth page test. Each seen to fail with the code broken on purpose. Developer guide written. No tag.
- 2026-12-28: Next line of the beta: the witness vault. The guide in French moved to the end of the roadmap table.
  "Next" of this file cleaned up (eight page tests, stale lines removed).
