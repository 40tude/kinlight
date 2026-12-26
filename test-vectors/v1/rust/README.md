# kinlight-v1 decoder in Rust

Opens a Kinlight vault without any Kinlight code. It was written from
[`docs/FORMAT-v1.md`](../../../docs/FORMAT-v1.md) only. This folder is self-contained: you can copy it
elsewhere and run it.

You need [Rust](https://rustup.rs) 1.89 or later. The first build downloads the libraries.

Run these commands **from this folder**.

Check the sample vault (fake data):

```powershell
cargo run
```

Open a vault, HTML file or JSON block:

```powershell
cargo run -- C:\path\to\vault.html
```

To try it, open the sample vault and paste one of the 3 passphrases of `family.expected.json` when asked:

```powershell
cargo run -- family.vault.json
```

With the whole repository, you can also try it on an HTML vault. From the root of the repository:

```powershell
cargo run -p xtask -- dist test-vectors/v1/family.vault.json   # prints the path of the HTML file
cd test-vectors/v1/rust
cargo run -- "<the printed path>"
```

The passphrase is asked on the terminal and nothing appears while you type. Everything that this
passphrase gives access to is then printed, **passwords included**.

| File | Content |
|---|---|
| `src/main.rs` | The decoder, in the order of the sections of the format |
| `family.vault.json` | Sample vault |
| `family.expected.json` | Its passphrases and what each person must see |
| `bip39_english.txt` | Word list of the format, for the control words |

The three data files are written by the generator of Kinlight: do not edit them.

If the folder is inside OneDrive or a similar service, see `.cargo/config.toml.example` to keep the
build output outside of it.
