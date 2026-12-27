# Kinlight — Status

Single source of truth for progress. Read it at the start of every work session,
update it (and commit) at the end.

**Last update:** 2026-12-27
**Current phase:** V1 beta (last tag `v0.1.0-beta.3`), CSV import (F-45) released in the beta, tests left in `docs/open/ROADMAP.md`, fake data only: Rust core and CLI decoder done, WASM bindings done, the page creates a vault, opens it, lets the owner edit and save the entries, and invites a person from start to finish.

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
- CSV import (F-45), released in `v0.1.0-beta.2`: engine, screens, guide page, automated tests. Test files for the
  tries by hand in `test-vectors/import/`.

## In progress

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

Next: the automatic lock (E-07), and the feedback of the tests on a Mac (beta tests 1 and 2). CSV import is finished
(see "Decided on 2026-12-27, CSV import is validated").
The roadmap page of the guide is published. The answers "I have a JSON file", "in 20 years" and "only after my death" are published.

0. Automated tests of the page (#6), run by the CI: six scenarios are written in `e2e/`, the later ones are listed in the issue
   (`docs/archive/page_tests.md`).
1. `web/` UI + `xtask` producing one self-contained HTML. To try on a phone: the update of a vault
   (tried on a PC only), above all finding the old file in the file picker.
2. Beta tests left (`docs/open/ROADMAP.md`): 1 and 2 (Safari on a Mac), 13 (the beneficiary opens the vault one week
   later), 14 (an owner alone with the user guide).
3. Beta test 15, the owner after a save: do they read the message, and which file do they send? It must be the new
   one. The page cannot delete the old file, a browser forbids it.

## Decided on 2026-12-27, CSV import is validated

- The author considers CSV import (F-45) finished and validated; the tests by hand are closed.
- Accepted without them: real exports of Chrome, Firefox and Bitwarden; a table saved on a Mac, by LibreOffice or
  Numbers; a beta tester importing their own export (parts of H1, H2 and H5).

## Decided on 2026-12-27, the menu of the guide on two lines

- On every screen: "Home, Owner, Beneficiary" (who I am), then "Q&A, Good practices" (help). The link of the online
  assistants will go at the end of the second line.
- A screen too narrow cuts the words short ("Benefi…"), it never adds a line.
- Look (2026-12-27, evening): first line dark blue, second line a quieter blue grey under a thin rule; the current page
  in bold; underlined only under the pointer.
- Rejected: wrapping at random; shorter words; a hidden menu.

## Decided on 2026-12-27, the 6 words on paper, in two places

Example: the house of Mary burns. The second paper, in a sealed envelope at her parents', saves her vault.

- Owner and beneficiary alike: one paper at hand, one in another home, **away from the file**. Words and file together
  open everything that this person can read.
- It matters for a beneficiary too: after the death of the owner, nobody can invite them again.
- Replaces "the words stay with the person" of the "Backup" decision below (I-07). The notary is still not put forward
  for the words.
- Rejected: a metal plate (too much for our users); a photo, a file or a password manager (the words end up next to the
  vault); splitting the words between two places (one lost place loses everything).

## Decided on 2026-12-27, a "Good practices" page

Example: Mary created her vault a month ago and wonders how to look after it. She has no precise question.

- A page like "Questions": a drawing, the two roles at the top, one folded advice per line. It grows over time.
- **No repetition:** an advice is written in full there only; the other pages say it in one line and link.
- Reached from the home page, the top menu and the "Questions" page. The question about categories moves there.
- In the top menu, "Questions" becomes "Q&A"; the page and the home button keep their words.
- **Every 6 months** everywhere, no longer "once a year".
- The buttons stay one above the other, as on every page.
- Rejected: everything in "Questions" (it would grow, and an advice is not a question one thinks of asking).

## Decided on 2026-12-27, "only after my death": the text of the guide

Added to the owner section of `guide/qa.md`, published. Method and limits: see "opening only after the death of
the owner" below.

- Three steps: invite, identify, add and save; do not send this file to the beneficiary, leave it with a notary on a USB
  key; tell the beneficiary to keep the 6 words and where the file is.
- **One more limit:** every copy saved after the addition opens with those words, so a newer file sent to another person
  could be passed on.

## Decided on 2026-12-27, "in 20 years": the text of the guide

Added to the owner section of `guide/qa.md`, published.

- The file: most likely a web browser, with no promise; the published format and the two decoders, for a developer.
- Then the real question, the 6 words: on paper, typed from that paper at each review every 6 months, and ask each
  beneficiary about theirs.
- **Optional advice:** keep the ZIP of the GitHub project next to the file. It holds the format and both decoders, and
  stays if GitHub or the links disappear. It holds no secret.
- Rejected: promising that the file will always open; a copy of the words at a notary (I-07); explaining the
  cryptography.

## Decided on 2026-12-27, "I have a JSON file" in the guide

Example: Mary exports her password manager, keeps the proposed format and gets a `.json` file. Kinlight refuses it.

- A question of the "Questions" page, owner section. It says first that Kinlight imports **CSV in UTF-8 only**, with a
  link to "Prepare your CSV file".
- In this order: export again as CSV; else convert with a spreadsheet on the computer (Excel, LibreOffice); else type
  the entries.
- **Never an online converter:** the passwords are in clear and the site may be a phishing trap. Delete the files and
  empty the trash afterwards.
- Text validated and added to `guide/qa.md`, published. Tried by the author on 2026-12-27 with a made up JSON file, from Excel to
  the import: no value was changed (leading zeros, `1E5`, accents, notes on two lines), but Excel is painful to use.
- Rejected: a conversion script (too technical, depends on each JSON); a step by step Power Query tutorial (long,
  different for each file, soon out of date).

## Decided on 2026-12-27, online assistants

- The "quick sheets" of the web site are named **online assistants**. Read "quick sheet" below as this.
- They are assistants that help the owner ask the right questions. Their first version is only web pages. With many
  users, two years from now for example, they could be connected to an AI: an idea, not a promise, and not written on
  the public page.
- The rules stay: nothing secret is typed on the site, and a beneficiary never needs it. An assistant with an AI would
  have to keep them.

## Decided on 2026-12-27, the roadmap page

- A page of the user guide, "What may come next" (`guide/roadmap.md`), linked from its home page: no promise, no date,
  **no version number**. No internal task and no "Not planned" list on it.
- `docs/open/ROADMAP.md` stays the reference; the page is updated by hand.

## Decided on 2026-12-27, the order after `0.1.0`

Rule: first what protects real data, then what helps a beneficiary, then what helps the owner.

- `0.2.0` new passphrase, `0.3.0` "Start here" and the colors, `0.4.0` who sees what, `0.5.0` richer entries and links
  between entries (merged: both answer "Will Bob really be able to sign in?"). Then, later: coverage table, search,
  other languages.
- The quick sheets of the web site have no version number.
- Rejected: "Start here" first (an entry titled "0 - Start here" helps meanwhile, nothing replaces a new passphrase).

## Decided on 2026-12-27, the tasks left to place

- **Before `0.1.0`:** check the trademark and the domain of the name, the legal warning about the account of a deceased
  person (guide and emergency sheet), where to keep the most recent file (guide).
- The independent review stays after `0.1.0`; the threat model before `1.0.0`; the emergency sheet for other countries
  later.
- The study of French or European "digital will" services is dropped: the competitive analysis covers part of it.
- The release to download gets its requirement in the specification (A-11).

## Decided on 2026-12-27, the features left to place

- **Not planned:** other entry types, attachments, a reminder by Kinlight, the graph of the access path (F-12), dated
  steps (F-24), sharing a passphrase among several people.
- **Update of the vault:** the guide insists that the owner books one hour in their calendar every 6 months to review it.
- Other languages: later. Passkeys, physical keys and hardware wallets: a quick sheet of the web site.
- "Account out of reach without the phone" is one of the warnings of the links between entries (`0.5.0`).
- The dependencies are copied into the repository with their licenses in `0.1.0` (L-06).
- **Backup:** the 6 words stay on paper, the original that the page asks to write. A copy of the file goes on a USB
  key or another medium, at a notary or with a relative, apart from the words. No copy of the passphrase at a notary
  is put forward (I-07). Rejected: the passphrase on a USB key (in clear, and a key stored for years can lose its data).

## Decided on 2026-12-27, opening only after the death of the owner

Example: Mary invites Bob as usual, saves the new file with his slot, and does not send it to him: she leaves it with a
notary. Before her death Bob has his words but no file that they open; the notary has the file but no passphrase.

- **Not a feature.** A file that works offline cannot know that its owner died, and a delay based on a date is defeated
  by changing the clock. It would take a third party or a server.
- The "Questions" page of the guide answers "Can my family open it only after my death?" with this method and its
  limits: replace the deposit after each important change, Bob cannot check it beforehand, a lost deposit loses
  everything (several deposits lower the risk), and it is no proof of death.
- Rejected: access after a delay or on a death certificate inside Kinlight.

## Decided on 2026-12-27, the other ideas

- **Full text search and filters:** kept, later.
- **Welcome message (E-06): not a feature.** The guided questions of the web site propose that the owner writes a
  personal message for each beneficiary: an entry that only this person sees.
- **Automatic lock after an idle time: in the beta**, to be in `0.1.0`. Unsaved changes must not be lost.
- **Access that needs two people: dropped.** Example: the daughter must validate with the spouse, and both parents die
  in the same accident; the daughter never gets in. To be reconsidered only if people ask.
- **Import from JSON or Markdown: dropped**, CSV only. The guide answers "I have another format, what do I do?".

## Decided on 2026-12-27, no printout, "in 20 years" answered by the guide

- **No printout of the secrets** (A-06, L-04): passwords in clear on paper and in the printer, soon out of date.
- **"How to open this vault" (L-03) is a question of the "Questions" page of the guide**, written during the beta,
  because everything needed to answer it exists today. The answer: the format is documented, decoders exist in two
  languages, ask a developer.
- The answer ends on the question that matters: **what do you do so that your passphrase is still there in 20 years?**
  The format can be read again later, a lost passphrase cannot be recovered.
- Rejected: a printable entry inside the vault; a printing screen.

## Decided on 2026-12-27, the emergency procedure is the first quick sheet

Example: Mary dies and her phone is destroyed. Bob opens the vault. The first red entry, "If something happens to me",
tells him not to cancel the mobile line, because codes sent by SMS would be lost.

- **It is an ordinary red entry**, written by the owner and placed first. No built-in text, no screen, no fourth color.
- A quick sheet of the web site gives the text to copy and explains why the phone comes first. The owner adapts it to
  their country, accounts and family.
- **This sheet is due for `0.1.0`**, when real data arrives, and is the model for the next ones. Its facts are checked
  before it is published: the spec marks some as not verified, and they are valid for France only.
- **Accepted:** an owner who writes nothing leaves their beneficiaries without this procedure.
- Rejected: a procedure built into Kinlight (always there, but frozen in the files already sent, tied to one country and
  to translate).

## Decided on 2026-12-27, the vault keeps, the web site helps to think

Example: Mary wonders what Bob would need if her phone is lost. A quick sheet on the web site asks the questions (who
is the carrier, where is the SIM PIN) and offers ready-made steps. She copies them into the "Procedure" and "Notes" of
an entry of her vault.

**Why**

- **Two jobs, two places.** Kinlight stores and protects what the owner wrote. Helping them decide what to write is
  writing and advice, not code.
- **Advice gets old.** A service changes its screens. A page of the site is corrected the same day, a vault file that
  was already sent never changes.
- **Kinlight stays small**, and the writing can start without waiting for a version.

**Rule**

- Templates (F-01 to F-05), standard procedures (F-23, B-04) and guided assistants (W-01 to W-06) become **quick
  sheets** on the web site, not features of Kinlight.
- The site is for **preparing**. Everything that matters is copied into the vault: a beneficiary **never needs the
  site** on the day it counts.
- Nothing secret is typed on the site.
- The 2FA fields and the warnings on what is missing stay in Kinlight (see "richer entries").

**Accepted:** the page cannot tell that a sheet was not followed; the completeness score (W-04) and the reminders
(W-03) of the assistants are dropped; the owner copies and pastes.

**Rejected:** templates and assistants inside the vault file (more code, and advice frozen in every file already sent).

**Emergency procedure (spec 4.8), same rule.** See the next section.

## Decided on 2026-12-27, who sees what

Example: Mary has 40 entries and checks that Bob sees the bank and Tom does not, without opening them one by one.

- The summary table and the preview "View as Bob" (V-07) stay planned.
- Rejected: opening the file with Bob's passphrase (Mary does not know it, by design).

## Decided on 2026-12-27, dependencies between entries

Example: the recovery codes of GitHub are in OneDrive, which needs the Microsoft account, which sends a code to Mary's
phone. If the phone is destroyed, the codes meant to replace it cannot be reached.

- The owner says which entries an entry needs (F-10), and the page warns about loops and dead ends (F-11).
- A step of a procedure can cite an entry, whose secret then shows in one click (F-20), in the same version: both link
  entries to each other.
- To settle when coded: a beneficiary may not be allowed to read the needed or cited entry.
- Rejected: writing it in "Notes" (free, but the page detects nothing).

## Decided on 2026-12-27, richer entries

Example: Mary enters the password of her bank. The bank also sends a code to her phone. Bob has the password, but
neither the phone nor a recovery code: he is locked out, and nothing told Mary.

- **One version for three things**, because together they answer "Will Bob really be able to sign in?": the 2FA and
  recovery code fields (B-03), a "device" entry with its unlock code (B-01), and warnings on what is missing (B-02,
  B-03).
- A warning never blocks a save.
- The procedure "Rebuild the phone" (B-04) goes with the standard procedures (F-23), which are quick sheets of the web site.
- Rejected: a text template in "Notes" (free, but the page cannot see what is missing, and the coverage table K-02
  would be impossible).

## Decided on 2026-12-27, the owner may draw a new passphrase

Example: a visitor sees the paper where Mary wrote her 6 words. Mary asks the page for 6 new ones, writes them down,
types them back, saves and sends the new file as usual.

**Why we allow it**

- **It is not choosing a passphrase.** The page draws 6 random words, as at the creation. Nobody ever types words of
  their own, so the rule "imposed on everyone" still holds and the new passphrase is as hard to guess as the first.
- **Ledger cannot, Kinlight can.** In a Ledger, every key and address is computed from the 24 words: new words mean a
  new, empty wallet. In Kinlight, the 6 words of the owner only open their own slot. They can change while the entries
  and the beneficiaries stay.
- **Without it**, Mary would have to create a new vault, type every entry again and invite everyone again.

**Rules**

- The beneficiaries keep their words. Nothing changes for them.
- The older files still open with the old words. The page says so, and Mary changes the passwords that matter.
- Only for an owner who has opened the vault: a lost passphrase is still lost for good.
- Rejected: no new draw, as with a Ledger (simpler to explain and one screen less, but too costly for Mary).

## Decided on 2026-12-27, French in `0.1.0`

- The screens exist in French from `0.1.0` (F-44), as the sample case for other languages. The passphrases and the
  control words stay in English. The command-line tool and the user guide stay in English.

## Decided on 2026-12-27, priority of the entries

Example: Bob must open Mary's phone before the bank, which sends a code to that phone.

- **One mark per entry, a color** (red, orange, green). It merges "Start here" (E-02, F-22) with the criticality (K-01),
  in `0.3.0`. The coverage table (K-02) comes later.
- Red comes first and means "deal with this first", green is the least critical. Red on top, as on a traffic light.
- Each group has a title in words: "Start here" (red), "Important" (orange), "Can wait" (green). The red ones are in
  the order chosen by the owner.
- Rejected: two marks, priority and color (almost the same question twice); colors without an order (sorted by title,
  "Bank" comes before "Mary's phone"); no color (less friendly).

## Decisions

Full text, with examples and rejected options: `docs/archive/decisions.md`, under the same titles. A new decision is
first written here in a "Decided on" section, and moves there at the next tag.

| Date | Topic | In short |
|---|---|---|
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

- Automatic lock (E-07): after how long, and what happens to unsaved changes.

## Log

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
