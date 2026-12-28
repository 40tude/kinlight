# test-vectors

Fixed vault files with known passphrases and expected plaintext, used by the tests
of kinlight-core, kinlight-cli and kinlight-wasm. FAKE DATA ONLY.

| File | Content |
|---|---|
| `v1/family.vault.json` | JSON block of a `kinlight-v1` vault: one owner, two beneficiaries, three entries |
| `v1/family.expected.json` | Passphrases, what each person must see, invitation codes and control words |
| `v1/js/` | Independent decoder in JavaScript ([README](v1/js/README.md)) |
| `v1/rust/` | Independent decoder in Rust, a project of its own ([README](v1/rust/README.md)) |
| `witness/<version>/` | Files made by earlier versions of Kinlight, **never changed**: see [The witness vaults](../docs/DEVELOPERS.md#the-witness-vaults) |

Both decoders are written from `docs/FORMAT-v1.md` only. Each folder is self-contained: it holds its own
copy of the sample vault, of the expected content and of the word list.

Check the sample vault with the independent decoders:

```powershell
node test-vectors/v1/js/decode.mjs
cd test-vectors/v1/rust; cargo run; cd ../../..
```

Replace the sample vault, only when the format changes (one run writes `v1/`, `v1/js/` and `v1/rust/`):

```powershell
cargo run -p kinlight-core --example make_test_vectors -- test-vectors/v1
```

A new format gets its own folder, such as `v2/`. `v1/` is then frozen, and the CI runs the decoders of the
current format only.
