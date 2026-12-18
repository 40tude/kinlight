# test-vectors

Fixed vault files with known passphrases and expected plaintext, used by the tests
of kinlight-core, kinlight-cli and kinlight-wasm. FAKE DATA ONLY.

| File | Content |
|---|---|
| `v1/family.vault.json` | JSON block of a `kinlight-v1` vault: one owner, two beneficiaries, three entries |
| `v1/family.expected.json` | Passphrases, what each person must see, invitation codes and control words |
| `v1/decode.mjs` | Independent decoder, written from `docs/FORMAT-v1.md` only (Node.js 24.7 or later) |

Check the sample vault with the independent decoder:

```powershell
node test-vectors/v1/decode.mjs
```

Replace the sample vault, only when the format changes:

```powershell
cargo run -p kinlight-core --example make_test_vectors -- test-vectors/v1
```
