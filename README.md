# Kinlight

**Digital legacy vault**: your passwords and the procedures your loved ones will need,
in **one self-contained encrypted HTML file** that opens offline, for decades, in a web browser on a computer or an
Android phone (not on iPhone or iPad).

- One file, many views: each beneficiary opens the same file with their own passphrase
  and only sees what the owner shared with them.
- No server, no account, no subscription. Copies live wherever you want (USB key, email, cloud, notary).
- Standard cryptography only (Argon2id, AES-256-GCM, X25519), documented open format.

> Status: early development. The prototypes in `prototypes/` are throwaway mockups.
> Do not store real secrets with them.

## Repository layout

```
crates/kinlight-core   vault format, crypto, invitations (pure Rust, no I/O)
crates/kinlight-wasm   WebAssembly wrapper used by the browser UI
crates/kinlight-cli    native command-line tool (independent decoder)
xtask/                 build helper: wasm + web/ -> one self-contained HTML
web/                   browser UI source (plain HTML/CSS/JS)
docs/                  specification, file format, developer guide
test-vectors/          fixed vaults for tests (fake data only)
prototypes/            frozen prototypes v-1 (StatiCrypt) and v0 (JS mockup)
```

## Build

New here? Start with the [developer guide](docs/DEVELOPERS.md).

```powershell
cargo build --workspace
cargo test --workspace
cargo run -p kinlight-cli -- test-vectors/v1/family.vault.json
```

On Windows with the repo inside OneDrive, copy `.cargo/config.toml.example` to
`.cargo/config.toml` (git-ignored) to keep build output out of the synced folder.
More information on this [page](https://www.40tude.fr/docs/04_windows/030_onedrive_and_dev_projects/onedrive_and_dev_projects.html#the-rust-case).

## Versions

Milestones are git tags (`proto-v-1`, `proto-v0`, then `v0.1.0-alpha.8`, `v0.1.0`...).
The vault file format has its own identifier (`kinlight-v1`) stored in every vault.

## License

MIT License - see [LICENSE](LICENSE) for details.

## Contributing

This project is developed for personal and educational purposes. External contributions are not
actively sought, but constructive feedback (security, usability, longevity) is welcome.
