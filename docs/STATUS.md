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
- `web/` UI: every V1 screen. How each one was checked: `docs/archive/log_from_status.md`.

## In progress

- Online assistants (`docs/open/assistants.md`): skeleton with fake content, published with "under construction"
  banners. Left: the assistants in English, then in French. To settle: three choices made while coding, the fake
  assistants.
- User guide (#3) in `website/guide/`: home, owner, beneficiary and Q&A pages, a page about CSV files, 13 screenshots taken by a script, one diagram,
  publication workflow. Built with the Jekyll image of GitHub and checked at 360 px and on A4 (the beneficiary page
  holds on one sheet). Published on 2026-12-23 at https://www.40tude.fr/kinlight/. Tried with people on 2026-12-24:
  the main feedback is that it was "a bit frightening".
  The link "How to use Kinlight" is under the first screen (`v0.1.0-alpha.11`).

## Next (V1)

Still to try: report a problem with a GitHub issue (the e-mail way is tried).

Next: the content of the 360 degree tour in English (`website/assistants/en/tour.md`, `docs/open/assistants.md`).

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

## Decided on 2026-12-29: the first assistants

Example: Mary dies and her phone is broken. Her son first turns on her computer, reaches the carrier's site, then
gets the phone back.

- "If something happens to me" is not one assistant of its own: the assistants of the family "Keys to everything"
  cover it (family name not final).
- Order: the computer first, then the phone (spec 4.7 and 4.8).

## Decided on 2026-12-29: layout of the assistants

Example: Piotr translates the Orange assistant into Polish. He creates `assistants/pl/phone_orange_fr/index.md` and
copies no image: the Polish page shows the captures of the English one.

- `website/assistants/<code>/`: the list (`index.md`), the tour (`tour.md`), and one folder per assistant with its
  `images/`. English holds them all and is still mandatory. The list and the tour left `guide/<code>/`.
- An image is written `{% include pic.html file="x.png" alt="..." %}`: the one of the language if it exists, else the
  English one.
- Rejected: `<assistant>/<code>/` (chosen on 2026-12-28); images copied in each language; one file per assistant.

## Decided on 2026-12-29: layout of the web site

The folder of the web site, `guide/`, holds more than the guide, and its language folders were mixed with everything
else: with 42 languages it could not be read. It is now `website/`, with the pages of the guide in `website/guide/<code>/`,
the assistants in `website/assistants/`, and `assets/` and the machinery beside them. A new language adds nothing at the
root of `website/`.

- `assistants.md` and `tour.md` stayed in `guide/<code>/` until the session of the assistants (see above).
- The addresses change (`/kinlight/guide/en/owner.html`), the two links of the vault file included. Nothing is kept for
  the old ones, so these two links are dead in the vaults of `v0.1.0-beta.7` and before (testers only).
- Rejected: `site/` (too close to `_site`); `user_guide/` (longer address); a redirection in `404.html`.

## Decisions

Full text, with examples and rejected options: `docs/archive/decisions_from_status.md`, under the same titles. A new decision is
first written here in a "Decided on" section, and moves there at the next tag. Only the 20 newest lines stay here.

| Date | Topic | In short |
|---|---|---|
| 2026-12-29 | the first assistants | Those of "Keys to everything"; the computer first, then the phone |
| 2026-12-29 | layout of the assistants | One folder per language, as the guide; images fall back to English |
| 2026-12-29 | the French name of a digital legacy vault | "coffre d'héritage numérique"; the interface keeps « coffre » |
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

- 2026-12-29: Branch `feat/assistants_layout`: assistants in one folder per language, images fall back to English. Built
  with Jekyll in WSL, links checked, a Polish copy without images tried in a temporary folder. Tried by the
  author, merged.
- 2026-12-29: Branch `refactor/website_layout`: `guide/` is now `website/`, the pages of the guide are in
  `website/guide/<code>/`. New addresses, links of the page and documents updated.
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
