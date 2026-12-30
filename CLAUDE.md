# CLAUDE.md: Kinlight

Kinlight is a digital legacy vault: an owner stores passwords and step-by-step procedures
that loved ones will need if something serious happens. Everything lives in **one
self-contained encrypted HTML file** that opens offline, in any browser, for decades.

## Session protocol (mandatory)

1. **At session start**: read `docs/STATUS.md` (where the project stands) before doing anything.
2. **At session end** (or after any milestone): update `docs/STATUS.md` (phase, done, in progress,
   next, open decisions, one dated log line) and commit it with the work.
3. This repository is the only reference for every document (spec, status, guides, format). Product
   decisions are made in a separate planning space (claude.ai project) that reads these files from
   the public GitHub repo and keeps no copy of its own. If a task needs a product decision not
   recorded here or in the spec, ask the user and record the answer in `docs/STATUS.md`
   in a "Decided on" section ("Open decisions" keeps the questions still open). Do not invent one. Past decisions are in
   `docs/archive/decisions_from_status.md`: check it before asking.

## Key references

- `docs/README.md`: map of `docs/`. Filing rule: reference docs (PRINCIPLES, WHY_TRUST, STATUS, DEVELOPERS, ASSISTANTS, FORMAT-v1, spec) stay at the root of `docs/`. Every new document starts in `docs/open/` (copy `docs/open/TEMPLATE.md`, `Status:` line `open`, `decided` or `abandoned`) or in `docs/tests/`; when settled, record the decision in `STATUS.md` and `git mv` it to `docs/archive/`. Binaries go in `docs/assets/`. Write new docs in US English.
- `docs/PRINCIPLES.md`: the seven guiding principles; judge a new idea against them.
- `docs/DEVELOPERS.md`: guide for a developer new to the project; keep it true when the code moves.
- `docs/ASSISTANTS.md`: guide to the online assistants (onboarding, writing one); keep it true when they move.
- `docs/SPECIFICATION.md`: full specification, the only version: edit it here. Sections 4.9 (views) and
  4.10 (invitation procedure) are the most relevant for V1.
- `docs/FORMAT-v1.md`: the V1 format `kinlight-v1`.
- `prototypes/v0/`: frozen JS mockup and its format `kinlight-v0`: read it, do not extend it.

## Decisions already made (do not revisit without the user)

**Form factor**
- One self-contained HTML file = app + encrypted data. No server, no hosting, no account,
  no native app. Copies are spread via email, USB, cloud, notary.
- Must stay readable without our code: open, documented format; an independent decoder must exist.

**Crypto**
- Argon2id (KDF) + AES-256-GCM. Standard, audited libraries only. No homemade crypto.
- Envelope encryption: one random key per entry; one **slot** per person (owner + each
  beneficiary) wraps the keys that person may read. Same file, different views.
- Wrong passphrase gives **no hints** (no "close", no per-slot info). The page always adds the same
  two pieces of advice, whatever was typed: check that there is no space before or after the
  passphrase (decided on 2026-12-16), and, if the owner has not sent the new file yet, use "Prove
  my identity" (decided on 2026-12-20). The input is never trimmed. Reveal nothing else about the
  expected form. Exception (decided on 2026-12-22): the screen that updates a vault has no "Prove
  my identity" button, so its message gives the first advice only.
- Passphrases are imposed on everyone, owner included: 6 random words from the English BIP-39
  list, uppercase, separated by hyphens. Never chosen by the person.
- Owner passphrase lost = everything lost (like a hardware wallet seed). State it in the UI.

**People and views**
- Owner edits; beneficiaries read only: no ticked steps, no private notes (decided on 2026-12-23).
- Beneficiary requires a last name and a first name. Cap `MAX_BENEFICIARIES = 999`; warn above 10.
- A new beneficiary sees nothing by default; the owner ticks what each person sees.
- Edit and delete beneficiaries are supported. A lost passphrase is lost for good (owner or beneficiary): the
  owner removes the person and invites them again.

**Invitation (V1)**
- The page draws the beneficiary's passphrase on their own device; the owner never knows it.
- Remote flow: beneficiary opens the file, clicks `invite.send_code` ("Send my invitation code"),
  gets a generated passphrase, gets an **invitation code** = X25519 public key derived from that
  passphrase via Argon2id. The page copies the code (`invite.copy_code`, "Copy the code") and
  the beneficiary sends it in clear, with the tool of their choice;
  both sides confirm **4 control words** (`invite.control_words`, "Control words") by phone: the
  beneficiary gets them with `invite.prove` ("Prove my identity").
  The owner adds the person and sends a new file. File and passphrase never travel on the
  same channel. Hide all crypto words in the UI: say "Invitation code" and "Control words".
- The UI must never let people confuse the 4 control words (not secret, read aloud, open nothing)
  with the 6 passphrase words (secret, never read aloud or sent): different titles, instructions
  and visual style (spec I-09).

**V1 architecture**
- `crates/kinlight-core`: pure Rust, no I/O: format `kinlight-v1`, crypto, invitation.
  RustCrypto crates (`argon2`, `aes-gcm`) + `hpke` (over X25519).
- `crates/kinlight-wasm`: wasm-bindgen wrapper used by the browser UI.
- `crates/kinlight-cli`: native independent decoder built from the same core.
- `test-vectors/v1/js` and `test-vectors/v1/rust`: decoders that share no code with the core, written from the format.
- `web/`: UI in plain HTML/CSS/JS (no framework). `xtask` inlines the WASM (base64) and
  the vault into **one** HTML file.
- Versioning: milestones are git tags (`proto-v-1`, `proto-v0`, then `v0.1.0-alpha.8`, `v0.1.0-beta.1`, `v0.1.0`…, see
  `docs/DEVELOPERS.md`, "Versioning"). The format id
  is stored in every vault. Vault content version = timestamp `YYYYMMDD_HHMMSS`.

## Vocabulary

| Term (code) | UI (en-US) | Meaning |
|---|---|---|
| owner | Owner | person who builds the vault |
| beneficiary | Beneficiary | person who may read part of it |
| vault | Vault | the HTML file |
| entry | Entry (plural: Entries) | one element (URL, id, password, notes, optional procedure) |
| procedure | Procedure | steps written by the owner in an entry, one per line |
| passphrase | Passphrase | secret that **opens the vault** |
| password | Password | secret **stored inside an entry** |
| invitation code | Invitation code | code a future beneficiary sends to the owner; not a secret |
| control words | Control words | 4 words read aloud to check the invitation code; not a secret |
| view | View | what one person sees when opening the vault |
| copy | Copy | one copy of the vault file, given to a beneficiary or a third party |
| template | Template | entry model for a given service (later) |

Never mix "passphrase" and "password" in UI text.

UI text: "vault" for what is done inside Kinlight (create, open, lock, save), "file" for what is done
outside it (keep, send, delete, find, its name). Never "page" (decided on 2026-12-22).

## Conventions

- Every message and every user interface (web, CLI, errors) is in US English. French screens are added in
  `0.1.0` (F-44). French still quoted in the spec is history.
- Web UI strings are looked up by dotted keys (`area.name`, e.g. `unlock.wrong_passphrase`); the real
  text lives only in the strings files, one per language (`docs/LOCALIZATION.md`). Whoever changes an English
  text changes the French one in the same commit: the build fails otherwise.
- Code comments, identifiers, commit messages and docs for developers in US English.
- Commit titles: conventional commits, short (`feat: …`, `fix: …`, `chore: …`, `docs: …`, `ci: …`).
- Platform: Windows 11, PowerShell 7 (give PowerShell commands, not bash). Repo lives in OneDrive.
- Build output must stay **outside OneDrive**: `.cargo/config.toml` (git-ignored, see
  `.cargo/config.toml.example`) sets `target-dir`. `-C target-cpu=native` is scoped to
  `x86_64-pc-windows-msvc` only, never for wasm32 or binaries shipped to others.

## Safety rules (public repo)

- **Never commit a real vault.** `kinlight_vault_*`, `kinlight_2*.html`, `coffre_2*.html` (V0) and
  `*.kinlight.html` are git-ignored; keep it so.
- Fake data only, in samples, tests and docs. GitGuardian excludes `prototypes/` and `test-vectors/` only.
- Never print, log or persist passphrases or decrypted content (including in tests' output). Exception (decided on
  2026-12-22): tests may show the titles and texts of the sample data, public in this repository. Never a passphrase.

## Commands

Before each commit, `fmt`, `clippy`, `test` and `js/decode.mjs` must succeed. The CI runs them too.

```powershell
cargo build --workspace
cargo fmt --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
node test-vectors/v1/js/decode.mjs                             # independent decoder, Node.js
cd test-vectors/v1/rust; cargo run; cd ../../..                # independent decoder, Rust
cargo run -p kinlight-cli -- test-vectors/v1/family.vault.json
cargo run -p xtask -- dist test-vectors/v1/family.vault.json   # one HTML file, path printed
cargo run -p xtask -- dist                                     # kinlight_creator.html, creates a vault
```
