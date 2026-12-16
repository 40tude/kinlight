# Kinlight vault file format — `kinlight-v0`

Status: **throwaway mockup format**. It will change before v1. Its purpose is to prove that one file can give each person a different view, and that the file stays readable without our code.

## Terms

- **Passphrase** (FR *phrase de passe*): the personal secret that opens the vault. One per person (owner, each beneficiary).
- **Password** (FR *mot de passe*): a secret **stored inside a fiche** (bank, Microsoft…). Never used to open the vault.

## 1. Container

A single self-contained HTML file. The encrypted data lives in one element:

```html
<script id="kinlight-vault" type="application/json"> …JSON… </script>
```

Everything else in the file (UI, Argon2id library) is a convenience. Anyone holding this JSON block, this page and a passphrase can recover the data with standard tools.

## 2. JSON structure

```json
{
  "format": "kinlight-v0",
  "version": "20261216_112543",
  "kdf": { "alg": "argon2id", "salt": "<b64, 16 bytes>", "memKiB": 65536, "iterations": 3, "parallelism": 1, "hashLen": 32 },
  "slots":  [ { "iv": "<b64, 12 bytes>", "ct": "<b64>" }, … ],
  "fiches": [ { "id": "f_…", "iv": "<b64, 12 bytes>", "ct": "<b64>" }, … ]
}
```

- `b64` = standard Base64 (RFC 4648, with padding).
- `version` = UTC save time, `YYYYMMDD_HHMMSS`. A higher value means a newer file.
- `slots` and `fiches` are shuffled at each save. Slots carry no name in clear text.
- Fiche `id`s are random and meaningless.

## 3. Algorithms

| Step | Algorithm | Parameters |
|---|---|---|
| Passphrase → key (KEK) | **Argon2id** (RFC 9106) | password = passphrase in Unicode NFC, UTF-8; salt = `kdf.salt`; m = 64 MiB, t = 3, p = 1; 32-byte output |
| Encryption | **AES-256-GCM** (NIST SP 800-38D) | 12-byte random IV, 128-bit tag appended to `ct` (WebCrypto convention) |

The file has **one salt**, so a passphrase is derived once and then tried against every slot.

## 4. Envelope encryption (how multi-view works)

1. Each fiche has its **own random 32-byte key**. The fiche is encrypted with it:
   `fiche.ct = AES-GCM(ficheKey, iv, plaintext = UTF-8 JSON of the fiche, AAD = UTF-8 of fiche.id)`
2. Each person (owner or beneficiary) has **one slot**:
   `slot.ct = AES-GCM(KEK_person, iv, plaintext = UTF-8 JSON of the slot, AAD = "kinlight-v0/slot")`
3. A slot holds only the fiche keys that person may read. To decrypt: derive the KEK, try each slot until the GCM tag verifies, then decrypt each fiche whose `id` is in `slot.keys`.

A wrong passphrase opens no slot (GCM authentication fails), which gives a clean "wrong passphrase" message.

### Plaintext of a fiche

```json
{ "title": "…", "url": "…", "login": "…", "password": "…", "procedure": "one step per line", "notes": "…" }
```

### Plaintext of a beneficiary slot

```json
{ "kind": "beneficiary", "firstName": "Pierre", "lastName": "DURAND", "keys": { "f_abc": "<b64 fiche key>", … } }
```

### Plaintext of the owner slot

```json
{
  "kind": "owner", "firstName": "…", "lastName": "…",
  "keys": { "<every fiche id>": "<b64 key>" },
  "beneficiaries": [ { "id": "b_…", "firstName": "Pierre", "lastName": "DURAND", "kek": "<b64 KEK of Pierre>" } ],
  "visibility": { "f_abc": ["b_…", …] }
}
```

The owner slot stores each beneficiary's KEK. This lets the owner re-save the file without knowing the beneficiaries' passphrases. Consequence: **whoever has the owner passphrase can open everything**. That matches the model: the owner already sees everything.

## 5. Save rules (owner)

- Every save generates **new fiche keys and new IVs**, then rebuilds all slots. Keys taken from an older copy cannot open the new file.
- If at least one beneficiary exists, each fiche must be visible to at least one beneficiary, otherwise the save is refused.
- At most **999 beneficiaries** (constant `MAX_BENEFICIARIES` in `tools/app.html` and `tools/build.mjs`). First name + last name are mandatory; the same pair cannot be used twice (case-insensitive).
- A beneficiary with no ticked fiche is allowed: they open the file and see an empty vault.

Readers should also accept an older `"name"` field instead of `firstName`/`lastName` (first draft of this mockup).

## 6. What a beneficiary can learn without the other passphrases

- The number of slots (≈ number of people) and the number of fiches.
- The approximate size of each fiche.
- Nothing else: titles, names, logins and passwords of fiches they cannot see stay encrypted.

## 7. Known limits of this mockup

- Distributed copies cannot be revoked. If Pierre kept an old file, he keeps what it showed him.
- Argon2id parameters are fixed per file. Changing them requires every passphrase again.
- The beneficiary's procedure ticks are not saved.
- Format and parameters will be revisited for v1 (e.g. XChaCha20-Poly1305, padding to hide sizes, a version field per slot).

## 8. Reference decoder

`tools/decrypt.mjs` is a ~60-line decoder written from this page only. It shares no code with the HTML page. Command: `node tools/decrypt.mjs coffre_demo.html`.
Any language with Argon2id + AES-GCM (Python `argon2-cffi` + `cryptography`, Rust `argon2` + `aes-gcm`) can do the same.
