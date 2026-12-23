# Kinlight — Status

Single source of truth for progress. Read it at the start of every work session,
update it (and commit) at the end. Keep it short: move old details to the log.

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

0. Automated tests of the page (#6), then run by the CI: the first 4 scenarios are written in `e2e/`, the later ones are listed in the issue
   (`docs/archive/page_tests.md`).
1. `web/` UI + `xtask` producing one self-contained HTML. Left: tickable procedures. To try on a phone: the update of a vault
   (tried on a PC only), above all finding the old file in the file picker.
2. Real-user tests: invitation with spouse (in person) and a remote person (by phone). They must
   check the imposed 6-word passphrase (typing errors, time, non-English speakers, spec S-04) and
   that nobody confuses the control words with the passphrase (spec I-09).
3. Real-user test of the owner: after a save, do they read the message, and which file do they open the
   next time? It must be the new one. The page cannot delete the old file, a browser forbids it.

## Decided on 2026-12-22 (guiding principles: a separate document)

Example: somebody proposes to send the file through a small server, and the answer should take one line.

- **The guiding principles get their own document.** Draft in `docs/open/guiding_principles.md`; once validated, it
  becomes `docs/PRINCIPLES.md`, linked from `README.md`, `docs/DEVELOPERS.md` and `CLAUDE.md`. The principles
  themselves are not decided yet.
- Rejected: a section of `docs/DEVELOPERS.md`, of the specification, of `CLAUDE.md` or of `README.md`.

## Decided on 2026-12-22 (tests of the page: end to end)

Details: `docs/archive/page_tests.md` (#6). Example: "Edit" on a beneficiary did nothing from 5 entries, and no test ran
the page.

- **The page is tested end to end only:** a real browser on the file built by `xtask`, unchanged.
- Rejected: JavaScript unit tests (`app.js` would have to be split, so the delivered page would change), a simulated page
  such as jsdom (its Worker and network policy are not those of a browser), and screenshot comparison (too many
  failures for nothing).
- **The tool that drives the browser is Playwright** (Microsoft). The beta criteria need Firefox and Safari, and it
  waits by itself for what appears, such as the entries after the passphrase.
- Rejected: Puppeteer (nothing for Safari), Selenium (more code for the same test), and Rust crates limited to Chrome
  (`chromiumoxide`, `headless_chrome`).
- **The tests are written in JavaScript, and npm enters the repository for them only**, in their own folder with its
  own `package.json`. The interface uses no npm package and the delivered page does not change.
- Rejected: Python (a third language in the project, more packages) and Rust (`playwright-rs` is the work of one
  person, before 1.0, and ships a Node.js runtime anyway).
- **First four scenarios, in this order:** Bob opens the sample vault; the whole story from creation to the new file
  opened by Bob; with 5 entries, edit then remove Bob; HTML pasted in every field stays text (F-47). Later: update of a
  vault, wrong passphrase, lists and search, damaged vault.
- Rejected: everything at once, and one test per screen.
- **Four configurations for every scenario**, with the browsers that come with Playwright: Chromium on a computer
  (1280 px), Chromium as a phone (360 px, touch), Firefox on a computer and WebKit on a computer. Start with Chromium on
  a computer, then turn on the others as soon as the first scenario passes.
- Rejected: WebKit as a phone (iPhone is not supported), Firefox as a phone (not really emulated), the installed Chrome
  and Edge (versions differ between machines), and Chromium alone. A real phone and a real Mac are still tried by hand.
- **The tests live in `e2e/` and one command runs them, which first builds the pages with `xtask`**, so an old file is
  never tested. `docs/DEVELOPERS.md`, "Tests", explains them to a newcomer and is completed when they are written.
- Rejected: building by hand before (forgotten one day) and a PowerShell script around (not the same on Linux).
- **In the CI, the page tests are the last steps of the two "latest" jobs**, Windows and Linux, in the four
  configurations. Playwright and the browsers are installed by commands. No report is kept: it would hold copies of the
  built page. The added time is measured at the first run.
- Rejected: Linux only, the "minimum" job (it checks old versions, not the page), a separate workflow (it would build
  everything again), and caching the browsers.
- **A test that fails one time in ten is a bug to fix, in the test or in the page.** No automatic retry, at home or in
  the CI; no fixed pause, a test waits for something visible. One that cannot be fixed at once is set aside with
  `test.fixme` and a GitHub issue.
- Rejected: retries (a rare real bug would pass), removing the test, and longer timeouts everywhere.
- **No passphrase in the output of the tests, even a fake one.** They are typed by one small function that replaces the
  error of Playwright, which would quote them. The value of a secret field is never asserted, and no trace is recorded
  in the CI. Check with a failure made on purpose.
- Rejected: accepting it because the data is fake, filling the field without the typing of Playwright, and filtering the
  log afterwards.
- **The output folder of the tests is not kept** (`preserveOutput: "never"`): after a failure, Playwright writes there a
  copy of the screen, which can hold a typed passphrase.
- **A failed test may show the titles and texts of the sample data**, public in this repository. Passphrases stay
  forbidden. Example: Bob does not see the right entries, and the failure lists their titles.
- Rejected: masking them, a failure would then say almost nothing.
- **A short fixed list is still tried by hand** (`docs/DEVELOPERS.md`, "What is still tried by hand"), before each tag
  that changes `web/` and, for real devices and people, before the beta. Every bug found by hand gets a test, when a
  test can see it.
- Rejected: nothing written, everything by hand at each tag, and renting phones online.
- **Nothing more for flaws in the npm packages:** Dependabot alerts and security updates cover them, and they are not in
  the delivered page. The version of Playwright, and so of its browsers, is raised by hand before the beta, then at each
  version.
- Rejected: `npm audit` in the CI, and automatic version updates.
- **The document is archived** (`docs/archive/page_tests.md`), now that the four scenarios run. The later scenarios are
  followed in issue #6. Rejected: keeping it open until they are written, no question is left in it.

## Decided on 2026-12-22 (tickable procedures before the beta)

Example: Bob follows the procedure of the bank, stops at step 3 and comes back the next day.

- **Ticking the steps of a procedure comes before the beta** (spec F-21), as the beta criteria of 2026-12-17 already
  said. The roadmap had placed it in `0.2.0`.
- Rejected: after `0.1.0`, proposed in `docs/open/beta_readiness.md` (decision 4).
- Still open: where the progress is kept (F-31).

## Decided on 2026-12-22 (CI: when it runs)

Example: one evening the author fixes a line of `kinlight-core`, commits on `main` without `cargo fmt --check` and
pushes. A week later, `alpha.10` is tagged on that commit.

- **The CI runs on a push to `main`, on a pull request, and by hand** (`workflow_dispatch`, for example after a new Rust
  release). The failure shows before the tag, and an outside contribution is checked before the merge.
- Rejected: on a tag (the tagged commit was already checked on `main`; the release line of the beta will add its own
  trigger), on a push to every branch (each pull request would be checked twice), skipping commits that only touch the
  docs (little to gain on a public repository, and a wrong filter skips a real check), and a scheduled run (to see again
  with the dependency checks).

Example: a path in `xtask` only works on Windows. Everything passes for the author, and `dist` fails for someone on
Linux.

- **The CI runs on Windows and Linux, with the same checks on both.** Windows is the machine of the author, checked from a
  clean clone without `.cargo/config.toml`. Linux covers contributors and people who rebuild the page or the decoder.
- Rejected: Linux only, Windows only, and macOS as a third system (the risk on a Mac is mostly Safari, which these checks
  do not test; to see again with #6).

Example: a dependency started to require Rust 1.89 while the guide announced 1.88. The author, on a much newer Rust,
could not see it.

- **Full checks on Windows and Linux with the latest stable Rust and the latest Node.js LTS.**
- **A third "minimum" job, on Linux only,** with Rust 1.89 and Node.js 24.7: tests, page build and decoder. No format
  nor lints, which change from one version to the next.
- **`rust-version = "1.89"` in `Cargo.toml`** (to code): cargo tells whoever has an older Rust, and `cargo update` avoids
  dependencies that require more.
- Accepted limit: a new stable Rust may add a lint and turn the CI red without any change in the repository.
- Rejected: latest versions only (the announced minimums would silently become false), minimum only, the minimum on
  Windows too, and a pinned `rust-toolchain.toml` (to see again with the release and its checksum).

Example: a stranger opens a pull request that changes the page to send the passphrase to a server. If the CI kept the
built page, a trapped `kinlight_creator.html` could be downloaded from the official repository.

- **The CI builds the page to check that it builds, then throws it away.** The only official download stays the future
  release, with its checksum (spec S-15).
- Rejected: keeping the page at every run, and keeping it on `main` only (a second place to download, without checksum,
  for versions that nobody tried).

Example: a flaw is published in `hpke`, which protects the keys of each person. Nothing was committed for three months,
so nobody warns the author, and the page built from the repository holds the flaw.

- **`cargo audit` in a separate workflow:** on a push to `main`, on pull requests and once a week. It is the one
  exception to "no scheduled run". A red run for a flaw is not confused with a red run for the code.
- **Dependabot alerts and security updates**, repository settings, turned on by the author. A known flaw opens a pull
  request with the fix. Nothing is merged without the author; before merging, try the built page, which the CI does not
  test yet.
- **No version updates** (no `dependabot.yml`): a new version without a flaw changes nothing by itself.
- Accepted limit: GitHub disables the weekly run of a public repository after 60 days without activity. The alerts stay.
- Rejected: `cargo deny` (a configuration file to maintain; to see again with L-06), Dependabot version updates (too much
  noise for one person, on cryptography code), alerts without security updates (the author would have to find the fix),
  and nothing before the beta.

Example: the account behind a third-party action is taken over and the called version is replaced; the next push runs
this code in the CI.

- **Only the official actions of GitHub** (`actions/...`), called by major version number. The rest is done with commands
  (`rustup`, `cargo install cargo-audit --locked`).
- **Read-only token** (`contents: read`) in every workflow.
- Rejected: third-party actions pinned by SHA (to update by hand) or called by version number.

Example: a format change breaks how `xtask` reads a vault. The blank page still builds, and the CI would stay green.

- **The CI builds both the blank page and the page with the sample vault** (fake data only).
- Rejected: the blank page only, and the page with a vault only (the blank page is the file that people receive).

A failed check warns and blocks nothing: no branch protection rule was decided.

After the first run, which was slow: compiled dependencies and `cargo-audit` are cached with `actions/cache`.

## Decided on 2026-12-22 (update a vault to a newer page)

Threats, screens and reasons: `docs/archive/update_vault.md`. Example: Mary's vault was made with a page that has a bug.
"Save" copies that page, so the fix never reaches her vault. **Coded and tried by hand: `0.1.0-alpha.9`.**

1. The new creator file has a button "Update a vault I already have". The old file is read as data, never run.
2. The whole vault is taken, nothing of the page. Same passphrases, nobody to invite again.
3. The opened vault says "NOT updated yet. Is this your latest vault?", with the file version and the usual lists.
   Nothing is written before "Save".
4. Only the owner passphrase updates. A beneficiary is refused.
5. Nothing is saved automatically.
6. After the save: "Open the new file once, then delete:" and the name of the chosen file.
7. Same message: send the new file to all beneficiaries (exception to the rule of 2026-12-18).
8. Before release `0.1.0`, no conversion. From `0.1.0`, every newer page reads every older vault **without loss**, no
   field is ever removed, and the vault carries a format revision.
9. A page refuses a vault saved by a newer version of Kinlight or with a newer format revision.

- **Known risk, not removed: a fake Kinlight** that asks for the file and the passphrase. Only one official download
  place and the guide reduce it. Spec S-15.

- While coding: the "Wrong passphrase" message of the update screen leaves out "Prove my identity", a button that
  this screen does not show (accepted, exception written in `CLAUDE.md`). A chosen file above 100 MiB is refused.
- Checked in headless Chrome on 360 px with fake data: trapped old file, newer version and revision, old format, file
  without a vault, beneficiary, lock before save, saved file opened by a beneficiary, 6 beneficiaries.

## Decided on 2026-12-22 (sample data in English)

Example: a tester opens the sample vault. The screens are in English, but the entries were in French.

- **Sample data, tests and code examples are in English.** The sample vault of `test-vectors/v1` is regenerated, with
  the same three passphrases: Mary POPPINS (owner), Bob RAZOWSKI and Han SOLO. Mary is not a RAZOWSKI, which is the
  name of Bob. Some tests keep accented text, to check that it survives encryption. Part of #1.
- The diagrams, the specification and `docs/DEVELOPERS.md` use the same names. The history of decisions, the test
  notes and `prototypes/` keep the old ones.

## Decided on 2026-12-22 (under the first screen)

Example: a friend receives the creator file, fills a vault with real passwords, then reports a bug. Bob, for his part,
is the beneficiary of Mary and of Paul and does not know which file is in front of him.

```text
  Test version. Do not store real passwords.
  Vault of Mary RAZOWSKI
  File version: 20261220_170432 (UTC)           Kinlight 0.1.0-alpha.8
```

- **On the first screen only**, in grey: the lock screen, or the name of a new owner (no "Vault of" nor file version
  there). Spec F-49.
- **The notice tells the tester what to do.** "Use fake data only" could be read as "this vault holds fake data and
  cannot be changed". It goes away by itself when the version has no suffix (`0.1.0`).
- **The name of the owner is written in clear in the file** at each save (`kinlight-owner` element, outside of the
  vault: the format does not change). The file name already shows it, but renaming the file no longer hides it. A file
  saved before this change shows no name. Spec S-07, S-12.
- Rejected: reading the name from the file name (lost when the file is renamed, and phones do not always give it), the
  footer on every screen, a window to close at the start.
- A link to an online user guide may come under the first screen. Not decided, see "Open decisions".
- Checked in headless Chrome (360 px and computer): creation, save, lock, renamed file. Tried by hand on 2026-12-22 on a computer
  and with the narrow screens of the developer tools (414 and 331 px), not on a phone.

## Decided on 2026-12-22 (vault and file)

Example: Bob receives Mary's file by mail. The interface said "vault", "file" or "page" for the same object, and he
could not tell whether he had one thing or three.

- **"vault" inside Kinlight, "file" outside.** Create, open, lock and save the vault; keep, send, delete and find the
  file. "Keep this file: it is your vault" makes the link. The interface never says "page" for the object.
- Rejected: "vault" everywhere ("Delete this vault" sounds like destroying Mary's data, and Bob sees a file in his
  Downloads folder), "file" everywhere (the name of the product is lost, and "lock the file" means nothing), and
  "vault file" (two words for one object). Replaces the proposal of `docs/open/add_beneficiary.md`.
- The two unexpected error messages say "Close this tab", not "Close this page". Rejected: "Close this file" (a browser
  does not close a file) and no closing step (opening the file again would leave two tabs).
- Coded in `web/strings.en-US.json`.

## Decided on 2026-12-22 (no copy button for a password)

Example: Bob opens the vault on his phone to sign in to the bank. The password has 20 characters. He presses "Show
password", then types it again, or selects it and copies it himself.

- **No "Copy" button next to the password of an entry.** The page never puts a secret in the clipboard by itself: the
  clipboard can keep it in its history or sync it to another device. Spec E-05.
- Known limit: the shown password can be selected and copied by hand. Without a button, Bob can also make a typing
  mistake. The tests with people will say whether the button is missed.
- Rejected: a "Copy" button, and a button that empties the clipboard after a delay (not reliable in a browser, and the
  history stays).

## Decided on 2026-12-21 (version names)

Written in `docs/DEVELOPERS.md`, "Versioning". Example: the page shows `0.1.0-beta.2`, so a tester knows it is a beta of the first release and uses fake data only.

- Semantic Versioning: `0.1.0-alpha.N`, `0.1.0-beta.N`, then the release `0.1.0`, then `0.2.0` up to `0.99.0` (one minor version per main feature), `1.0.0` only when criteria written in the roadmap are met. A fix alone is a patch, such as `0.3.1`.
- **Real data is allowed from `0.1.0`, so the format is frozen at `0.1.0`** (it was `1.0.0` before). Before that, fake data only.
- Old tags `v1.0.0-alpha.1` to `7` were renamed `v0.1.0-alpha.1` to `7`, same commits. `Cargo.toml` is at `0.1.0-alpha.8`.
- Rejected: `YY.MM` (no release calendar), a plain counter, calling the first release `1.0.0`.
- Roadmap: `docs/open/ROADMAP.md`, one line per feature, with its version. Still a draft. The program version is in the page since 2026-12-22.

## Decided on 2026-12-20 (lost passphrase, new versions, iPhone)

- **A lost passphrase is lost for good**, for a beneficiary as for the owner. By design. Example: Bob loses his paper.
  Nothing can give him back his access. Mary, if alive, removes him from the current vault and invites him again from
  the start, then sends the new file. Rejected: "replace the passphrase" of a beneficiary. Spec I-05, V-08.
- **A change reaches people only with a new file.** After a new entry, a changed password or a fixed bug, the owner
  redistributes the vault; a beneficiary who did not receive it stays on the previous version. By design. Spec A-09.
  This does not say how an owner gets a fixed page into an existing vault: see "Open decisions".
- **iPhone and iPad: settled for now.** The file says to use a computer (PC or Mac) or an Android phone. A vault
  received as an attachment is expected to open on a Mac; not tried yet.

## iPhone: findings of 2026-12-20

- **The problem.** A vault received by mail on an iPhone shows a blank page: the iOS file preview (Quick Look) applies
  the styles but runs no JavaScript, and "Open with" offers no application. Every screen of the page starts `hidden`,
  and the `<noscript>` message is not shown.
- **Workaround, tried with a fake vault: it works.** A shortcut of the Apple **Shortcuts** app opens the file in
  Safari. Idea from https://romaevt.com/blog/open-html-files-with-javascript-on-iphone-and-ipad/ . Saving a vault as
  its owner from an iPhone is not confirmed.
  1. Save the attachment: tap it, **Share**, **Save to Files**.
  2. Once, in **Shortcuts**, create a shortcut with these actions (names may vary with the iOS version):
     1. **Select File**.
     2. **Base64 Encode**, with **Line Breaks** set to **None**.
     3. **Text**: `data:text/html;base64,` followed by the variable **Base64 Encoded**, with no space.
     4. **Open URLs**, on that text.
  3. Run the shortcut and choose the vault file. Safari opens it.
- **Not for users (author).** Asking iPhone users to build this shortcut is a deal breaker. It stays a tool for the
  author.
- **Decided (author).** iPhone and iPad are not supported in V1: use a computer or an Android phone. Instead of a
  blank page, the file says so. Rejected for now: a hosted page (no server) and a native app. Spec C-03.
  Tried on an iPhone on 2026-12-20: the preview shows the message.

## Decided on 2026-12-20 (less to read, after the alpha session)

Example: Bob presses **Send my invitation code** and gets a screen of text that he does not read, with three buttons.

- "Check your copy": on a computer the cursor is in the field, for the owner and for a guest. Typing stays hidden.
- Lock screen hint: `No passphrase yet? Press "Send my invitation code"` instead of "See below". Inside the field on a computer,
  under it on a phone, where it would be cut off.
- The screen "Your invitation" is gone: the button leads to the 6 words, which have a **Back** button.
- Code screen, 3 lines: send this code; close but keep this file; when the owner calls, press "Prove my identity".
- The way back to the code is "Prove my identity", then **Show my invitation code**. "I already have my passphrase on
  paper" is gone, because step 1 draws a new passphrase. Known limit: nothing tells Bob that his code is there.
  Rejected: keeping the button on the passphrase screen.
- Coded and checked in headless Chrome (computer and 360 px). Not tried by hand yet. Tagged `v0.1.0-alpha.7`.

## Decided on 2026-12-20 (the list of entries)

Example: the owner has 200 passwords and no beneficiary yet. From 5 entries, the vault screen is a list, one line each,
5 rows in sight (`ENTRY_ROWS_IN_SIGHT`; 10 was tried first and filled the whole screen), with the chosen entry below. Same list for a
beneficiary. A new entry arrives closed, an edited one comes back open. Sorted by title. No automatic groups: the user guide will advise titles such as "CLASS - INSTANCE". Spec V-12.

## Decided on 2026-12-20 (the guest who comes back for the call)

Example: Bob sent his code. Mary calls. Bob opens the file, pastes his passphrase in the first field and reads "Wrong
passphrase": the testers did not find that they had to press **Start** further down.

- Lock screen: **Open the vault** first (opened many times), then **Confirm your identity with the owner** (used once):
  **Send my invitation code** (step 1) and **Prove my identity** (step 2).
- **Prove my identity** asks for the 6 words and shows the 4 control words, then what happens next: open the new vault,
  then delete this file (in this order, so that the file is still there if the words differ). The code screen no longer shows the control words,
  and keeps only the code and what to do next.
- "Wrong passphrase" also says to use **Prove my identity** if the new vault has not arrived. Second and last exception to
  "no hints", the same for everybody (changes the rule of 2026-12-16).
- Rejected: two buttons both called **Start**, an extra screen or button after the failure, the guest block first, and a
  first question "are you invited?". Replaces the lock screen and the code screen decided on 2026-12-17.

## Decided on 2026-12-18 (feedback from the hand tests of alpha.4)

Details and reasons for each item (F1 to F9): `docs/tests/20261218_test_alpha_v4.md`. Planned for `v0.1.0-alpha.5`.

- **Invitation code.** Example: Mary selects the code in a mail and takes a line break with it. The field drops what
  cannot be seen and shows the clean code; a word, a second code or a changed character is refused with the reason.
  A code that somebody already has is refused at once, with the name. Spec I-10. Rejected: an input mask, and refusing
  invisible characters.
- **Many entries.** Example: Mary has 200 entries and gives Riri all the bank ones: she types "bank", then "Tick all".
  Spec V-11 and F-46. Rejected for now: categories.
- **Beneficiaries.** From 5, the section is a folded list; "Rename" becomes "Edit", with the entries. Spec V-08, V-10.
- **Small items.** A "names are required" message goes away once the names are typed; on a computer the first name
  has the focus, and buttons are smaller. No change on a phone. The removal question no longer says "they" twice.
- **No new rule to send the file again after a removal.** The other people see the same entries.

## Decided on 2026-12-18 (remove and rename a beneficiary)

Example: Mary removes Bob, who is the only one to see 30 of the 40 entries. Paul and Anna stay.

- **Old files.** Bob still opens the file he has. The confirmation says so, lists the entries he can see and advises to
  change the passwords that matter. Nothing is forced (S-08). Rejected: saying nothing (Mary would believe that the
  access is gone).
- **Entries that nobody would see.** The confirmation lists them and offers to give them all to other beneficiaries,
  here Paul and Anna. Mary can tick nobody: the save stays refused until each entry has a reader (V-03). Rejected: a
  screen that lists each orphan entry with its own checkboxes (one more screen, long on a phone; to reconsider if real
  tests show that owners often split the entries), a table of entries and people (unreadable on a phone), and a default
  heir (a person would receive secrets that Mary did not decide to give at that moment).
- **When it takes effect.** Like an addition: the removal changes the opened vault, then Save writes the file.
- **Renaming.** Mary typed "Bbo": she corrects it, Bob keeps his 6 words and needs no new invitation.
- **Many beneficiaries.** From 5, the checkboxes of people become a dropdown where several can be ticked, with the
  ticked names in sight; from 11, it also has a search field (V-10). The open list shows 5 names, a scroll bar and
  the total, and is only built when opened. The warning above 10 does not change (V-09).
  Rejected: the native multiple list of the browser (hard on a phone, needs Ctrl+click on a PC).

## Decided on 2026-12-18 (whom to send the new file to)

Example: Mary removes Bob and gives the bank to Anna, then saves. Anna's file does not show the bank.

- After a save, the page names everyone whose view changed since the last file (an entry given, taken away, edited or
  deleted), apart from the people added since then. For them the message says that the file they have still opens,
  but shows the old content. A renaming alone does not count. Spec F-42.
- Known limit: the page compares with the file it opened or last saved. If Mary saves, sends nothing and locks the
  vault, the next save does not name these people again.
- Rejected: naming everybody after each save (the owner would stop reading the list), and naming only the people
  added (Anna would keep an old file without anybody knowing).

## Decided on 2026-12-18 (order and display of names)

Example: the list showed "Paul DURAND, Eve LAMBERT, Anna MARTIN", sorted by last name, and the order was not seen.

- Lists of people show "DURAND, Paul", as US directories do. Sentences, titles and the summary of a closed
  dropdown keep "Paul DURAND" (in the summary, two kinds of commas would mix). The last name stays in capitals.
- Sorted by last name then first name, with accents in their place: Évrard before Zola, which the order of the
  core did not do. The page sorts (`web/engine.js`). Spec V-08.
- Rejected: sorting by first name (splits families), and "Paul DURAND" with the last name in bold (too weak on a
  phone).

## Decided on 2026-12-17 (the guest's screens)

Written in `docs/open/add_beneficiary.md` ("Decisions"), with the slides `docs/assets/invitations.pptx`. Example: Bob sends his
code and closes the vault. Mary calls three weeks later. Bob reopens the vault, types his passphrase and finds the
same 4 control words, so no page needs to stay open. The aim of every change: less text, more guidance.

- Lock screen: two separate blocks ("I have my passphrase", then "I've been invited" with a **Start** button), a short
  hint in the field, the version at the bottom.
- "You have been invited" lists the passphrase (secret), the invitation code, the control words (not secret) and the
  vault that the owner sends. The return button is "I already have my passphrase on paper", not "saved".
- The code screen is one chronological list: send, close but keep the file, come back at the call, open the new vault
  and delete the first one. The 4 words are shown at the first visit too.
- The lock screen, the return button and the place of the control words changed on 2026-12-20, see above.
- Done 2026-12-17: the 5 screens are written in the interface, checked in headless Chrome on 360 px (first visit, return visit, wrong word, hint, no overflow, owner unlock). Left: settle the vocabulary (vault, file, page), see "Open decisions".

## Decided on 2026-12-17 (text only)

- **Entries hold plain text only.** Notes, procedures and every other field: no image, no link, no equation (LaTeX, MathJax), no diagram (Mermaid), no Markdown, no HTML. Example: a note with `<img src="x">` or `https://bank.example` shows exactly these characters, and the address cannot be clicked. The page already works this way (`textContent`, no rendering library, and a policy that forbids every network request). Written as spec F-47. Left: an automated test in headless Chrome that pastes such content in every field and checks that no `img`, `a`, `script` or `iframe` appears. Links stay out of V1, so the question of their security does not arise.

## Decided on 2026-12-17 (web address)

- **A badly formed web address warns, and does not block.** Example: Mary types "microsoft" in "Web address". A warning appears under the field and she can still add the entry. Well formed: optional `http://` or `https://`, a host with at least one dot, optional port and path, no space. Never checked online: the vault works offline. Spec F-48. Rejected: refusing the entry, and correcting the text for her.

## Decided on 2026-12-17 (phone)

- **No installable page, no icon made by the page.** "Add to phone" is greyed out in Edge on the S25: a page can only be
  installed when a website serves it, and a vault is a file opened from a mail or from Downloads. A hosted page would
  break the form factor (no server). Example: Bob puts an icon on the first vault in January, Mary sends a new vault in
  March, and the icon keeps opening January's vault without a word. So the page does nothing about it.
- **What works on Android today, for the guide** (author, Galaxy S25): "My Files", then Downloads, long press on the
  file, "More" (three dots), "Add to Home screen". The icon is named after the long file name, which the author could not
  change. "Add to favorites" in the same menu: its use is not known yet. The same warning applies to the icon: it
  opens that file, never the newest one.
- Idea kept for later: https://github.com/40tude/kinlight/issues/5

## Decided on 2026-12-17 (first vault of a guest)

- **The guest can delete the first vault.** Example: Bob keeps two files, the first one that Mary sent and the new one.
  A month later he opens the first one by mistake, types his 6 words and reads "Wrong passphrase", with no way to know
  why. Once the new vault opens, he can delete the first one: it holds nothing readable for him. This corrects the
  spec, which said that the guest has nothing to delete. The page cannot do it for him (a browser cannot delete a
  file) and the new vault does not know the name of the first one. Whether the page should say it is a question in
  `docs/open/add_beneficiary.md`.
- `docs/open/add_beneficiary.md` lists every step of an addition, for each person, to agree on the steps before simplifying
  them. It also proposes one vocabulary (a vault is the file; never "page" for it), not yet adopted.

## Decided on 2026-12-17 (alpha)

- **Alpha starts with `v0.1.0-alpha.1`.** For the first time, the whole story works: create, fill in, invite, open.
  What is left to check needs real devices and real people.
- **Who and how.** The author alone first (PC and old Galaxy), then a relative in the same room, then a relative
  on the phone. The steps of the first day are in `docs/tests/20261217_test_alpha_v3.md` (in French).
- **Fake data only.** The format is not frozen before `0.1.0`. Example: a vault filled today with real passwords
  might not open with a later version. Real data waits for `0.1.0` (decided on 2026-12-21; it was `1.0.0`).
- **Beta, for people whom nobody helps, starts when:** the three tests above succeed without help; renaming and
  removing a beneficiary and tickable procedures are done (replacing a lost passphrase was dropped on 2026-12-20); Firefox and Safari on
  macOS are tested; the user guide exists (https://github.com/40tude/kinlight/issues/3); the format is ready to
  be frozen.

## Decided on 2026-12-17 (no copy button for the passphrase)

- **No "Copy" button next to a drawn passphrase.** Example: Mary clicks Copy, then "I have written it down" without
  writing anything, and pastes the words into the check field. The check passes, she closes the page, and her
  passphrase only lives in a clipboard that will be overwritten tomorrow: her vault is lost. The clipboard
  history (Windows Win+V, phone keyboards, cloud sync) can also keep the 6 words in clear. The check step exists to
  prove that the words were copied by hand. Rejected: a button with pasting blocked in the check field (the words
  still go through the clipboard, and people who retype from a password manager are in the way), and a button for
  the owner only (same risk, two behaviors to explain). The invitation code keeps its "Copy the code" button: it is
  not a secret.

## Decided on 2026-12-16 (invitation screens)

Written on 2026-12-17. Example: Mary is the owner, Bob is the guest. The reasons for the last three, with
examples, are in `docs/DEVELOPERS.md`, "Choices made in the invitation screens".

- **What travels.** Bob sends Mary a code. Mary sends Bob a new file, never a code: the entries are
  in the file, and the first file holds nothing for him. He opens the new file with his own 6 words.
- **Two choices on the lock screen.** "I have my passphrase" (the current field) and "I've been invited"
  (see "Coming back" for the wording). Reason: a guest who types the 6 words in
  the first file gets "Wrong passphrase", because only the next file knows them.
- **Sending the code.** One button copies the code, and the page says what to do next: paste it in a
  message to the owner, then wait for a call. Key `invite.copy_code` ("Copy the code"), which replaces
  `invite.send_to_owner`. Rejected: a button that opens an email. The page cannot know which mail the
  person uses: someone on Gmail in the browser would see Outlook open.
- **Closing the page too early.** Bob copies the code and closes the page, then Mary calls to compare
  the control words, which were on that page. He opens the file again, types his 6 words, and finds the
  same code and the same control words: they are always computed the same way. Rejected: writing the
  control words down, because they could be confused with the 6 words, and sending them with the code,
  because whoever replaces the code would replace them too.
  Limit: if he types a wrong word that is also in the word list, the page cannot know it and shows another
  code and other control words. When the words differ on the phone, first check the 6 words on his paper.
- **Side by side on one computer.** No special screen: the code is copied from one tab to the other, and
  the page of the owner says that comparing the control words is not needed when the guest is there. The
  guest still writes down the 6 words without showing them.
- **Coming back.** "I've been invited" then asks: "Draw my passphrase", or "I already wrote down my
  passphrase", which shows the same code again. Rejected: a third choice on the lock screen (more to read for
  everyone, also on the day the vault is needed), and a link after "Wrong passphrase" (Bob would first
  go through an error, and it widens the exception to S-10).
- **Entries that nobody sees.** When Mary ticks only some entries for Bob, the form lists the entries that no
  beneficiary would see and says that each needs one before the save. She can still add Bob, then Paul.
  Rule V-03 does not change. Rejected: refusing to add Bob, and saying nothing before the save.
- **Add, then save.** "Add this beneficiary" changes the opened vault only, like an entry. Save writes one file
  with every change, then says to send it to the people added since the last file. Rejected: one button that
  adds and saves (two guests would give two files, and pending changes would leave without being asked for).
- **Updates, for the guide and not for the page.** The owner first lists every account, then sends a new
  file about once a year and after each important change (bank, phone, email). The beneficiary keeps the
  messages received and opens the most recent file when the day comes. No automatic reminder in V1.

## Decided on 2026-12-16 (save)

The reasons, with examples, are in `docs/DEVELOPERS.md`: "Why a version is not always the real time" and
"Why the page reopens the last saved vault".

- **Late clock.** The highest version must always be the newest file, even when a device believes it is
  2024. The new version is the time of the device or, when this is not later than the opened or last
  saved file, the version of that file plus one second. If the device is more than one minute behind, the
  page says so and asks to check its date. Rejected: saying nothing (the owner would not know), and
  refusing to save (one save on a device set to 2031 would block the vault until 2031).
- **Lock after a save.** The same page then opens the last saved vault, not the one of its file.
  Otherwise the owner would see the old content, and the next save would write it as the newest file.
  Rejected: asking to open the new file instead, too hard on a phone.
- Known limits: a page that is reloaded shows the vault of its own file again; the same old file opened
  twice on a device with a late clock can give two files with the same version.

## Decided on 2026-12-16 (wrong passphrase)

- After "Wrong passphrase.", the page advises to check that there is no space before or after the
  passphrase, which copy and paste or a phone keyboard can add. The text is always the same, whatever
  was typed, and the input is not trimmed: a space stays an error. This relaxes spec S-10; nothing
  else about the expected form may be revealed. Spec S-10 updated.

## Decided on 2026-12-16 (creation screen)

- The page says "save", never "download", when it writes a vault file: nothing comes from the web.
  "Downloads" is only the name of the folder.
- Changing the name during the creation keeps the same passphrase: it does not depend on the name, and
  the person may already have written it down.
- The page that creates a vault is `kinlight_creator.html`. A vault is saved as
  `kinlight_vault_Pierre_DURAND_20261216_112543.html`: first and last name of the owner, then the UTC
  version, so that a person who receives several vaults can tell them apart. Accents are removed, spaces
  and signs become `_`. Git ignores `kinlight_vault_*`.
- Accepted consequence: whoever sees the file knows whose vault it is. No name is readable inside the
  file, and renaming the file changes nothing else.
- The name of the owner cannot be changed once the vault is created. Accepted limit: the creation screen
  shows the name and lets the person correct it before the vault is created. After that, the only way is
  to create another vault.
- The last screen names the file to keep and the file that can be deleted.
- Spec updated (S-10, F-42, F-43, A-04, S-07, S-12, labels).
- `docs/SPECIFICATION.md` is the only version of the spec from now on. The claude.ai project reads
  it too; there is no other copy to keep in sync.

## Decided on 2026-12-16 (language)

- Every message and user interface is in US English from now on, instead of French. What was
  written before is tracked in https://github.com/40tude/kinlight/issues/1.
- The `web/` UI is ready for other languages from the start: all its texts are in one file, none is
  written directly in the pages. Only US English is provided for now. The CLI stays in US English.
- The English word for *fiche* in every interface is "Entry", plural "Entries". Since 2026-12-18 the code and the file format say `entry` too.
- The en-US labels and string keys of spec section 2, table "Libellés d'interface cités dans ce
  document", are validated.
- The saved file is named `kinlight_YYYYMMDD_HHMMSS.html` (git-ignored). Replaced on the same day, see
  "creation screen".

## Decided on 2026-12-16 (V1 core)

- Slots use HPKE (RFC 9180), crate `hpke`: standard construction over X25519 and AES-256-GCM.
- Everyone, owner included, has an X25519 key pair derived from the passphrase. The owner slot
  keeps only the public keys of the beneficiaries.
- Passphrases are imposed on everyone, owner included, as on a Ledger: 6 words drawn at random from
  the English BIP-39 list (66 bits), uppercase, separated by hyphens. The core refuses any other
  form when giving access. When opening, only letter case is forgiven, never a space.
- Entry and slot sizes are rounded up to 1 KiB.
- Control words come from the same English BIP-39 list. The UI must not let people confuse the 4
  control words (not a secret, open nothing) with the 6 words of the passphrase (secret).
- Argon2id stays at 64 MiB and 3 passes, as in V0. Final: changing it later would mean inviting
  every beneficiary again. Confirmed after measuring the opening time in the browser (spec S-01),
  median: 0.12 s on a PC, 0.10 s on a Galaxy S25, 1.24 s on an old Galaxy with 4 GB of memory. A
  build with WebAssembly SIMD is slower on all three, so it is not used.
- A damaged entry blocks nobody: the other entries are shown, and the UI must warn clearly and
  suggest another copy (`damaged_count`). The owner cannot save until they accept the loss
  (`OwnerVault::accept_loss`). Documented in `docs/FORMAT-v1.md` section 4 and spec S-14.
- Replaced, see "invitation screens". The invitation button is a string key, `invite.send_to_owner` ("Send to owner"), with no name in
  it because no name is readable in the file.
- Spec updated for V1: section 7 (algorithms, quantum limits) and section 4.10 (invitation).

## Backlog

- For the user guide (author, 2026-12-18): insist that, given what the tool is, about 5 beneficiaries is the number to
  aim for.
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
