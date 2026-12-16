# Kinlight — Status

Single source of truth for progress. Read it at the start of every work session,
update it (and commit) at the end. Keep it short: move old details to the log.

**Last update:** 2026-12-16
**Current phase:** V1 in progress: Rust core done, no CLI decoder, WASM or UI yet.

## Done

- Spec (French): `docs/cahier_des_charges.md`.
- V(-1): StatiCrypt single-file test passed (email, phone, USB). Tag `proto-v-1`.
- V0: JS multi-view mockup (one file, per-person views, Argon2id + AES-GCM) passed the
  go/no-go (email, Chrome mobile < 1 s, USB Linux, OneDrive, independent decoder). Tag `proto-v0`.
- Public repo https://github.com/40tude/kinlight with Cargo workspace skeleton.
- `CLAUDE.md` + this file.
- V1 format `kinlight-v1`, documented in `docs/FORMAT-v1.md`.
- `kinlight-core`: key derivation, fiche encryption, one slot per person, JSON container,
  owner edits, passphrase generator, invitation code and 4 control words. 52 tests, clippy clean.
- `docs/DEVELOPERS.md`: guide for a developer new to the project.
- `test-vectors/v1`: sample vault, expected content, and a Node.js decoder that shares no code
  with the Rust crates.

## In progress

- Nothing.

## Next (V1)

1. `kinlight-cli`: decode a vault from its HTML or JSON file, tested on the test vectors.
2. `kinlight-wasm`: bindings. Needs `getrandom` with the `wasm_js` feature (checked: the core
   compiles for wasm32 this way).
3. Measure the opening time in the browser on an entry-level phone.
4. `web/` UI + `xtask` producing one self-contained HTML, including the invitation screens.
5. Real-user tests: invitation with spouse (in person) and a remote person (by phone).

## Decided on 2026-12-16 (V1 core)

- Slots use HPKE (RFC 9180), crate `hpke`: standard construction over X25519 and AES-256-GCM.
- Everyone, owner included, has an X25519 key pair derived from the passphrase. The owner slot
  keeps only the public keys of the beneficiaries.
- Passphrases are imposed on everyone, owner included, as on a Ledger: 6 words drawn at random from
  the English BIP-39 list (66 bits), uppercase, separated by hyphens. The core refuses any other
  form when giving access. When opening, only letter case is forgiven, never a space.
- Fiche and slot sizes are rounded up to 1 KiB.
- Control words come from the same English BIP-39 list. The UI must not let people confuse the 4
  control words (not a secret, open nothing) with the 6 words of the passphrase (secret).
- Argon2id stays at 64 MiB and 3 passes, as in V0. Final: changing it later would mean inviting
  every beneficiary again.
- A damaged fiche blocks nobody: the other fiches are shown, and the UI must warn clearly and
  suggest another copy (`damaged_count`). The owner cannot save until they accept the loss
  (`OwnerVault::accept_loss`). Documented in `docs/FORMAT-v1.md` section 4 and spec S-14.
- The invitation button reads "Envoyer au titulaire": no name is readable in the file.
- Spec updated for V1: section 7 (algorithms, quantum limits) and section 4.10 (invitation). To copy
  into the living spec on claude.ai, of which `docs/cahier_des_charges.md` is an export.

## Backlog

- "Visible par": dropdown multi-select with search (scales to ~50 beneficiaries).
- Rename button "Enregistrer (télécharger)" -> "Enregistrer".
- Test on Firefox (desktop + mobile).

## Open decisions

- None.

## Log

- 2026-12-16 — Developer guide started.
- 2026-12-16 — Passphrases generated and imposed on everyone (6 words, English BIP-39). Damaged fiches block nobody; spec section 7 rewritten for V1.
- 2026-12-16 — `kinlight-core` written and tested, format documented, test vectors cross-checked
  by an independent decoder.
- 2026-12-16 — Repo public, tags `proto-v-1`, `proto-v0`. V1 = Rust -> WASM core decided.
  Coding moves to Claude Code in VS Code; decisions stay in the claude.ai project. Added CLAUDE.md + STATUS.md.
