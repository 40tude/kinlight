# Kinlight — Status

Single source of truth for progress. Read it at the start of every work session,
update it (and commit) at the end.

**Last update:** 2026-12-29
**Current phase:** V1 beta (last tag `v0.1.0-beta.6`), CSV import (F-45), the automatic lock (E-07) and the French screens (F-44) released in the beta, tests left in `docs/open/ROADMAP.md`, fake data only: Rust core and CLI decoder done, WASM bindings done, the page creates a vault, opens it, lets the owner edit and save the entries, and invites a person from start to finish.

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

- Online assistants and languages of the web site (`docs/open/assistants.md`): skeleton with fake content, merged into
  `main` and published with "under construction" banners. The user guide is translated into French and was tried by the
  author (2026-12-29). Left: the assistants in English, then in French, then `beta.7`. To settle: three choices made
  while coding, the fake assistants.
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
(`docs/archive/decisions.md`, "CSV import is validated").
The roadmap page of the guide is published. The answers "I have a JSON file", "in 20 years" and "only after my death" are published.

1. Automated tests of the page (#6), run by the CI: nine scenarios are written in `e2e/`, the later ones are listed in
   the issue (`docs/archive/page_tests.md`).
2. To try on a phone: the update of a vault (tried on a PC only), above all finding the old file in the file picker.
3. Beta tests left (`docs/open/ROADMAP.md`): 2 (icon in Safari on a Mac) and 13 (the beneficiary opens the vault one
   week later).
4. Online assistants: write them in English, then translate them into French by following `docs/LOCALIZATION.md`.

## Decisions

Full text, with examples and rejected options: `docs/archive/decisions.md`, under the same titles. A new decision is
first written here in a "Decided on" section, and moves there at the next tag.

| Date | Topic | In short |
|---|---|---|
| 2026-12-28 | translation with an AI | A prompt in `LOCALIZATION.md`; an AI never counts as reviewer |
| 2026-12-28 | walkthroughs of a reviewer | Six journeys followed before a language is merged |
| 2026-12-28 | the message without scripts | Written in every language |
| 2026-12-28 | safety texts | Listed in `LOCALIZATION.md`, read first |
| 2026-12-28 | plurals | One sentence per form, picked by the browser |
| 2026-12-28 | one translation file per language | `web/strings.<code>.json`, the English sentence beside |
| 2026-12-28 | one branch per language | `feat/localization_FR`, `feat/localization_PL` |
| 2026-12-28 | plan of the localization and reviewers | No language without a reviewer |
| 2026-12-28 | a language that the author does not read | Review by pull request |
| 2026-12-28 | a translation that falls behind English | Checked by the build; French must be complete |
| 2026-12-28 | the user guide in French | Under `guide/fr/`, at the end of the beta |
| 2026-12-28 | a text missing in a language | English is shown |
| 2026-12-28 | one file holds every language | The language follows the browser |
| 2026-12-28 | the first assistant and outside contributions | "If something happens to me", model of the next ones |
| 2026-12-28 | the format is frozen now | `kinlight-v1` does not change before `0.1.0` |
| 2026-12-28 | titles of the roadmap | All that precedes `0.1.0` is under the beta |
| 2026-12-27 | automatic lock | 5 minutes; locked, or hidden when something is not saved |
| 2026-12-27 | control words | Compared in order, from 1 to 4 |
| 2026-12-27 | CSV import is validated | Tests by hand closed |
| 2026-12-27 | menu of the guide | Two lines on every screen; the current page in bold |
| 2026-12-27 | the 6 words on paper | Two places, away from the file |
| 2026-12-27 | "Good practices" page | One advice written once; review every 6 months |
| 2026-12-27 | "only after my death" | Text of the guide; a newer copy can be passed on |
| 2026-12-27 | "in 20 years" | Text of the guide; optional ZIP of the project |
| 2026-12-27 | "I have a JSON file" | CSV only; never an online converter |
| 2026-12-27 | online assistants | The quick sheets take this name |
| 2026-12-27 | the roadmap page | No promise, no date, no version number |
| 2026-12-27 | order after `0.1.0` | Passphrase, colors, who sees what, richer entries |
| 2026-12-27 | tasks left to place | Trademark, legal warning, where to keep the file |
| 2026-12-27 | features left to place | Several not planned; backup of the file |
| 2026-12-27 | opening only after death | Not a feature: a file left with a notary |
| 2026-12-27 | the other ideas | Search later, automatic lock in the beta |
| 2026-12-27 | no printout | "In 20 years" answered by the guide |
| 2026-12-27 | emergency procedure | The first online assistant, an ordinary red entry |
| 2026-12-27 | vault and web site | The vault keeps, the web site helps to think |
| 2026-12-27 | who sees what | Summary table and preview |
| 2026-12-27 | dependencies between entries | Links, warnings on dead ends |
| 2026-12-27 | richer entries | 2FA, devices, warnings, in one version |
| 2026-12-27 | new passphrase | The owner may draw 6 new words |
| 2026-12-27 | French in `0.1.0` | Screens only; passphrases stay in English |
| 2026-12-27 | priority of the entries | One color per entry |
| 2026-12-27 | wording of the guide | iPhone and iPad without apology; the vault is the invitation |
| 2026-12-26 | CSV import | Before `0.1.0`; an import only adds, the preview is mandatory |
| 2026-12-26 | decoders | One folder per language; a second decoder in Rust, both run by the CI |
| 2026-12-26 | Safari no longer blocks the beta | Tried during the beta, before `0.1.0` |
| 2026-12-26 | how many beneficiaries | 2 to 5 |
| 2026-12-26 | no field added before the freeze | Each field comes with its screen; a witness vault at `0.1.0` |
| 2026-12-26 | independent review after `0.1.0` | Does not block the release; the risk is accepted |
| 2026-12-26 | the core of the format is frozen at `0.1.0` | Algorithms and container; another one takes a new name |
| 2026-12-26 | no retype button on the guest screen | The current screens are kept |
| 2026-12-26 | adding fields after the freeze | Allowed, none is removed, the format revision grows |
| 2026-12-24 | a very large file cannot be updated | Accepted: only with hundreds of beneficiaries who see everything |
| 2026-12-24 | number of entries: 999 | As for the beneficiaries |
| 2026-12-24 | size of Notes and Procedure | 10,000 characters each, one constant per limit |
| 2026-12-24 | size of the other fields | Title and login 200, web address 2,000, password 1,000, names 100 |
| 2026-12-24 | name: Kinlight | Final name, and final address of the guide; trademark and domain still to check |
| 2026-12-24 | bottom of the first screen | Vault on the left, program on the right, one above the other on a phone |
| 2026-12-24 | icon: images written in the file | The page allows `img-src data:`, still no network |
| 2026-12-24 | icon: the same everywhere | Vault file, creator file and user guide |
| 2026-12-24 | icon: the drawing | A keyhole of light, yellow on night blue |
| 2026-12-24 | is there a newer version | A link with the program version to a page of the guide; no check by the file |
| 2026-12-24 | first release on a new tag | `v0.1.0-alpha.12`, still an alpha |
| 2026-12-24 | what people see of a release | Short text, link `releases/latest`, not marked "Pre-release" |
| 2026-12-24 | how to report a problem | An e-mail for Kinlight and GitHub Issues |
| 2026-12-24 | checksum of the release | SHA-256 in the release text |
| 2026-12-24 | who builds the release | The CI on a tag, as a draft that the author publishes |
| 2026-12-24 | an illustrated guide | What and why first; one step, one drawing; original drawings |
| 2026-12-23 | the address written in the vault file | `40tude.github.io/kinlight/`, not the personal domain |
| 2026-12-23 | Q&A: never call a number you did not already have | Strict tone, AI voice example, the same room is safest |
| 2026-12-23 | Q&A: no categories for the entries | By design; titles that start with the same word |
| 2026-12-23 | Q&A: a beneficiary who lost the file | Ask the owner, or any other copy; tell who else has the file |
| 2026-12-23 | plan of the preliminary user guide | Home, beneficiary, owner and Q&A pages; the day it is needed first |
| 2026-12-23 | images of the user guide | Taken by a script, never the 6 words, `auto/` and `manual/` |
| 2026-12-23 | one link to the guide, under the first screen | "How to use Kinlight"; final address before `0.1.0` |
| 2026-12-23 | the user guide is a Jekyll site | Markdown in `guide/`, published by GitHub Pages |
| 2026-12-23 | a preliminary user guide before the beta | One page per role, images tagged with the version, built to grow |
| 2026-12-23 | Android: Chrome or Edge | Firefox for Android cannot open a local file, not supported |
| 2026-12-23 | save the file again | A button under the message of a save downloads the same file |
| 2026-12-23 | a beneficiary writes nothing: no ticks, no notes | No ticked steps, no private note (F-21, F-30, F-31) |
| 2026-12-23 | who calls to compare the control words | The owner calls, at a number they already had |
| 2026-12-23 | use it with care | Advice written now; 3 to 5 beneficiaries |
| 2026-12-22 | guiding principles: a separate document | `docs/PRINCIPLES.md`, seven principles |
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

## Decided on 2026-12-28, first screen

Example: Bob opens the file and sees two titles one under the other, "Kinlight vault" and "Open the vault", which say
almost the same thing.

- The icon and "Kinlight" sit above the cards, beside the list of languages, on the lock screen and on the screen that
  creates a vault. The name of the product is not translated.
- One title per card, both of the same size: "Open my vault" and "I confirm my identity with the owner".
- The name of the owner stays under the screen (spec F-49), in bold. The title of the tab does not change.

Rejected: removing the name of the owner, or showing it only once the vault is open.

## Decided on 2026-12-28, a PNG icon for older browsers

Example: somebody with an older Mac (Safari 16.5.2) opens the vault among ten tabs and sees a grey compass. Safari
shows SVG icons from version 26 only. The vault and the guide give the same drawing as a PNG too; in the vault it is
written in the file (about 2 KB). Not sure: whether an older Safari shows any icon for a local file; the tester will
say. Rejected: doing nothing (only looks, but the fix is small), a PNG alone (less sharp on recent screens).

## Decided on 2026-12-28, the user guide in French comes last

The translation of the guide is the last work of the beta, just before the release `0.1.0`: every other line that changes
the guide is done first, so it is translated once.

## Decided on 2026-12-28, the witness vault holds the whole file

Example: in `0.5.0`, a change of the page no longer finds the vault inside an old file. Mary cannot update hers. A
witness that is the whole HTML file (fake data, about 1.3 MB) lets a test see it first. Rejected: the encrypted JSON
alone (a few KB, but nothing checks that a newer page can take it out of an older file).

Content, a small vault with each case that can break once: Mary (owner), Bob and Han who see different entries, Zoë
who sees nothing; one entry with every field filled; one with accents, emoji, quotation marks and `<b>`; one with a
long procedure; one with a title only. No entry is hidden from every beneficiary: Kinlight refuses to save that. Rejected: the current sample vault (no accent, nobody
without an entry, no hidden entry); 999 entries (limits are tested elsewhere, and the repository grows).

## Decided on 2026-12-28, the first witness is made now, from the tag beta.6

Example: during the beta a change breaks the reading of older vaults, and a tester with a `beta.6` file cannot update
it. So `witness/0.1.0-beta.6/` is made now, with the page built from that tag: the one that testers have. `witness/0.1.0/`
is added at the tag, then one at each release that adds a field. Rejected: waiting for `0.1.0` (no safety net until
then); building from `main` (the file would say `beta.6` with another page).

## Decided on 2026-12-28, the assistants are reached from the web site only

Example: Mary does not know what to write about her phone. She opens the web site, where "Assistants" ends the second
line of the menu, next to "Good practices" (as decided on 2026-12-27). The vault gets no link to the assistants.
Rejected: an owner-only link next to "Add an entry" (help at the right moment, but one more text and link in the vault).

## Decided on 2026-12-28, assistants: a guided tour and specialized ones, the architecture first

Example: Mary opens "Assistants", follows the 360° tour to find what she has to write down, then opens the assistant
of her phone carrier. The tour is followed first and again later; the specialized assistants are many.

- First a skeleton with fake content, to test the architecture: the "Assistants" page, the tour, two assistants
  (`AA_Orange`, `ZZ_MS_Authenticator`), then a third one (`CC_Wifi_Maison`) to check that adding one is enough.
- Adding an assistant is dropping one folder at the right place, possibly by pull request: nothing else to edit.

## Decided on 2026-12-28, translations of the web site

Example: a contributor translates the assistant of a phone carrier into Polish, but not the others. The plan and the
layout are in `docs/open/assistants.md`.

- English stays where it is. Translations go in `i18n/<code>/` next to the English file, with the same name. This
  replaces "under `guide/fr/`" for the user guide.
- No translation: the English page shows. Translation behind English: it shows, with a banner and a link to English.
  A pull request is never refused for a partial translation.
- An assistant must have English only, not even French. The guide and the screens keep their rule.
- The mechanism comes now; the guide is still translated at the end of the beta.

Rejected: `owner.fr.md` next to the English file (hundreds of files in one folder with many languages); one tree per
language (an assistant spread over many folders); empty French pages; machine translation.

## Decided on 2026-12-29, order of the list of assistants

Example: with 25 assistants, Mary looks for her phone carrier among banks and accounts. The list has three levels:
family, category, assistant, in the order given in `docs/open/assistants.md` (family "Keys to everything" first). Folders
stay flat, an assistant only names its category, assistants are sorted by title, and empty categories are not shown.
Rejected: one alphabetical list; order by folder name; an order number per assistant; grouping by country.

## Decided on 2026-12-29, names of the folders of the assistants

Example: a contributor adds Orange France, another Orange Spain: `phone_orange_fr`, `phone_orange_es`. The rule is
`subject_provider`, lower case, with the country code only when the assistant depends on a country; folders about one
subject sit together. The name is the address of the page and does not change after publication. Rejected: free names;
`provider_subject`; the category in the name; a country code on every name. These names replace `AA_Orange`,
`ZZ_MS_Authenticator` and `CC_Wifi_Maison` in the skeleton.

## Decided on 2026-12-29, template of an assistant

Example: somebody who knows a phone carrier fills `template_assistant.md`. Header and sections are given in
`docs/open/assistants.md`: all sections mandatory, "What to collect" before "Copy into your vault", `date`,
`last_modified_date` (always written in the file, `YYYY-MM-DD HH:MM:SS`) and `checked`, and an entry title that starts
with the prefix of its subject (`Phone -`), so that the owner gives all of them to one person at once. Rejected: a free
article; a form on the site; optional sections; a date computed only at publication; `TEL-` prefixes.

## Decided on 2026-12-29, who fills `last_modified_date`

Example: a contributor fixes a step on GitHub and forgets the date. The author's `pre-commit` hook fills the date on
their computer; a contributor writes it by hand, and the check of pull requests refuses a changed file whose date did
not change. Rejected: the hook alone; a robot that writes in the pull request; a date computed only at publication.

## Decided on 2026-12-29, images of the assistants

Example: a contributor adds a capture with a real phone number and French text. Images are optional, PNG or WebP,
500 KB at most, with a translated description; diagrams hold numbers rather than words; a translated image is optional
and the English one shows without it; no real data, only one's own drawings and captures. Rejected: SVG (it can run
code), Mermaid (needs a script), images hosted elsewhere, no images.

## Decided on 2026-12-29, the web site chooses the language as the vault does

Example: Jeanne reads French only and arrives on the English home page. A list at the top right holds every language of
the site; the language of the browser is followed, a choice is remembered on the device, and a page that is not
translated shows in English. It takes a small script. Rejected: a list without script; detection without a list;
"EN | FR".

## Decided on 2026-12-29, the header of the web site

Example: on a phone in French, the list of languages took the room of the first line of the menu: "Accu...",
"Propriéta...". As in the vault, the logo, "Kinlight" and the list of languages now have their own line, on every
screen, above the menu. The logo and the name are not links ("Home" is just below). The menu keeps its two lines. Only
the header is copied from the vault, not its colors or cards. On paper, the header is hidden like the menu.

Rejected: the list on its own line on a phone only; a logo that leads home; printing the logo and the name (the
beneficiary page could need a second sheet).

## Decided on 2026-12-29, a password is never printed

Example: Mary shows a password, presses Ctrl+P, and it stays in the printer. The vault must not allow that, and this is
fixed before `0.1.0` (issue #10). How, and whether the 6 words drawn at creation are blocked too, is still open.

## Decided on 2026-12-29, the user guide is translated into French now

Example: Jeanne reads French only, clicks "How to use Kinlight" in her vault and lands on a test home page. The French
guide is also the way to check that `docs/LOCALIZATION.md` can be followed to the letter. This replaces "the user guide
in French comes last" (2026-12-28). Cost: a later change of an English page is done again in French; meanwhile the page
shows a banner. The assistants are left for later.

Rejected: removing the test home page and waiting; translating the home and beneficiary pages only.

## Decided on 2026-12-29, the French words of the web site

Example: the menu of the site said "Propriétaire" and the screens "titulaire": a beneficiary reads two words for one
person. The screens win: "titulaire" everywhere. "courriel" for email, as a screen already says. The whole list is in
`docs/LOCALIZATION.md`, "Prepare before you translate", as a model for other translators. The line "This guide in
French" leaves the page of ideas, in both languages.

Rejected: "propriétaire"; "e-mail".

Decided while reviewing the French pages: the owner page is titled "C'est mon coffre" (rejected: "Ce coffre est à moi",
"Ce coffre est le mien", "Je possède ce coffre"); the menu says "Q&R" where English says "Q&A"; in both languages, the
download link and the link from "write your words on paper" open a new tab, so that the reader keeps their place.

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
- 2026-12-28: Safari, refused download: nothing changes for now, problem and proposed solution in issue #9.
- 2026-12-28: PNG icon for beta test 2, merged into `main` and published with the guide. To try on the Mac.
- 2026-12-28: First screen: the name of the owner stays under it, as decided on 2026-12-22. The author sent a new
  drawing: header with logo and "Kinlight", one title per card. Coded on branch `feat/first_screen`, page tests pass.
  Tried by the author.
- 2026-12-28: Tests on a Mac with Safari 16.5.2: opening, editing and saving work, and an owner alone with the guide
  succeeded (beta tests 1, 14 and 15). No icon in the tab (test 2). Test 13 is waiting.
- 2026-12-28: Release `v0.1.0-beta.6` published by the author. Footer in French on two balanced lines, accepted.
- 2026-12-28: Tag `v0.1.0-beta.6`: screens in French, `docs/LOCALIZATION.md` with its prompt for an AI, guide
  screenshots retaken. Pull request #8 merged. Decisions moved to the archive.
- 2026-12-28: French tried by the author on a PC and a phone: opening, change of language, new entry, file sent by mail,
  creation of a vault and invitation. All understood, the order of the 4 control words included.
- 2026-12-28: Three texts added to the safety texts, 38 in all. French screens reviewed by the author and committed.
- 2026-12-28: Safety texts read by the author, two sentences corrected. The sheet that lists them is made by
  `docs/assets/safety_sheet.mjs`.
- 2026-12-28: French screens written by following `docs/LOCALIZATION.md`, which got what was missing: glossary first, formal
  or informal, no gender, quotation marks. 6 screens looked at on a narrow window. To review by the author. The guide
  screenshots will show the list of languages: retake them at the next tag.
- 2026-12-28: The message without scripts is written in every language.
- 2026-12-28: `docs/LOCALIZATION.md` written (step 3). Its two commands tried with a throwaway Polish file. The list of safety
  texts is to validate. Found: `app.no_script` shows in English whatever the language.
- 2026-12-28: Localization, step 2 coded on branch `feat/localization_FR`: several languages in the file, list on the first
  screen, plurals, numbers, sorting, translations behind English left out (required for French). No French file yet.
  Format, lints, tests, Node.js decoder and 84 page tests green on a PC. Not tried by hand.
- 2026-12-28: Localization plan written (`docs/open/localization.md`), roadmap, spec and roadmap page of the guide follow.
- 2026-12-28: Localization discussed, first decision: one file holds every language. No code.
- 2026-12-28: First online assistant: outside contributions are expected, noted.
- 2026-12-28: Format `kinlight-v1` frozen ahead of `0.1.0`.
- 2026-12-28: Roadmap: the tasks of "0.1.0: first release" moved under "Toward 0.1.0: beta".
- 2026-12-28: Release `v0.1.0-beta.5` published by the author.
- 2026-12-28: Tag `v0.1.0-beta.5`: an idle vault locks or is hidden after 5 minutes (E-07), screenshot in the JSON answer
  of the guide, guide screenshots retaken. Decisions moved to the archive.
- 2026-12-28: Automatic lock tried on a phone by the author: screen off for more than 5 minutes, the passphrase shows the
  vault again with the entry being edited.
- 2026-12-28: Guide, "I have a JSON file": screenshot of the Excel menu added. Not built locally.
- 2026-12-28: Automatic lock tried by hand: works well. Idle time shortened from 10 to 5 minutes; spec, guide and page
  test follow.
- 2026-12-27: Automatic lock (E-07) decided point by point, then coded: 10 minutes (`IDLE_LOCK_MINUTES` in `app.js`). Format,
  lints, Rust tests, Node.js decoder and 68 page tests green on a PC. Not tried by hand. Question added to the guide,
  line removed from its roadmap page. No tag.
- 2026-12-27: Release `v0.1.0-beta.4` published by the author.
- 2026-12-27: Tag `v0.1.0-beta.4`: the 4 control words are compared in order (screens, guide, documents), guide
  screenshots retaken. 52 page tests green with 2 workers; some timed out with more on the PC. Decisions moved to the
  archive.
- 2026-12-27: CSV import validated by the author, `csv_import.md` archived. Left for the beta: the automatic lock and the
  tests with people and on a Mac (1, 2 and 13 to 15), tonight and next week.
- 2026-12-27: Good practice "6 words on paper, in two places" written. Top menu on a phone: two lines, to think about
  before the assistants add a link, then decided: two lines.
- 2026-12-27: Guide, page "Good practices" written, advice moved there from the other pages, "every 6 months"
  everywhere. Published. No tag.
- 2026-12-27: Guide, "Questions" page: "Can my family open it only after my death?" written, then published. The three answers checked on a phone by the author.
- 2026-12-27: Guide, "Questions" page: "I have a JSON file" (tried with Excel up to the import) and "in 20 years"
  written. Not built locally. No code, no tag.
- 2026-12-27: Roadmap reviewed line by line: what is planned, moved to the web site or dropped, new order after
  `0.1.0`, spec aligned. Page "What may come next" written in `guide/`. No code, no tag.
- 2026-12-27: Decisions of 2026-12-26 and 27 (CSV import, decoders, wording of the guide) moved to the archive. French
  line of the roadmap reworded.
- 2026-12-27: Tag `v0.1.0-beta.3`: "Entries" section in an empty vault, clearer user guide (sending the vault, saving,
  iPhone and iPad), screenshots retaken.
- 2026-12-27: Tag `v0.1.0-beta.2`: import from a CSV file (F-45), guide page "Prepare your CSV file". GitGuardian
  exclusions checked, old alerts ignored.
- 2026-12-27: CSV import tried by hand with Excel and Edge. The preview list scrolls in its box, "Something wrong?"
  stands out, the guide shows where Excel hides "CSV UTF-8". Test files in `test-vectors/import/`.
- 2026-12-26: CSV import, screens and guide page "Prepare your CSV file" coded; `csv` added to two diagrams. Tried by
  the page tests only.
- 2026-12-26: Confirmed: a line held by several entries gives the ticked people one of them only.
- 2026-12-26: CSV import engine coded in `kinlight-core` (`csv` crate added), 37 tests. Format, lints, tests and the
  Node.js decoder green on a PC. Not in the page yet.
- 2026-12-26: CSV import, lines with too many values left out, short lines accepted. No open decision left.
- 2026-12-26: CSV import, empty lines ignored, a file with no line refused. 1 point to decide.
- 2026-12-26: CSV import, test plan written. 2 points to decide.
- 2026-12-26: CSV import designed and moved to `docs/open/csv_import.md`. Entry point of the screens decided.
- 2026-12-26: CSV import, decision 5c taken (save, then delete the CSV file). No open decision left.
- 2026-12-26: CSV import, decision 5b taken (the people ticked also see what is already there).
- 2026-12-26: CSV import, decision 5a taken (one "Visible to" for the batch).
- 2026-12-26: CSV import, decision 4 taken (999 entries, lines left out, 10 MB). 1 open decision.
- 2026-12-26: CSV import, decision 3 taken (preview screen, no checkbox). 2 open decisions.
- 2026-12-26: CSV import, one rule (an import only adds), summary always shown, preview mandatory.
- 2026-12-26: CSV import, decision 2d taken (letter for letter, no report of duplicates).
- 2026-12-26: CSV import, decision 2c taken (reading the file: UTF-8 only, separator detected).
- 2026-12-26: CSV import, decision 2b taken (more or fewer columns); tests required, then fed by feedback.
- 2026-12-26: CSV import, decision 2 taken (one screen, guessed columns). Home made files must work too.
- 2026-12-26: CSV import, decision 1 taken (importing again). 4 open decisions.
- 2026-12-26: CSV import (F-45) moved before `0.1.0`; spec, roadmap and this file updated. Design not started:
  5 open decisions. The Rust decoder commit passed `Audit`.
- 2026-12-26: Rust decoder written in `test-vectors/v1/rust/`, `decode.mjs` moved to `v1/js/`, generator, CI and
  docs adapted. Format, lints, tests and both decoders green on a PC; CI not run yet. No tag.
- 2026-12-26: Tag `v0.1.0-beta.1`: first beta. Message without scripts, user guide (home page, folder for the messages, few beneficiaries), screenshots retaken. Decisions moved to the archive.
- 2026-12-26: Decided: Safari no longer blocks the beta. Tests 10 to 12 succeeded without help.
- 2026-12-26: Decided: no field added before the freeze, a witness vault kept at `0.1.0`; the advice is 2 to 5 beneficiaries. User guide: keep few beneficiaries, one folder for the messages (beneficiary page checked on one A4 sheet).
- 2026-12-26: Decided: the core of `kinlight-v1` is frozen at `0.1.0`; the independent review comes after and does not block it.
- 2026-12-26: Guest screen without "Type my passphrase again": the current screens are kept, question closed.
- 2026-12-26: Confirmed that fields may be added after the freeze of the format. Stale lines of this file, of the roadmap and of `beta_readiness.md` fixed.
- 2026-12-26: The message shown when scripts do not run now starts with "Kinlight". The user guide says what Kinlight is at the top of its home page. No tag.
- 2026-12-26: Beta tests split into one line per test in the roadmap: 3 to 12 and 16 to 18 done. Left: 1 and 2 (Safari on a Mac), 13 to 15.
- 2026-12-25: Competitive analysis written (`docs/open/competitive_analysis.md`), with proposed actions by priority. From search extracts, no tool tried. Nothing decided.
- 2026-12-24: Release `v0.1.0-alpha.14` published by the author.
- 2026-12-24: Tag `v0.1.0-alpha.14`: size limits of every field, 999 entries, bottom of the first screen in two columns, name Kinlight. Guide screenshots retaken. Decisions moved to the archive.
- 2026-12-24: Size limits tried by hand by the author on a PC (counts below and above the limits in a new entry): all good, and a too long text is refused. Not tried on a phone yet.
- 2026-12-24: Accepted that a file above 100 MiB cannot be updated (999 entries and 999 beneficiaries, by calculation).
- 2026-12-24: Number of entries limited to 999. All the limits coded (`limits.rs`, counts and messages in the page), with Rust tests and a fifth page test. Format, lints, tests, decoder and the 24 page tests green. Not tried by hand, not on a phone. No tag.
- 2026-12-24: Limits of the other fields: title and login 200, web address 2,000, password 1,000, first and last name 100. Spec F-50 and roadmap updated. Not coded.
- 2026-12-24: "Notes" and "Procedure" limited to 10,000 characters each, one named constant per limit. Spec F-50, roadmap and ideas updated. Not coded.
- 2026-12-24: The product is named Kinlight. Roadmap (now with "Done so far" for betas and releases), spec and `product_naming.md` (archived) updated.
- 2026-12-24: `alpha.13` published by the author, `releases/latest` checked. Bottom of the first screen in two columns, coded, tried by the author in Edge with several screen sizes. No tag.
- 2026-12-24: Tag `v0.1.0-alpha.13`: icon of Kinlight, link "Is there a newer version of Kinlight?", guide screenshots retaken. Draft release, not published yet. Decisions moved to the archive.
- 2026-12-24: Icon: keyhole moved 2 units down (of 64), it sat too high.
- 2026-12-24: Icon of Kinlight (a keyhole of light): drawing, places and `img-src data:` decided, then coded. Format, lints, tests, decoder and the 20 page tests green; nothing blocked on the built files in headed Chromium and Firefox. Guide not built before the push; not seen on a phone or Safari. No tag.
- 2026-12-24: "Is there a newer version of Kinlight?": four decisions taken (link, page of the guide, version in the address, texts), then coded. Format, lints, tests, decoder and the 20 page tests green; guide built with Docker. No commit, no tag.
- 2026-12-24: Release `v0.1.0-alpha.12` published after tries by the author. Download link in the guide and `README.md`. Decisions moved to the archive.
- 2026-12-24: Tag `v0.1.0-alpha.12` on `363fcde`: first run of `release.yml`, green; draft release created, not published yet.
- 2026-12-24: `kinlight.help@gmail.com` created, forwarded and tried by the author on a PC and a Galaxy S25. Release workflow committed and pushed; no tag yet.
- 2026-12-24: Release for the beta, first decision: The CI builds the file on a tag and creates a draft release, published by the author. Not coded.
- 2026-12-24: Release for the beta: the other decisions taken (checksum, reporting a problem, release page, tag `alpha.12`), then `release.yml`, release text, guide and docs written. `Cargo.toml` at `0.1.0-alpha.12`. Workflow checked with `actionlint` only, not run on GitHub. No commit, no tag.
- 2026-12-24: Tests with people in the evening: the main feedback is that the user guide was "a bit frightening"; it went rather well with the author's spouse. Two or three possible remote alpha testers. No iPad owner found yet.
- 2026-12-24: Shortcuts detour of the Questions page tried on an iPhone by the author: it works, to read a vault.
- 2026-12-24: Tag `v0.1.0-alpha.11`: link "How to use Kinlight" under the first screen, illustrated user guide. Decisions moved to the archive.
- 2026-12-24: Feedback from testers: passphrases and warnings intimidate them. The guide must reassure; decided: start with one made-up entry, then "What's next".
- 2026-12-24: Link to the guide merged into `main`, not pushed. Branch `docs/illustrated-guide`: illustrated home page.
- 2026-12-24: Illustrated owner page: six drawn steps, the button to find circled in yellow. To be reviewed.
- 2026-12-24: Guide screenshots mix computer and phone; the owner page says a computer is best, an Android phone works.
- 2026-12-23: Link to the user guide under the first screen, to `40tude.github.io/kinlight/`; choice documented in the developer guide.
- 2026-12-23: User guide merged and published by GitHub Pages at https://www.40tude.fr/kinlight/. All workflows green.
- 2026-12-23: Preliminary user guide written on branch `docs/user-guide`: `guide/`, screenshot script, diagram, Pages workflow. Not published.
- 2026-12-23: User guide: Jekyll site in `guide/`, one link under the first screen, images by script, plan with a Q&A page. Nothing written yet.
- 2026-12-23: User guide: a preliminary one before the beta, one page per role, with images tagged with the version. Not written yet.
- 2026-12-23: Firefox for Android does not offer to open a local file: not supported, Chrome or Edge on Android.
- 2026-12-23: Firefox tried by hand (Windows 11 Sandbox): create and open a vault, add an entry, save and save the file again, lock and reopen, invite a beneficiary. All worked.
- 2026-12-23: Tag `v0.1.0-alpha.10`: "Save the file again" after a save, the owner is told to call a known number. Decisions moved to the archive.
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
