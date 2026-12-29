# What is left before the beta

Status: open

## History

* 2026-12-26 : CSV import (F-45) belongs to `0.1.0`, see `docs/STATUS.md`.
* 2026-12-26 : Safari on macOS no longer blocks the beta, see `docs/STATUS.md`.
* 2026-12-26 : Checklist of the format: unknown fields are settled, a later field is not a blocker.
* 2026-12-23 : "Save the file again" coded, see `docs/STATUS.md`.
* 2026-12-23 : Decision 4 closed: no ticking of the steps and no private note of a beneficiary (F-21, F-30, F-31).
* 2026-12-22 : Decision 2 closed: see `docs/archive/update_vault.md`.
* 2026-12-22 : E-05 closed: no "Copy" button next to a password. Decision 6 (version and notice in the page) closed, see
  `docs/STATUS.md`, "under the first screen"; the download from a release is still open.
* 2026-12-21 : Version names decided: `1.0.0` became `0.1.0` everywhere; real data and the freeze of the format come with `0.1.0`.
* 2026-12-20 : Feedback of the author: a lost passphrase is not recoverable, changes reach people only with a new
  file, iPhone is settled. Decision 3 closed.
* 2026-12-20 : Initial document: full review of the spec, the code, the test notes and the open issues.

## Question

What must be built and tested before Kinlight goes to people whom nobody helps? The decisions are listed in
section F and are meant to be taken one at a time.

State reviewed: commit `bb2298b`, four commits after tag `v0.1.0-alpha.7`, clean tree. On 2026-12-20,
`cargo test --workspace` (86 tests), `cargo clippy` and `node test-vectors/v1/decode.mjs` pass. The page was
reviewed by reading its code, not by running it.

## Summary

* The main story works: create, fill in, invite, open, edit, rename, remove, save. This matches "alpha++".
* The lists asked for people and entries are done.
* Of the four known gaps, rename and remove are done. Replacing a lost passphrase was dropped (by design); tickable procedures are not planned (2026-12-23).
* Gaps that `STATUS.md` does not mention: no way for an owner to move a vault to a newer page, the owner cannot change their
  passphrase, the page shows no application version and no "test version" warning, nothing is published to
  download, and many "M" requirements of the spec are absent without a recorded decision.
* The tests with people were run on `alpha.3`. The guest screens changed after that.

## A. Requirements, checked in the code

**Done**, **Partial**, **Absent**. "Priority" is the letter of the spec, where M means "essential in v0".

### Entries, procedures, notes (4.1 to 4.7)

| Id | Pri. | State | Evidence or what is missing |
|---|---|---|---|
| 4.1 | M | Partial | One entry type with the six V0 fields. No "online account" fields (2FA, recovery codes, recovery email, wish). No other type (S, C). `entry.rs` |
| K-01, K-02 | S | Absent | No criticality field, no coverage table |
| F-01 to F-05 | S | Absent | No template |
| F-10, F-11 | M | Absent | No dependency field, no cycle warning |
| F-12 | C | Absent | |
| F-20 | M | Partial | Numbered list of steps. A step cannot cite an entry. `stepList` in `app.js` |
| F-21 | M | Not planned | Decided on 2026-12-23 |
| F-22 | M | Absent | No "start here". Entries are sorted by title |
| F-23, F-24 | S, C | Absent | |
| F-30, F-31 | M | Not planned | Decided on 2026-12-23 |
| F-32 | M | Done | Views, see V |
| F-40, F-41 | M | Done | Add, edit, delete with a question |
| F-42 | M | Done | File name, unsaved banner, warning before loss, names of people to send to |
| F-43 | M | Done | Creation screen |
| F-44 | M | Done | All page texts in `strings.en-US.json`; the build fails on a missing or unused key |
| F-45 | C | Absent | |
| F-46 | S | Partial | Search on titles only. No full text, no filters |
| F-47 | M | Done | Only `textContent`, no `innerHTML`. No automated test |
| F-48 | M | Done | Warning, never blocking |
| W-01 to W-06 | C | Absent | Declared "not in v0" |

### Views and invitation (4.9, 4.10)

| Id | Pri. | State | Evidence or what is missing |
|---|---|---|---|
| V-01 to V-06 | M | Done | Core and page |
| V-07 | S | Absent in V1 | No table, no count per person, no "view as". `view_as` exists in the core and in the WASM bindings, the page does not offer it |
| V-08 | M | Done | Add, edit, remove, sort and duplicates. No change of passphrase for a beneficiary, by design |
| V-09 to V-12 | M | Done | Limit 999 and warning, dropdown, entry lists |
| I-01 to I-04 | M | Done | |
| I-05 | M | Done | By design: lost for good. The owner removes the person and invites them again. `replace_code` in the core and the bindings is now unused |
| I-06, I-09, I-10 | M | Done | |
| I-07 | C | Absent | |
| I-08 | M | Partial | Tried with people on `alpha.3` (confirmed by the author). No time, mistakes or blockages written down |

### Phone and 2FA (section 5), security, longevity, ergonomics

| Id | Pri. | State | Evidence or what is missing |
|---|---|---|---|
| B-01 to B-04 | M | Absent | No "Device" entry, no 2FA fields, no alert, no standard procedure |
| S-01 to S-07 | M | Done | Argon2id 64 MiB, AES-256-GCM, HPKE, imposed passphrase, new keys and order at each save, no network |
| S-08 to S-10 | M | Done | Removal warning, zero knowledge by design (no external audit), single error message |
| S-11 | M | **Partial** | The owner passphrase opens and edits. **It cannot be changed in the page.** `change_passphrase` exists in the core and the bindings only |
| S-12 to S-14 | S, M | Done | Damaged entries handled |
| A-01 to A-05, A-07, A-08 | M | Done | One file, automatic version |
| A-06 | C | Absent | No printout |
| L-01, L-02, L-05 | M | Done | Format documented, independent decoder passes |
| L-03, L-04 | S, C | Absent | |
| L-06 | M | Partial | Standard libraries pinned by `Cargo.lock`, but not copied into the repository with their licenses |
| E-01, E-03, E-04 | M | Done | E-04 still to check on more devices |
| E-02 | M | Absent | No "Where to start" page |
| E-05 | S | Done | Password hidden by default. No "Copy" button, by design (2026-12-22) |
| E-06 | S | Absent | No welcome message |
| C-01, C-02 | M | Done | |
| C-03 | M | Partial | Chrome and Edge tried, Firefox on Windows 11 on 2026-12-23. Safari on macOS not tried. No minimum version |
| C-04 | S | Done | MIT `LICENSE` in the repository |

## B. Beta criteria ("Decided on 2026-12-17 (alpha)")

| Criterion | State | Proposal |
|---|---|---|
| The three tests succeed without help | **Not met on the current screens.** Run on `alpha.3`; testers were stuck on the lock screen, which changed in `alpha.6` and `alpha.7` | Modify: run them again on the beta candidate and write the results |
| Rename and remove | Met | Keep |
| Replace a lost passphrase | Dropped on 2026-12-20 | Removed from `STATUS.md` |
| Tickable procedures | Dropped on 2026-12-23 | Removed from `STATUS.md` |
| Firefox and Safari on macOS | Firefox on a computer met (2026-12-23), Safari not | Safari is tested during the beta (decided on 2026-12-26) |
| User guide (#3) | Not met | Keep, after the vocabulary |
| Format ready to be frozen | Not met, and not defined | Modify: frozen at the release `0.1.0` (decided on 2026-12-21), see the checklist below |

Proposed additions:

1. The owner can move a vault to a newer page (decision 2).
2. The page shows its version and says "test version, use fake data only".
3. `kinlight_creator.html` can be downloaded from a GitHub release, and the release says where to report a problem.
4. The page has automated tests in the repository (#6).

"Format ready to be frozen" would mean:

* Every field needed by `0.1.0` is decided. A field for a later feature (criticality, "start here", 2FA) may be
  added after the freeze (confirmed on 2026-12-26).
* Decided what an older program does with a field it does not know. Done on 2026-12-22: it reads the vault and
  refuses to update one of a higher format revision.
* The sample data is in English and the sample vault is regenerated (#1). Done on 2026-12-22.
* The vocabulary used by the file format is settled.

## C. Features before the beta

Effort: **S** page only, or a binding that already exists. **M** page, engine and tests. **L** needs a design
decision first and touches several layers.

### Must have

| Feature | Scenario | Effort | Risk |
|---|---|---|---|
| Version and "test version" notice | Bob reports a bug. Nobody knows which page his file carries, and he has typed his real bank password | S | Low |
| Move a vault to a newer page (decision 2) | Mary created her vault with a page that has the "Edit" bug. The fix is out, her file keeps the bug for ever | M | Medium: a wrong import could make Mary believe she lost entries |
| Release to download | A tester asks "where do I get it?". Today only `cargo run -p xtask` builds it | S | Low |
| Vocabulary settled | The guide says "vault", the screen says "file" and "page" | S | Low. Blocks the guide |
| User guide (#3) | Bob receives an `.html` file by mail and nobody is there to explain | M | Medium: it goes out of date if screens still move |

### Should have

| Feature | Scenario | Effort | Risk |
|---|---|---|---|
| "Save the file again" after a save | On a phone, the download fails silently. The unsaved banner is already gone | S | Low. Coded on 2026-12-23 |

### After the beta

| Feature | Note |
|---|---|
| Change the owner passphrase (S-11) | Decision 5. No format change |
| "Start here" (E-02, F-22) | Workaround for the guide: an entry titled "0 - Start here" sorts first |
| Preview "as" a beneficiary (V-07) | The core is ready |
| Copy button for the control words (#4), diagram (#2), phone shortcut (#5) | #5 goes in the guide |
| Criticality, templates, dependencies, 2FA and devices, assistants, printout | Decide first whether any belongs to `0.1.0` (decision 1) |
| Automatic lock after idle time | Not in the spec. Today an open vault stays open |

## D. Tests before the beta

### Automated (#6)

| Test | Passes when |
|---|---|
| Create, invite, add, save, open as the guest | The saved file opens in the page, `kinlight-cli` and `decode.mjs` with the same entries |
| Thresholds: 4 and 5 entries, 4 and 5 beneficiaries, 10 and 11 | "Edit", "Remove", "Add" and search work on both sides of each threshold. The bug of 2026-12-20 was here |
| Rename and remove, with and without an heir | Save refused while an entry has no reader; a removed person cannot open the new file |
| Names after a save (F-42) | Exactly the people added or whose view changed |
| "Prove my identity" | Same 4 words as the owner sees |
| Wrong passphrase | The same message for every input |
| HTML in every field (F-47) | No `img`, `a`, `script` or `iframe` element appears |
| No network | No request at all during the whole story |
| Refused clipboard, no Web Worker, damaged vault, late clock | The documented message appears |
| CI on GitHub (new: there is none) | `fmt`, `clippy`, `test`, `decode.mjs`, page tests and a dependency audit pass on each push |

No passphrase appears in the output of any test.

### By hand (author)

| Device and browser | What | Passes when |
|---|---|---|
| PC: Chrome, Edge, Firefox | Full story, with a new vault from `dist` | No blocker, no unreadable screen |
| PC: Chrome with a password manager, a translator and a dark mode extension | Save, then compare the file with one saved without extensions | Nothing added by an extension is in the saved file. The page copies itself, so this is a real doubt |
| Mac: Safari and Chrome | Open, edit, save, open again | Same |
| Android S25: Chrome, Edge | Open from mail and from Downloads, save as owner from both | The new file is found and opens. A failed download is noticed |
| Old Galaxy (4 GB) | Latest screens | Opening under 3 seconds, no crash |
| Phone | Leave a changed vault in the background for 10 minutes | Note whether the changes survive |
| Large vault: 200 entries, 20 beneficiaries | Search, "Tick all", save, open | No freeze longer than 2 seconds |
| USB stick, OneDrive, mail through two providers | Send and open a vault | The attachment arrives and opens |
| Pending from alpha.5 | The unticked list in `docs/tests/20261218_test_alpha_v4.md` | Each line ticked |

### With real people

No help given. Write down the time, the mistakes and every question asked.

| Who | What | Passes when |
|---|---|---|
| Spouse or relative in the same room | Invitation on two devices | Done in under 15 minutes (spec, to be validated); the 6 words never read aloud |
| Elderly or non technical person by phone | Invitation, call with "Prove my identity", new file | They find "Prove my identity" alone and open the new file, not the first one |
| The same, one week later | Open the vault and give one password | Opens in under 15 minutes with their paper |
| Another person as owner | Create, 5 entries, one beneficiary, change, save, send | They send the new file, not the old one |
| Owner on the guide only | Same, from the download on | No question asked to the author |

## E. Proposed order of work

1. Decisions 1 and 2 (they change what the freeze means), then 4 to 7.
2. Automated page tests (#6) and CI, before new screens.
3. Version and notice, then move to a newer page.
4. Vocabulary, sample data (#1), then the screens stop moving.
5. Hand tests on devices and browsers, fixes, tag a beta candidate.
6. User guide (#3), release to download.
7. Tests with people on the candidate. Fix, repeat, then tag the beta.

## F. Decisions, one at a time

Each one is a proposal. Nothing here is decided.

### 1. Which "M" requirements belong to `0.1.0`?

Example: Mary reads the spec and expects a "Where to start" page. The page has none.

Proposed rule: `0.1.0` is what works today plus sections C "Must have" and "Should have". F-10, F-11,
F-22, E-02 and B-01 to B-04 are moved after `0.1.0` in the spec.

Rejected: building them all before the beta (months of screens before any feedback). Leaving the spec as it
is (nobody can say when `0.1.0` is complete).

### 2. How does a vault get a newer page?

Decided on 2026-12-20: a new file must be redistributed (spec A-09). Decided on 2026-12-22: how the owner gets the newer
page, see `docs/archive/update_vault.md`, which replaces the proposal below.

Example: Mary's vault was made with `alpha.6`. She wants the fix of "Edit" without typing 40 entries again.

Proposed rule: the new `kinlight_creator.html` has a second button. It reads the vault block of an old file,
never its code, and opens the normal lock screen. "Save" then writes the vault in the new page.

```text
+------------------------------------+
| Kinlight vault                     |
| This file does not contain a vault |
| [ Create my vault ]                |
| [ Update a vault I already have ]  |
+------------------------------------+
```

1. Mary downloads the new creator and opens it.
2. She presses "Update a vault I already have" and chooses her latest file.
3. She types her passphrase, checks her entries, presses "Save".
4. The page says which file replaces which and whom to send it to.

Rejected: an update from the network (the page forbids the network). A developer command (Mary cannot run it,
and `xtask dist` reads JSON only today). No update at all (every fix would mean a new vault and new invitations).

### 3. Lost beneficiary passphrase (decided on 2026-12-20)

Lost for good, by design. The owner removes the person and invites them again. Spec I-05.

### 4. Tickable procedures (decided on 2026-12-23)

Not planned, and no private note of a beneficiary either. See `docs/archive/decisions_from_status.md`, "a beneficiary writes nothing".

### 5. Owner passphrase change (S-11)

Example: a visitor saw the paper of Mary.

Proposed rule: after the beta, before `0.1.0`: draw, write, type back, save. The page says that older files
still open with the old passphrase. The guide says it meanwhile.

Rejected: dropping it from the spec (the only answer would be a new vault and new invitations).

### 6. What does a beta tester see and download?

Example: a friend of a friend finds Kinlight and fills it with real bank passwords.

Proposed rule: "Test version 0.1.0-beta.1. Use fake data only." under the lock screen and the creation screen,
and a GitHub release that holds the creator file and its checksum.

Rejected: a notice in the release text only (the file travels without it).

### 7. Vocabulary

Proposal already written in `docs/open/add_beneficiary.md`: one word, "vault", for the file. To validate before
the guide.

## Gaps between the documents and the code

| Where | Says | Reality |
|---|---|---|
| `tests/20261217_test_alpha_v3.md`, criteria | "Missing features are done" is ticked | Lost passphrase and tickable procedures are absent |
| Same file | The three steps succeed without help | Testers got stuck, and the screens changed afterwards |
| Same file | Title "Testing for alpha.4" | It is the alpha.1 to alpha.3 campaign |
| `tests/20261218_test_alpha_v4.md` | All alpha.5 hand tests unticked | `STATUS.md` records some as passed; the "Edit" bug shows that "Edit" with 5 entries had not been tried |
| `STATUS.md`, "In progress" | "Not tried yet: a relative, a remote person" | The log of the same day says `alpha.3` was tested with real people |
| `STATUS.md`, `alpha.7` | "Not tried by hand yet" | The log records hand tests for `alpha.6` only; to confirm for `alpha.7` |
| `STATUS.md`, "Open decisions" | Guest screen without "Type my passphrase again" | Replaced by "Prove my identity" on 2026-12-20 |
| `STATUS.md`, "Done" | 55 tests in the core | 59, plus doctests |
| Spec, "Next steps" and "V0 backlog" | `kinlight-wasm` next; measure, strings file, English word | All done |
| Spec S-11 | "Done in V0" | Not in the V1 page |
| Spec C-04 | License to choose | MIT |
| `README.md` | Specification in French | US English |
| `open/add_beneficiary.md` | Describes `alpha.1` | Its table is older than the current screens; candidate for `archive/` after decision 7 |
| Issue #1 | French interface text to switch | Only the sample data and the frozen prototypes remain |
