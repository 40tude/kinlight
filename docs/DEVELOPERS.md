# Kinlight developer guide

This guide is for a developer who discovers the project. It assumes that you can read basic Rust. It does not assume that you know cryptography.

## What Kinlight does

An owner writes down what their loved ones will need one day: accounts, passwords, step-by-step procedures. Everything is stored in one encrypted HTML file, the **vault**. Each person opens the same file with their own passphrase and sees only what the owner shared with them. There is no server and no account.

## What exists today

The engine is written and tested. There is no user interface yet, so you cannot create a vault in a browser with this version.

| Part | Role | State |
|---|---|---|
| `crates/kinlight-core` | File format, encryption, invitations | Working |
| `crates/kinlight-cli` | Command-line decoder | Placeholder, prints the format name |
| `crates/kinlight-wasm` | Bridge between the engine and the browser | Placeholder |
| `xtask` | Will build the single HTML file | Placeholder |
| `web` | Browser interface | Empty |
| `test-vectors` | Sample vault with fake data, and a Node.js decoder | Working |
| `prototypes` | Earlier mockups, frozen | Reference only |

`docs/STATUS.md` says what is done and what comes next. It is always more recent than this table.

## Get started

You need:

- Rust 1.88 or later, installed with [rustup](https://rustup.rs).
- Node.js 24.7 or later, only for the independent decoder.

The commands below are for PowerShell. They also work in other shells.

```powershell
git clone https://github.com/40tude/kinlight
cd kinlight
cargo test --workspace
```

If the repository is in a folder synced by OneDrive, first copy `.cargo/config.toml.example` to `.cargo/config.toml` and set `target-dir` to a folder outside OneDrive.

### See a vault open

The sample vault contains fake data. This command asks for a passphrase and prints what the person sees:

```powershell
node test-vectors/v1/decode.mjs test-vectors/v1/family.vault.json
```

| Passphrase | Who | Fiches |
|---|---|---|
| `CHERRY-MOUNTAIN-LAMP-VIOLIN-OCEAN-TIGER` | The owner | All 3 |
| `BICYCLE-CLOUD-TOAST-CASTLE-GIRAFFE-RIVER` | Pierre | 2 |
| `SAND-GUITAR-SNOW-FOREST-BANANA-WINDOW` | Paul | 2 |

Same file, three different views: this is the heart of the project.

## The words used in the code

| Word | Meaning |
|---|---|
| Vault | The encrypted file |
| Fiche | One element of the vault: an account, a device, a contract |
| Owner | The person who edits the vault |
| Beneficiary | A person who reads part of the vault |
| Passphrase | The 6 words that open the vault. Never called "password" |
| Password | A secret stored inside a fiche. It never opens the vault |
| Slot | The encrypted block that holds the keys of one person |
| Invitation code | What a future beneficiary sends to the owner. Not a secret |
| Control words | 4 words read by phone to check that the code was not replaced. Not a secret |

The interface is in French. The code, the comments and the developer documentation are in English.

## How a vault works

Picture a wall of small safes and a row of key boxes.

1. Each fiche is locked in its own safe, with its own random key.
2. Each person has one key box, the slot. It holds the keys of the fiches that this person may read.
3. A passphrase opens one key box only.

```text
passphrase --> key pair --> opens one slot --> fiche keys --> opens some fiches
```

When the owner saves, all the fiche keys are drawn again and all the slots are rebuilt.

### How a beneficiary is added

The owner must never know the passphrase of a beneficiary, yet must be able to fill their slot. Public-key encryption solves this: the passphrase gives a pair of keys, one secret and one public. The public key can only lock.

1. The beneficiary opens the file. The page draws a passphrase for them.
2. The page computes the invitation code, which contains the public key.
3. The beneficiary sends the code to the owner, by email for example.
4. Both compare the control words by phone.
5. The owner adds the person, chooses the fiches they see, saves, and sends the new file.

The exact algorithms are in [FORMAT-v1.md](FORMAT-v1.md). You do not need them to work on the interface.

## Use the engine from Rust

This is the whole life of a vault. `kinlight-core` reads no file and no clock: the caller provides the text of the vault and the save time.

```rust
use kinlight_core::{Fiche, OwnerVault, Passphrase, PersonName, Unlocked, Vault};

fn main() -> kinlight_core::Result<()> {
    // The owner creates a vault and saves it once, still empty.
    let owner_pass = Passphrase::generate()?;
    let mut owner = OwnerVault::create(PersonName::new("Titulaire", "Exemple")?, &owner_pass)?;
    let first_file = owner.save("20261216_100000".parse()?)?;

    // Pierre opens this file and gets a passphrase and an invitation code.
    let pierre_pass = Passphrase::generate()?;
    let invitation = first_file.invite(&pierre_pass)?;

    // The owner adds Pierre, shares a fiche with him, and saves again.
    let pierre = owner.add_beneficiary(PersonName::new("Pierre", "Durand")?, invitation.code())?;
    let bank = owner.add_fiche(Fiche::new("Banque (EXEMPLE)"))?;
    owner.set_visible(&bank, &pierre, true)?;
    let json = owner.save("20261216_112543".parse()?)?.to_json();

    // Pierre opens the new file.
    match Vault::from_json(&json)?.unlock(&pierre_pass)? {
        Unlocked::Beneficiary(view) => println!("{} fiche(s)", view.fiches().len()),
        Unlocked::Owner(_) => println!("this is the owner"),
    }
    Ok(())
}
```

To read the full API documentation in your browser:

```powershell
cargo doc --no-deps -p kinlight-core --open
```

## Where to read the code

All the source files below are in `crates/kinlight-core/src`. This order goes from the simplest to the most technical.

| File | What you find there |
|---|---|
| `lib.rs` | The list of public types |
| `fiche.rs` | A fiche and the name of a person |
| `passphrase.rs` | Drawing and reading a passphrase |
| `owner.rs` | Everything the owner can do, and `save` |
| `vault.rs` | Reading and writing the JSON, and `unlock` |
| `invitation.rs` | Invitation code and control words |
| `slot.rs` | The content of a slot once decrypted |
| `crypto.rs` | The only file that calls the cryptography libraries |
| `error.rs`, `id.rs`, `words.rs` | Errors, identifiers and save time, word list |

To understand the behavior quickly, start with `crates/kinlight-core/tests/vault.rs`. Each test is a short story, such as `removed_beneficiary_cannot_open_the_next_file`.

## Tests

| Command | What it checks |
|---|---|
| `cargo test --workspace` | Everything in Rust |
| `cargo test -p kinlight-core --test vault` | The life of a vault, through the public API |
| `cargo test -p kinlight-core --test vectors` | The committed sample vault still opens |
| `node test-vectors/v1/decode.mjs` | A decoder that shares no code with the Rust crates agrees with them |

To run one test, add part of its name: `cargo test -p kinlight-core --test vault removed`.

Before each commit, these four commands must succeed:

```powershell
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
node test-vectors/v1/decode.mjs
```

### When a sample vault test fails

It means that the file format changed, and that vaults already saved may no longer open. This is almost always a bug to fix in the code. If the change is intended, update `docs/FORMAT-v1.md` and the Node.js decoder, then create a new sample:

```powershell
cargo run -p kinlight-core --example make_test_vectors -- test-vectors/v1
```

After the `v1.0.0` release, the `kinlight-v1` format must not change any more.

## Common tasks

**Add a field to a fiche.** Edit the `Fiche` struct in `fiche.rs`, with `#[serde(default)]` so that older vaults still open, and its `new` function. Then update `docs/FORMAT-v1.md`, the example that creates the sample vault, and the tests.

**Add an action for the owner.** Add a method to `OwnerVault` in `owner.rs`, and a test in `tests/vault.rs`.

**Show an error to the user.** Use the `is_*` methods of `Error`, such as `is_wrong_passphrase`. Do not show the text of the error: it is in English and meant for developers.

## Rules that protect users

- Never commit a real vault. Use fake data only, and only in `prototypes/` and `test-vectors/`.
- Never print or log a passphrase or decrypted content, even in a test.
- Do not write your own cryptography. If `crypto.rs` is not enough, discuss it first.
- A wrong passphrase gives one message, without any hint.
- Product decisions are recorded in `docs/STATUS.md`. If one is missing, ask instead of guessing.

## Other documents

| Document | Read it to |
|---|---|
| [STATUS.md](STATUS.md) | Know what is done, decided and next |
| [FORMAT-v1.md](FORMAT-v1.md) | Understand every byte of the file, or write a decoder |
| [cahier_des_charges.md](cahier_des_charges.md) | Know what the product must do (in French) |
| [CLAUDE.md](../CLAUDE.md) | See the project decisions and conventions in short form |
