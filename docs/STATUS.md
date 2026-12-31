# Kinlight — Status

Single source of truth for progress. Read it at the start of every work session,
update it (and commit) at the end.

**Last update:** 2026-12-30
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
  banners. New tree and first text of the 360 degree tour tried by the author and merged (2026-12-29). Decision tree in
  the tour, `computer_owner`, `computer_other`, the announced `wallet_ledger` and `docs/ASSISTANTS.md` merged and
  published (2026-12-30). Now: the guide only, top-down (decided on 2026-12-31). To settle: three choices made while
  coding, the fake assistants.
- User guide (#3) in `website/guide/`: home, owner, beneficiary and Q&A pages, a page about CSV files, 13 screenshots taken by a script, one diagram,
  publication workflow. Built with the Jekyll image of GitHub and checked at 360 px and on A4 (the beneficiary page
  holds on one sheet). Published on 2026-12-23 at https://www.40tude.fr/kinlight/. Tried with people on 2026-12-24:
  the main feedback is that it was "a bit frightening".
  The link "How to use Kinlight" is under the first screen (`v0.1.0-alpha.11`).

## Next (V1)

Still to try: report a problem with a GitHub issue (the e-mail way is tried).

Next: the introduction of the 360 degree tour, then a last check of the categories of "Keys to everything", then its
assistants (`computer_windows` and `computer_mac` among them) and the French tour. A test sheet (10
situations, 3 testers) to check the families was proposed. To verify: a new SIM card with the number of the owner after
a death (Orange).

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
4. Online assistants of "Keys to everything", after the guide: write them in English, then translate them into French
   by following `docs/LOCALIZATION.md`.

## Decided on 2026-12-31: top-down, the guide first, the assistants after

Example: writing `computer_windows` now could be wasted if the families or categories move. So:

The four families are reviewed and stay as they are for now. In order of priority:

1. The introduction of the 360 degree tour: make the reader want to read, explain the method, reassure. In progress,
   the author is rereading it.
2. Check once more that "Keys to everything" holds the necessary and sufficient categories. Probably nothing to
   change, and one can be added later.
3. Write or rewrite the assistants of those categories: all of it is still to do. Then stop: they ship with `0.1.0`.

No assistant is written before step 3. What the guide asks of them is noted meanwhile as comments in
`website/assistants/template_assistant.md`, and the tour may promise what the existing pages do not do yet.

## Decided on 2026-12-31: a goal and a decision tree for every family

On the 360 degree tour, each family starts like "Keys to everything": a paragraph "The goal:", then a decision tree.
"Digital life", "Money and administration" and "Home and devices" hold placeholders for now.

## Decided on 2026-12-31: two rules for every assistant

- An assistant holds at least one **TODO:**, else it has no reason to exist.
- It helps the owner decide: keep, transfer or close. If kept: free or paid. If paid: how payment and renewal go on
  (card, bank account, date).
- Both are in `website/assistants/template_assistant.md` and `docs/ASSISTANTS.md`. The existing pages do not follow
  them yet.

## Decided on 2026-12-30: the rule to place an assistant

Example: GitHub asks for an email and a phone, but it only gives access to code: it does not go to "Keys to
everything".

1. Without it, is the loved one kept out of several other things? Then "Keys to everything".
2. Else, what does the loved one want to do? Choose the family, then the category.
3. One place only. What the assistant depends on is written inside it, with a link.

- A device is placed by what it is used for. Example: a Ledger goes to "Savings, investments and crypto", not beside
  the encrypted USB sticks. It replaces "a device goes where it is" (2026-12-29).
- A page to come may be announced by an empty assistant, without the line `checked`. First one: `wallet_ledger`.
- It replaces the test of 2026-12-29, "what opens the access to something else": almost everything opens something.
- Rejected: families by type of resource ("Accounts & services" would hold almost everything, proposed by another AI);
  a second classification beside the tree of the screen.
- The category "Websites and domains" becomes "Websites, domains and code" (« Sites web, noms de domaine et code »):
  a writer of "GitHub" finds its place. The identifier stays `websites_domains`. Rejected: a category "Developer
  platforms" (empty for almost every owner); the hint alone.
- One short page per intention. Example: Microsoft gives three assistants, the account ("Main accounts"), "keep or stop
  Microsoft 365" ("Online subscriptions"), "get the files of OneDrive back" ("Cloud storage and photos"), which link to
  each other; written one at a time. Same for Apple and Google. Rejected: everything under "Main accounts"; one long
  page; one page shown in three categories.

## Decided on 2026-12-29: a decision tree on the 360 degree tour

Example: Mary reads the tour and sees that, with her computer lost and her phone line closed, only the recovery codes in
her vault are left to her son.

- A tree, drawn with drawio, shows where a loved one starts. It is published now: the product is in beta, and the site
  may show work in progress.
- It sits in the family "Keys to everything", after its drawing: two or three lines that introduce it, then the tree,
  then the categories. The loved one has their passphrase and the vault. Its questions: their computer, then their
  phone; each answer leads to its own detailed path.
- The lines above the tree state the goal of the family: be at a computer, able to sign in and to confirm the second
  step with a phone. Without their computer, use another one; without their phone, set up another one.
- The tree holds little text: numbers, explained under it; a number leads to an assistant (to be refined). A new SIM
  card does not bring the code application back: say so.
- Number 1 leads to an assistant "the owner's computer", number 2 to an assistant "another computer". An assistant may
  be short. When the subject is broad (get a phone working again), a number leads to a category, where the owner
  chooses their case.
- Under the tree, the legend speaks to the owner: what the loved one must be able to do, then what the owner does today.
  Number 4: the loved one signs in to the carrier account in the owner's name and orders a new SIM card (lost phone).
  Number 7 (email) is optional: privacy, but some accounts send their codes by email.
- The questions of the tree are "can they open your computer, unlock your phone"; the path is the usual one, not the
  only one; the main mailbox is to prepare when other accounts depend on it (the word "Optional" is gone).
- What the owner has to do is marked **TODO:**, in capitals and in bold (2026-12-30, `docs/ASSISTANTS.md`).
- First assistants, in this order: `computer_owner` (number 1) and `computer_other` (number 2), both short, then
  `computer_windows` and `computer_mac` for the details.
- The images of the trees used in the tour are in `website/assistants/en/images/`; the resources of the tour, the
  drawio sources among them, in `website/assistants/assets/`.
- Rejected: publishing it once the computer assistants are written.
- The same idea may later serve the other families; nothing is done for them now.

## Decided on 2026-12-29: a category "Main accounts"

Example: Windows asks Mary's son for the BitLocker recovery key, then her iPhone is locked by the Apple account.

- "Main accounts" (Microsoft, Apple, Google, Samsung) in "Keys to everything", after the smartphones, before the
  email; red. Legacy contacts are there. Gmail stays in "Email". Specific assistants, one per account.
- Rejected: inside "Sign-in and security"; repeated under computers and phones; first.

## Decided on 2026-12-29: French words of the tree, and the French tour

- "Keys to everything" is « Les clés d'accès » in French; the other French names are validated.
- The French tour (`website/assistants/fr/tour.md`) is written once "Keys to everything" is stable, not
  necessarily complete.

## Decided on 2026-12-29: the assistants cover what is digital

Kinlight is a digital legacy vault, not a list of everything. Example: a Medium subscription is covered, a
motorbike magazine on paper is not. A will, the papers of a notary or of a bank are not covered. Nothing stops an
owner from writing an entry with no login and no password (where the keys of the country house are), but the
assistants do not aim at it. The names of the families are to be checked against this.

## Decided on 2026-12-29: where a subject goes

Example: a contributor writes about the mailbox and hesitates between two families. The families are read from the
top: what opens the access to something else goes to "Keys to everything" (email included); the rest is sorted by
what the loved one wants to do, not by technology.

- Rejected: one assistant in two places; a family "Other".

## Decided on 2026-12-29: a color and a word per category of assistants

Example: Mary has one hour. The tour shows her at once where to start.

- Red "Start here", orange "Important", green "Can wait": the words planned for the entries in `0.3.0`. A color is an
  advice; the owner judges as they want.
- Red: the five categories of "Keys to everything", Banks and payments, Alarms and cameras. Green: Social networks,
  Online subscriptions, Websites and domains, Online shopping, Connected home, Vehicles. Orange: all the others.
- Rejected: the color without the word (color blindness, black and white printing); a color per assistant.

## Decided on 2026-12-29: four families of assistants

Example: Mary wants her Facebook page to become a memorial page. The Facebook assistant asks this there, not in a
family of its own.

- Keys to everything; Digital life; Money and administration; Home and devices.
- Every assistant about an account also asks what to do with it afterwards (close, keep, transfer).
- Categories of "Keys to everything", in the order of need: Computers; Phone lines and internet; Smartphones and
  tablets; Email (was in "Digital life"); Sign-in and security. Rejected: "Computers and smartphones" as one category;
  "Sign-in and security" first.
- Categories of "Digital life", what cannot be replaced first: Cloud storage and photos; Messaging; Social networks;
  Online subscriptions; Websites and domains. Rejected: a category "Games"; messaging with social networks.
- Categories of "Money and administration", the most urgent first: Banks and payments; Household bills; Insurance;
  Taxes and public services; Savings, investments and crypto; Online shopping. A name of one country (Ameli) goes in the
  title of an assistant, not in the tree. Rejected: a category "Crypto"; a category "Work".
- Categories of "Home and devices", what blocks first: Alarms and cameras; Home network and Wi-Fi; NAS and backups;
  Connected home (TV, Chromecast, Alexa and other speakers); Vehicles. The device goes here, the account it uses stays
  where it is. The internet subscription is in "Phone lines and internet", the network in the house is here. Rejected:
  one category "Connected home"; the Wi-Fi with the internet line.
- The tree is complete (22 categories, "Main accounts" included, see above).
- Rejected: five families chosen earlier the same day ("Family, health and wishes" or "People and wishes" held almost
  nothing digital); a family "Health".

## Decided on 2026-12-29: the words of the tree of the assistants

Example: a contributor adds "Orange: get your phone line back". The family "Keys to everything" holds the category
"Phone lines and internet", which holds this assistant.

- Family, category, assistant: the words that the code and the documents already use.
- Rejected: class and instance (in programming an instance is one object of a class, not a sub-group); category and
  subcategory ("category" would change its meaning).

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
| 2026-12-30 | the rule to place an assistant | Keys only if several things depend on it; else by what the loved one wants to do |
| 2026-12-29 | a decision tree on the 360 degree tour | Where a loved one starts; drawio, published during the beta |
| 2026-12-29 | the assistants cover what is digital | No will, no paper documents |
| 2026-12-29 | where a subject goes | Keys first, else by what the loved one wants to do |
| 2026-12-29 | a color and a word per category | Start here, Important, Can wait |
| 2026-12-29 | four families of assistants | Keys, digital life, money and administration, home and devices |
| 2026-12-29 | the words of the tree of the assistants | Family, category, assistant |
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

- Assistants: a decision tree inside a broad category (for example an iPhone at Free). Idea still vague, not now.
- Assistants: does "keep, transfer or close" apply to the pages about a device (`computer_owner`, `computer_other`)?
  Proposed: only to pages about an account or a service. To settle when the assistants are rewritten.

- Printing (issue #10): how to block it, and whether the 6 words drawn at creation are blocked too.
- Web site: the three choices made while coding (`docs/open/assistants.md`), the emoji of the "under construction"
  banner.

## Log

The 10 newest entries. Older ones: `docs/archive/log_from_status.md`.

- 2026-12-31: 360 degree tour: placeholders for the goal and the decision tree of the three other families.
- 2026-12-31: Two rules for every assistant added to the template; introduction of the tour reworded; top-down order
  decided.
- 2026-12-30: 360 degree tour: links to the families built from the tree, and a new introduction by the author (look
  around first, then decide what to leave), merged and published.
- 2026-12-30: `feat/keys_tree` merged into `main` and published: rule to place an assistant, short pages per
  intention, category "Websites, domains and code", Ledger announced.
- 2026-12-30: Branch `feat/keys_tree`: decision tree in the 360 degree tour (pictograms and numbers, drawio),
  assistants `computer_owner` and `computer_other`, guide `docs/ASSISTANTS.md`. Built with Jekyll in WSL, no overflow
  at 360 px. Not yet tried by the author.
- 2026-12-29: Branch `feat/assistants_tree`: tree of the assistants decided one point at a time (4 families, 22
  categories, colors, drawings, digital only), then coded with a first text of the 360 degree tour. Seen in Chrome
  with a local Jekyll (WSL), no overflow at 360 px. Tried by the author, French names
  validated, category "Main accounts" added, merged.
- 2026-12-29: Branch `feat/assistants_layout`: assistants in one folder per language, images fall back to English. Built
  with Jekyll in WSL, links checked, a Polish copy without images tried in a temporary folder. Tried by the
  author, merged.
- 2026-12-29: Branch `refactor/website_layout`: `guide/` is now `website/`, the pages of the guide are in
  `website/guide/<code>/`. New addresses, links of the page and documents updated.
- 2026-12-29: STATUS.md kept short: at each tag, 10 log entries and 20 decision lines stay; older log entries are in
  `docs/archive/log_from_status.md`.
- 2026-12-29: Tag `v0.1.0-beta.7`: user guide in French, one folder per language, screenshots in the language of the
  page, new addresses of the guide. Page tests green (92) on a PC. Decisions moved to the archive.
- 2026-12-29: Branch `feat/guide_layout`: one folder per language in `guide/`, screenshots in French. Tried locally by the
  author, merged.
- 2026-12-29: User guide translated into French (8 pages), reviewed and tried locally by
  the author. `LOCALIZATION.md`: preparation
  and anchors added.
- 2026-12-29: Header of the web site as in the vault, tried locally by the author. Printing the vault shows a password in clear:
  issue #10, to fix before `0.1.0`.
