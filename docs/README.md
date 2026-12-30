# Documentation map

## Reference: at the root of `docs/`

True today, kept up to date. Code and other files link to them, so they never move.

| Document | Read it to |
|---|---|
| [STATUS.md](STATUS.md) | Know what is done, decided and next. Single source of truth |
| [PRINCIPLES.md](PRINCIPLES.md) | Judge a new idea |
| [WHY_TRUST.md](WHY_TRUST.md) | Explain to somebody why they can trust Kinlight |
| [DEVELOPERS.md](DEVELOPERS.md) | Get started as a developer |
| [ASSISTANTS.md](ASSISTANTS.md) | Understand the online assistants, or write one |
| [FORMAT-v1.md](FORMAT-v1.md) | Understand every byte of the vault file |
| [LOCALIZATION.md](LOCALIZATION.md) | Add, correct or review a language |
| [SPECIFICATION.md](SPECIFICATION.md) | Know what the product must do |

## Everything else: one folder per role

| Folder | Holds | Example |
|---|---|---|
| `open/` | Anything being worked on: questions, proposals, drafts, texts for outsiders | `ideas.md`, `beta_readiness.md`, `TEMPLATE.md` |
| `tests/` | Test plans and their results | `20261217_test_alpha_v3.md` |
| `archive/` | Settled or abandoned topics, kept for history | |
| `assets/` | Images, slides, any non-text file, and the scripts that export or extract them | `invitations.pptx` |

## Rules

1. A new document starts in `open/` (copy [open/TEMPLATE.md](open/TEMPLATE.md)) or, for a test plan or its results, in `tests/`. Never at the root.
2. Every document outside the reference ones starts with its title, then a `Status:` line (`open`, `decided` or `abandoned`), then a `## History` list with the newest date first.
3. When a topic is settled, the decision goes into `STATUS.md` (section "Decided on <date>"), the document gets `Status: decided`, and it moves to `archive/` with `git mv`. At each tag, the "Decided on" sections of `STATUS.md` move to [archive/decisions_from_status.md](archive/decisions_from_status.md), and one line each stays. Also at each tag, `STATUS.md` is trimmed: its "Decisions" table keeps the 20 newest lines (the full text of the others is already in `decisions_from_status.md`), and its log keeps the 10 newest entries, the older ones moving to the top of the list in [archive/log_from_status.md](archive/log_from_status.md). Example: the product name was chosen, so `product_naming.md` went to `archive/`.
4. A document that becomes permanent truth (for example a stable guide) is promoted to the root, and this table is updated.
5. Binary files go in `assets/` and are linked from the text. Never put them next to a document.
6. Links between documents use the full path from the repository root, such as `docs/open/add_beneficiary.md`.
7. File names: lowercase with underscores, English. No date in the name, the history carries dates, except in `tests/`: there each file starts with the test day as `YYYYMMDD_` (example `20261217_test_alpha_v3.md`), so the folder sorts by date. The reference files keep their current names.
8. Write in US English. New documents are never written in French. `product_naming.md` and `20261217_test_alpha_v3.md` still have French parts, to translate.
