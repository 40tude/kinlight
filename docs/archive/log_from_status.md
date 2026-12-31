# Log

Status: decided

## History

- 2026-12-29: added the checks formerly listed under "In progress", at the end.
- 2026-12-29: created from the log of `docs/STATUS.md`.

## Entries

Newest first. The 10 newest are in `docs/STATUS.md`.

- 2026-12-29: French guide: "digital legacy vault" is now "coffre d'héritage numérique".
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
- 2026-12-23: Past decisions moved to `docs/archive/decisions_from_status.md`, one line each kept here.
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

## Checks of the page, moved from "In progress"

Text unchanged, written between 2026-12-16 and 2026-12-20.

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
