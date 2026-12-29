# Kinlight

**Digital legacy vault**: your passwords and the procedures your loved ones will need,
in **one self-contained encrypted HTML file** that opens offline, for decades, in a web browser. A computer or an
Android phone opens it directly; an iPhone or iPad needs a
[detour that is not simple yet](https://40tude.github.io/kinlight/guide/en/qa.html#iphone-and-ipad).

- One file, many views: each beneficiary opens the same file with their own passphrase
  and only sees what the owner shared with them.
- No server, no account, no subscription. Copies live wherever you want (USB key, email, cloud, notary).
- Standard cryptography only (Argon2id, AES-256-GCM, X25519), documented open format.

**Take a quick tour** in the [user guide](https://40tude.github.io/kinlight/):
[I own a vault](https://40tude.github.io/kinlight/guide/en/owner.html) or
[I am a beneficiary](https://40tude.github.io/kinlight/guide/en/beneficiary.html).

[Why you can trust it, what it cannot do, and how to use it with care](docs/WHY_TRUST.md).

> **Status: beta. Use fake data only.** The file format is frozen ahead of release `0.1.0`, and real data waits for
> that release.

**[Download Kinlight](https://github.com/40tude/kinlight/releases/latest)**: take `kinlight_creator.html`.

## How it works

1. The **owner** creates a vault, writes down a passphrase of 6 words drawn by Kinlight, and adds entries: accounts,
   passwords, procedures.
2. A **beneficiary** opens the file received from the owner, gets their own 6 words and sends the owner an invitation
   code, which is not a secret. Both compare 4 control words by phone, in order.
3. The owner adds the beneficiary, ticks what they may see, saves and sends them the new file.
4. When the day comes, the beneficiary opens the file with their 6 words and reads what was shared with them.

A lost passphrase cannot be recovered. If the owner loses theirs, the vault is lost. If a beneficiary loses theirs, the
owner removes them and invites them again, then sends them the new file.

## Day to day

**A vault is just one encrypted file that each person opens with their own passphrase.**

Every change, to the entries or to the people, makes a new version of the file. Send it to those concerned: Kinlight
names them after each save. Until they receive it, they see the old content.

## What works today, and what does not

| Works | Not yet |
|---|---|
| Create a vault, edit entries, choose who sees them, save | [User guide](https://40tude.github.io/kinlight/): in progress ([#3](https://github.com/40tude/kinlight/issues/3)) |
| Invite, edit and remove beneficiaries | A warning when Safari refuses a download ([#9](https://github.com/40tude/kinlight/issues/9)) |
| Lists and search for many entries and people | Independent security audit |
| Update an old vault to a newer page | |
| Command-line, Node.js and standalone Rust decoders | |
| Download the file, with its checksum, from a release | |

The order of what comes next is in the [roadmap](docs/open/ROADMAP.md).

## Limits to know

- A file that was sent **cannot be taken back**: a removed beneficiary can still open the copy they have.
- Kinlight cannot protect against an infected device, a fake page, or a passphrase kept with the file.

More in the [developer guide](docs/DEVELOPERS.md#what-the-encryption-does-not-protect-against).

## Try it

You need [Rust](https://rustup.rs) 1.89 or later.

```powershell
git clone https://github.com/40tude/kinlight
cd kinlight
rustup target add wasm32-unknown-unknown
cargo run -p xtask -- dist test-vectors/v1/family.vault.json
```

The last command prints the path of one HTML file, which holds a sample vault with fake data. Open it in a browser
and type one of these passphrases:

| Passphrase | Who |
|---|---|
| `CHERRY-MOUNTAIN-LAMP-VIOLIN-OCEAN-TIGER` | Mary, the owner |
| `BICYCLE-CLOUD-TOAST-CASTLE-GIRAFFE-RIVER` | Bob, a beneficiary |
| `SAND-GUITAR-SNOW-FOREST-BANANA-WINDOW` | Han, a beneficiary |

The line "Vault of ..." does not show in this sample file: Kinlight writes it when the owner saves.

To start from a blank page and create your own test vault, run `cargo run -p xtask -- dist`.

## For developers

Start with the [developer guide](docs/DEVELOPERS.md).

```powershell
cargo test --workspace
node test-vectors/v1/js/decode.mjs
cargo run -p kinlight-cli -- test-vectors/v1/family.vault.json
```

The JavaScript decoder needs Node.js 24.7 or later. A second one, in Rust, is in
[test-vectors/v1/rust](test-vectors/v1/rust/README.md). The tests of the page, in real browsers, are explained in
[e2e/README.md](e2e/README.md).

On Windows with the repo inside OneDrive, copy `.cargo/config.toml.example` to
`.cargo/config.toml` (git-ignored) to keep build output out of the synced folder.
More information on this [page](https://www.40tude.fr/docs/04_windows/030_onedrive_and_dev_projects/onedrive_and_dev_projects.html#the-rust-case).

### Repository layout

```text
crates/kinlight-core   vault format, crypto, invitations (pure Rust, no I/O)
crates/kinlight-wasm   WebAssembly wrapper used by the browser UI
crates/kinlight-cli    native command-line tool (independent decoder)
xtask/                 build helper: wasm + web/ -> one self-contained HTML
web/                   browser UI source (plain HTML/CSS/JS)
e2e/                   tests of the page in real browsers (Playwright)
website/               user guide and online assistants, a Jekyll site
docs/                  specification, file format, developer guide, status
test-vectors/          sample vault, independent decoders, CSV files to import (fake data only)
prototypes/            frozen prototypes v-1 (StatiCrypt) and v0 (JS mockup)
```

### Documents

| Document | Read it to |
|---|---|
| [PRINCIPLES.md](docs/PRINCIPLES.md) | Know the rules that guide the project |
| [STATUS.md](docs/STATUS.md) | Know what is done, decided and next |
| [DEVELOPERS.md](docs/DEVELOPERS.md) | Get started as a developer |
| [FORMAT-v1.md](docs/FORMAT-v1.md) | Understand the file, or write a decoder |
| [SPECIFICATION.md](docs/SPECIFICATION.md) | Know what the product must do |

## Versions

Kinlight follows Semantic Versioning, and milestones are git tags, such as `v0.1.0-alpha.12`. Real data waits for
release `0.1.0`. The vault file format has its own identifier (`kinlight-v1`), stored in every vault.

## License

MIT License - see [LICENSE](LICENSE) for details.

## Contributing

This project is developed for personal and educational purposes. External contributions are not
actively sought, but constructive feedback (security, usability, longevity) is welcome.
