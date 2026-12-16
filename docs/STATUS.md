# Kinlight — Status

Single source of truth for progress. Read it at the start of every work session,
update it (and commit) at the end. Keep it short: move old details to the log.

**Last update:** 2026-12-16
**Current phase:** V1 preparation — organizing the repo, V1 not started.

## Done

- Spec (French): `docs/cahier_des_charges.md`.
- V(-1): StatiCrypt single-file test passed (email, phone, USB). Tag `proto-v-1`.
- V0: JS multi-view mockup (one file, per-person views, Argon2id + AES-GCM) passed the
  go/no-go (email, Chrome mobile < 1 s, USB Linux, OneDrive, independent decoder). Tag `proto-v0`.
- Invitation procedure (X25519 code + 4 control words) designed and accepted on paper.
- Public repo https://github.com/40tude/kinlight with Cargo workspace skeleton.
- `CLAUDE.md` + this file.

## In progress

- Nothing.

## Next (V1)

1. Write `docs/FORMAT.md` for `kinlight-v1` (derived from `prototypes/v0/FORMAT.md`, plus invitation).
2. `kinlight-core`: Argon2id + AES-256-GCM, slots, per-fiche keys; round-trip tests + test vectors.
3. `kinlight-cli`: independent decoder on the test vectors.
4. `kinlight-wasm` + `web/` UI + `xtask` producing one self-contained HTML.
5. Invitation flow (X25519) in core, then UI.
6. Real-user tests: invitation with spouse (in person) and a remote person (by phone).

## Backlog

- Passphrase generator (words).
- "Visible par": dropdown multi-select with search (scales to ~50 beneficiaries).
- Rename button "Enregistrer (télécharger)" -> "Enregistrer".
- Test on Firefox (desktop + mobile).

## Open decisions

- None blocking V1 start.

## Log

- 2026-12-16 — Repo public, tags `proto-v-1`, `proto-v0`. V1 = Rust -> WASM core decided.
  Coding moves to Claude Code in VS Code; decisions stay in the claude.ai project. Added CLAUDE.md + STATUS.md.
