# Kinlight — Status

Single source of truth for progress. Read it at the start of every work session,
update it (and commit) at the end.

**Last update:** 2026-12-23
**Current phase:** V1 alpha (last tag `v0.1.0-alpha.10`), still far from the beta (criteria below, first real-user tests in `docs/tests/20261217_test_alpha_v3.md`), fake data only: Rust core and CLI decoder done, WASM bindings done, the page creates a vault, opens it, lets the owner edit and save the entries, and invites a person from start to finish.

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

- User guide (#3) in `guide/`: home, owner, beneficiary and Q&A pages, 9 screenshots taken by a script, one diagram,
  publication workflow. Built with the Jekyll image of GitHub and checked at 360 px and on A4 (the beneficiary page
  holds on one sheet). Published on 2026-12-23 at https://www.40tude.fr/kinlight/, not tried with people.
  The link "How to use Kinlight" is under the first screen (coded on 2026-12-23, no tag).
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

## Decided on 2026-12-23 (Android: Chrome or Edge)

Example: Bob has only Firefox on his phone. He receives the file of Mary and does not see Firefox in "Open with". He may
pick "HTML Viewer" or "Docs", which do not run the page.

- **On Android, Kinlight opens with Chrome or Edge. Firefox for Android is not supported.** It does not offer to open a
  local file (tried on 2026-12-23). Firefox on a computer is supported.
- For the user guide. Nothing to code: `app.no_script` already says to open the file in a web browser.
- Rejected: another file manager that hands the file to Firefox (an app to install); hosting the page (no server).

## Decided on 2026-12-23 (a preliminary user guide before the beta)

Example: a friend of a friend creates a vault, adds their sister, saves, then sends her the old file. She types her 6
words and reads "Wrong passphrase". Nobody is there to help.

- **No beta without a preliminary user guide:** one page for the owner, one for the beneficiary, limited to the main
  path and the known traps. The complete guide stays for `0.1.0`. This makes "the user guide exists" (2026-12-17) precise.
- **It has images, because people do not read.** Each image is tagged with the Kinlight version it was taken from.
- **Minimal first, built to grow:** what is set up now is enriched later, not replaced.
- Rejected: a beta without a guide; the complete guide before the beta (rewritten each time a screen moves); text only.

## Decided on 2026-12-23 (the user guide is a Jekyll site)

Example: a beneficiary looks for help on their phone. A Markdown file read on github.com shows them folders, code and
"Fork" buttons, and they close it.

- **The guide is a small website built by Jekyll and published by GitHub Pages**, written in Markdown in this
  repository, in its own folder `guide/`, apart from the developer documents. A Q&A and other pages may come later.
- The words of the interface are copied by hand from `web/strings.en-US.json` and checked before each publication.
- Rejected: Markdown read on github.com; HTML written by hand; a generator of our own in `xtask`, which would check the
  words but is one more tool to write and maintain.

## Decided on 2026-12-23 (one link to the guide, under the first screen)

Example: Bob receives the file of Mary by mail. Mary explained nothing and did not send a link. Only the file arrived.

- **One link, "How to use Kinlight", under the first screen only.** It leads to the home of the site, which offers
  "I own this vault" and "Someone sent me this file". The page of the beneficiary fits on one printed sheet.
- The vault still opens offline: the network is used only when somebody clicks.
- To code, with a new text in `web/strings.en-US.json`.
- A file keeps its address for good. Acceptable during the beta (fake data). The product name and a final address must
  be chosen before `0.1.0`.
- Rejected: a link on each screen (more to read, more frozen links); the guide inside the file (its mistakes would stay
  in every copy, and the images would make the file bigger); the owner sends the link (they will forget).

## Decided on 2026-12-23 (images of the user guide)

Example: a button is renamed in the next version. The guide still shows the old one, and a beneficiary looks for it on
their screen.

- **A script takes the screenshots again with one command**, with the browser tool of the page tests (Playwright),
  phone size, sample data. Each image has a caption with the Kinlight version.
- **No image shows the 6 words.** The script replaces them with `WORD-WORD-WORD-WORD-WORD-WORD`.
- Two folders: `guide/images/auto/` (written by the script, never edited by hand) and `guide/images/manual/` (what the
  script cannot photograph). A Jekyll include, `shot.html`, shows an image with its version.
- One new, very simple diagram on the home page, who sends what to whom. It would also answer issue #2.
- Rejected: screenshots by hand (forgotten, of different sizes); diagrams only (the reader does not recognize their
  screen); one image per screen (too long).

## Decided on 2026-12-23 (plan of the preliminary user guide)

Example: years after their invitation, a beneficiary takes out the printed sheet, in shock. They must find what to do in
the first three lines.

```text
index.md         How to use Kinlight, test notice, "I own this vault", "Someone sent me this file", diagram
beneficiary.md   A. The day you need it (first line: "First time? Go to B.")
                 B. The first time: invitation code, 6 words on paper, 4 control words, new file, delete the old one
                 C. If something goes wrong
owner.md         Before you start, create, entries, add a beneficiary, save, over time,
                 If something goes wrong, What Kinlight cannot do
qa.md            Two sections: Owner, Beneficiary
```

- **The beneficiary page starts with the day it is needed**, not with the invitation.
- **A Q&A page from the start**, with the two sections, even if empty.
- The beneficiary page aims at one printed sheet with its 4 images. If it cannot be read, come back to two pages.
- Rejected: the chronological order (the whole procedure to read on the worst day); no Q&A page, the "If something goes
  wrong" parts standing in for it.

## Decided on 2026-12-23 (Q&A: a beneficiary who lost the file)

Example: the owner has died and a beneficiary only has their 6 words. A copy of another beneficiary opens with them,
if it was saved after they were added.

Texts for `guide/qa.md`:

> **I lost the file, but I still have my 6 words. What can I do?**
> Look for it first: your messages, your downloads, a USB stick. Its name starts with `kinlight_vault_`, then the name
> of the owner.
> If the owner is alive, ask them to send you their latest file. Your 6 words open it. You do not need a new invitation.

> **I lost the file, and the owner has died. What can I do?**
> Your 6 words open any copy that was saved after the owner added you.
> - Ask the family and close friends of the owner. Their file is the same as yours: your 6 words open it.
> - Look for a USB stick or a printed note among the things of the owner, and ask the notary.
> - If you find several files, take the one with the latest date in its name.
>
> Ask for the file only. Never give your 6 words to anybody.
> If no copy exists, the content is lost. Nobody can rebuild it, not even Kinlight.

- `owner.md` advises: "Tell the people you trust who else has your file." The beneficiaries then know each other.
- Rejected: advising to search the mail or the accounts of the dead person (a legal question, still open in the
  roadmap, "To place"); keeping the list of who has a copy to the owner alone.

## Decided on 2026-12-23 (Q&A: no categories for the entries)

Example: an owner has 60 entries and wants one beneficiary to see all the bank ones.

Text for `guide/qa.md`:

> **There are no categories. How do I sort my entries?**
> Kinlight has no categories, by design: no list of categories suits everybody. Your titles make your own.
> Start each title with the same word: first the family, then the name.
> - Bank - Main account
> - Bank - Savings
> - Health - Insurance
>
> Entries are sorted by title, so a family stays together.
> To let a person see a whole family, edit this person, type "Bank" in "Search a title", then press "Tick all". The
> button ticks only the entries found.

- The answer says that the lack of categories is a choice.
- Rejected: real categories (decided on 2026-12-18, no list on which everybody agrees); promising them for later.

## Decided on 2026-12-23 (Q&A: never call a number you did not already have)

Example: the owner receives a message in the name of Bob, with a code and the number of a hotel. The voice that answers
is made by an AI.

Text for `guide/qa.md`:

> **Can I call them at their hotel to compare the control words?**
> **NO. Absolutely not.** Call only a number you already had, such as their mobile phone.
> In the whole chain, the weakest link is not the encryption. It is the human being.
>
> Example: you receive a message: "It's Bob. My phone is broken, call me at my hotel, here is the number. And here is
> my code." You call. You hear the voice of Bob, friendly and in a hurry. It is not Bob: an AI copies their voice. The
> 4 words match, because they are the words of the code of the thief. You have just given a stranger everything you
> chose for Bob.
>
> **The safest way: do it together, in the same room**, and press "We are in the same room". Look away while they write
> down their 6 words.
> You cannot reach them and cannot meet? Wait. Nothing is lost.

- The tone is strict on purpose: no "better not".
- Rejected: allowing the hotel when the owner recognizes the voice (it asks the owner to judge the risk, and a voice can
  be copied).

## Decided on 2026-12-23 (the address written in the vault file)

**One site, two addresses:**

- `https://www.40tude.fr/kinlight/`: the domain of the author;
- `https://40tude.github.io/kinlight/`: the address given by GitHub. Today it forwards to the first one, as mail is
  forwarded to a new home.

**The only question is which one is written in the vault file.** Once a file is sent, it cannot be changed.

Example: in 5 years the author stops paying for `40tude.fr` and removes it from the GitHub settings. A beneficiary
opens their old vault and clicks the link.

| Written in the file | What the beneficiary sees |
|---|---|
| `www.40tude.fr/kinlight/` | an error, or the site of somebody else |
| `40tude.github.io/kinlight/` | the guide |

- **The file holds `https://40tude.github.io/kinlight/`.** Nothing changes today: the reader arrives on
  `www.40tude.fr`. The day the domain disappears, the link still works.
- Still true only while the GitHub account and the repository keep their names: settle them before `0.1.0`, with the
  product name.
- Rejected: `www.40tude.fr/kinlight/`, a nicer address that dies with the domain.

## Decided on 2026-12-24 (an illustrated guide)

Example: somebody who has never heard of Kinlight opens the guide and meets a diagram of who sends which code. They
wanted to know what it is and what it is for.

- **The guide says what and why before how**, takes the reader by the hand, with much drawing and little text.
- **One step: a big number, a drawing, one short sentence.** A screenshot only when a button must be found.
- Colors: deep blue, yellow, warm white, green for success.
- Drawings are original, made by a script (`docs/assets/guide_art.mjs`). Styles seen elsewhere are ideas only.
- Home page: a family drawing, three drawn steps, then Owner, Beneficiary and Questions. The technical diagram of
  2026-12-23 is removed.
- One page at a time, the home page first, on the branch `docs/illustrated-guide`.
- Screenshots mix computer and phone. The owner page says that a computer is best and that an Android phone works.
- The owner page starts small: a practice vault with one made-up entry, one invitation, then "What's next" (delete it,
  add real entries and people, send the new file). A new drawing opens the page.
- The beneficiary page follows the same style: "Need it today?" first, then reassurance and five drawn steps, computer
  and phone screens. On paper the drawings are hidden.
- The Questions page: two tiles, Owner and Beneficiary, and folded answers.
- The Questions page explains the Shortcuts detour for iPhone and iPad, to read only; the owner page links to it. This
  replaces "not for users" of 2026-12-20. iPhone and iPad stay unsupported.
- Rejected: a progress bar and previous and next buttons (more clicks and code); 8 to 10 pages.

## Decisions

Full text, with examples and rejected options: `docs/archive/decisions.md`, under the same titles. A new decision is
first written here in a "Decided on" section, and moves there at the next tag.

| Date | Topic | In short |
|---|---|---|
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

- Complete user guide for `0.1.0` (#3), after the tests with people.
- Test on Safari (macOS). Firefox on a computer tried on 2026-12-23.

## Open decisions

- Guest screen without "Type my passphrase again" and without the advice about other words: to confirm after the real-user tests.
- What freezing the format at `0.1.0` covers (the cryptography and the container, and whether entries may gain optional fields).

## Log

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
