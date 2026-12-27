# Kinlight vault file format: `kinlight-v1`

This page is enough to write a decoder without any Kinlight code. `test-vectors/v1/` holds two such decoders, in JavaScript (`js/`) and in Rust (`rust/`), each with a sample vault with fake data.

The format is not frozen until release `0.1.0` (see `docs/DEVELOPERS.md`, "Versioning"). From then on, what this page describes does not change under the name `kinlight-v1`: fields may be added, none is removed, and another algorithm or structure takes a new name. The Argon2id parameters are read from the file, within the bounds below.

## Terms

- **Passphrase** (FR *phrase de passe*): the personal secret that opens the vault. One per person.
- **Password** (FR *mot de passe*): a secret stored inside an entry. It never opens the vault.
- **Entry** (FR *fiche*): one element of the vault (account, device, contract) with an optional procedure.
- **Slot**: the encrypted block that holds what one person may read.
- **Owner**: the person who edits the vault. **Beneficiary**: a person who reads part of it.

## 1. Container

A vault is a single self-contained HTML file. The encrypted data lives in one element:

```html
<script id="kinlight-vault" type="application/json"> ...JSON... </script>
```

A page in which no vault was created yet holds `null` in this element. An empty or missing element is not a blank page: it means that the file is damaged.

Everything else in the file is a convenience. This JSON block, this page and a passphrase are enough to recover the data.

## 2. JSON structure

```json
{
  "format": "kinlight-v1",
  "revision": 1,
  "version": "20261216_112543",
  "kdf": { "alg": "argon2id", "salt": "<16 bytes>", "memKiB": 65536, "iterations": 3, "parallelism": 1 },
  "slots":  [ { "enc": "<32 bytes>", "ct": "<bytes>" } ],
  "entries": [ { "id": "e_0123456789abcdef0123456789abcdef", "iv": "<12 bytes>", "ct": "<bytes>" } ]
}
```

- Byte strings are in standard Base64 with padding (RFC 4648, section 4).
- `version` is the UTC save time, `YYYYMMDD_HHMMSS`. A higher value means a newer file. When the clock
  of the device is behind the opened file, the writer uses the version of that file plus one second, so
  the value is not always the real time. `docs/DEVELOPERS.md` explains why, with an example.
- `slots` holds one entry per person, owner included, so 1 to 1000 entries. Nothing tells which entry belongs to whom.
- `slots` and `entries` are shuffled at each save.
- An entry `id` is `e_` followed by 32 lowercase hexadecimal digits. It is random and does not change from one save to the next.
- Readers ignore unknown fields.
- `revision` grows each time a field is added under the same `format` name. A missing value means 0: files saved
  before `0.1.0-alpha.9` have none. Because readers ignore unknown fields, a program that saves a file of a higher
  revision than its own would drop them: an editor must refuse to do so. Reading it is fine. From release `0.1.0`,
  every newer program reads every older file without loss, and no field is ever removed.

Readers must refuse key derivation parameters outside of these bounds: `memKiB` from 65536 to 1048576, `iterations` from 3 to 16, `parallelism` equal to 1. Without the lower bounds, a forged file could make a future beneficiary compute a weak invitation code.

## 3. Algorithms

| Step | Algorithm |
|---|---|
| Passphrase to seed | Argon2id, version 0x13 (RFC 9106), 32-byte output |
| Seed to key pair | HPKE `DeriveKeyPair` for X25519 (RFC 9180, section 7.1.3) |
| Slot encryption | HPKE base mode (RFC 9180): DHKEM(X25519, HKDF-SHA256) `0x0020`, HKDF-SHA256 `0x0001`, AES-256-GCM `0x0002` |
| Entry encryption | AES-256-GCM (NIST SP 800-38D), 12-byte random IV, 16-byte tag at the end of `ct` |

## 4. Opening a vault

1. **Normalize the passphrase**: convert the letters `a` to `z` to uppercase and encode the text in UTF-8. Nothing else changes: spaces and hyphens count.
2. **Derive the seed**: `seed = Argon2id(password = passphrase, salt = kdf.salt, m = kdf.memKiB, t = kdf.iterations, p = kdf.parallelism)`.
3. **Derive the key pair**: `(sk, pk) = DeriveKeyPair(seed)`.
4. **Find the slot**: for each slot, try HPKE `OpenBase(enc, sk, info = "kinlight-v1/slot", aad = version, ct)`. The one that succeeds is the slot of this person. If none does, the passphrase is wrong.
5. **Decrypt the entries**: for each entry of `keys` in the slot, take the entry with this `id` and decrypt it with AES-256-GCM, using this key and `aad = "kinlight-v1/entry/" + version + "/" + id`.

If an entry listed in `keys` is missing or fails to decrypt, a reader still shows the other entries, to a beneficiary as well as to the owner. It must warn that one is damaged and suggest another copy of the vault. Nothing can tell which one, because its title is encrypted with it. Saving would erase this entry for good, so an editor must refuse to save until the owner has explicitly accepted the loss.

Each slot and each entry contains UTF-8 JSON followed by spaces, up to a multiple of 1024 bytes. A JSON parser ignores these spaces. They hide the exact length of the content.

### Passphrases

Nobody picks their passphrase, whether owner or beneficiary. The page draws 6 words at random, with repetition, from the English word list of BIP-39 (2048 words), and writes them in uppercase separated by hyphens: `BICYCLE-CLOUD-TOAST-CASTLE-GIRAFFE-RIVER`. This gives 66 bits of chance.

An editor refuses to give access with a passphrase that does not have this form. A reader does not check it: whatever is typed, the only possible answer is "wrong passphrase", always with the same text and without any hint about what was typed.

The list is `crates/kinlight-core/src/bip39_english.txt`, SHA-256 `2f5eed53a4727b4bf8880d8f3f199efc90e58503646d9ff8eff3a2ed3b24dbda`. It is part of the format.

### HPKE in detail

For a future without an HPKE library, here are the steps for this exact set of algorithms. `||` is concatenation, `I2OSP(n, 2)` is `n` on 2 bytes in big-endian order, and `HKDF-Extract` and `HKDF-Expand` come from RFC 5869 with SHA-256.

```text
LabeledExtract(suite, salt, label, ikm)   = HKDF-Extract(salt, "HPKE-v1" || suite || label || ikm)
LabeledExpand(suite, prk, label, info, L) = HKDF-Expand(prk, I2OSP(L, 2) || "HPKE-v1" || suite || label || info, L)

kem_suite  = "KEM"  || 0x0020
hpke_suite = "HPKE" || 0x0020 || 0x0001 || 0x0002

DeriveKeyPair(seed):
  prk = LabeledExtract(kem_suite, "", "dkp_prk", seed)
  sk  = LabeledExpand(kem_suite, prk, "sk", "", 32)
  pk  = X25519(sk, base point)

OpenBase(enc, sk, info, aad, ct):
  dh         = X25519(sk, enc)
  prk        = LabeledExtract(kem_suite, "", "eae_prk", dh)
  shared     = LabeledExpand(kem_suite, prk, "shared_secret", enc || pk, 32)
  context    = 0x00 || LabeledExtract(hpke_suite, "", "psk_id_hash", "")
                    || LabeledExtract(hpke_suite, "", "info_hash", info)
  secret     = LabeledExtract(hpke_suite, shared, "secret", "")
  key        = LabeledExpand(hpke_suite, secret, "key", context, 32)
  nonce      = LabeledExpand(hpke_suite, secret, "base_nonce", context, 12)
  plaintext  = AES-256-GCM-Decrypt(key, nonce, aad, ct)
```

## 5. Decrypted content

### Entry

```json
{ "title": "...", "url": "...", "login": "...", "password": "...", "procedure": "one step per line", "notes": "..." }
```

Only `title` is always filled in. A missing field is an empty one.

### Slot of a beneficiary

```json
{ "kind": "beneficiary", "firstName": "Bob", "lastName": "Razowski", "keys": { "e_...": "<32 bytes>" } }
```

### Slot of the owner

```json
{
  "kind": "owner", "firstName": "...", "lastName": "...",
  "keys": { "e_...": "<32 bytes>" },
  "beneficiaries": [ { "id": "b_...", "firstName": "Bob", "lastName": "Razowski", "publicKey": "<32 bytes>" } ],
  "visibility": { "e_...": [ "b_..." ] }
}
```

`keys` covers every entry of the file. The owner keeps only the public key of each beneficiary, which is enough to encrypt their slot at each save. The owner never holds a secret of a beneficiary.

## 6. Save rules

- Each save draws a new key and a new IV for every entry, and encrypts every slot again. Keys taken from an older copy do not open a newer file.
- The salt and the Argon2id parameters never change during the life of a vault. Changing them would mean inviting every beneficiary again.
- As soon as there is a beneficiary, each entry must be visible to at least one of them.
- A vault has at most 999 beneficiaries. First name and last name are both required, and two beneficiaries cannot have the same names (ignoring case).
- Two people of the same vault cannot have the same passphrase.

## 7. Invitation

A future beneficiary opens any file of the vault, the page draws their passphrase, and computes `(sk, pk)` with steps 1 to 3 of section 4. The owner only receives `pk`.

### Invitation code

```text
tag      = first 4 bytes of SHA-256("kinlight-v1/vault-tag" || salt)
checksum = first 4 bytes of SHA-256("kinlight-v1/code-checksum" || tag || pk)
code     = "KL1" and Base32(tag || pk || checksum)
```

Base32 is the standard alphabet (RFC 4648, section 6). The 40 bytes give exactly 64 characters, written in groups of 4 separated by hyphens: `KL1-XXXX-XXXX-...`. A reader drops everything that is not a letter or a digit, then converts to uppercase.

The tag detects a code computed with the file of another vault. The checksum detects typing mistakes. The code is not a secret.

### Control words

```text
digest = Argon2id(password = "kinlight-v1/control-words" || pk, salt and parameters of the vault)
```

The first 44 bits of `digest`, most significant bit first, give four 11-bit numbers. Each one is an index, starting at 0, in the word list of section 4.

Both sides compute the words on their own and compare them by voice, in order: the same words in another order do not match. This detects a code that was replaced on the way. Argon2id makes it slow to search for another key pair that gives the same four words.

## 8. What the file reveals without a passphrase

- The number of people and the number of entries.
- The size of each entry and of each slot, rounded up to 1 KiB. The slot of the owner is usually the largest.
- Between two files of the same vault, which entry identifiers were added or removed.
- The save time.

## 9. Known limits

- **No revocation.** A person who keeps an old copy keeps what it showed them.
- **Offline guessing.** Anyone who holds the file can try passphrases. Argon2id slows this down, and 66 random bits put the search out of reach. This is why nobody can pick a passphrase.
- **No proof of origin.** Someone who knows an invitation code can build a fake vault that opens with the passphrase of that beneficiary. A beneficiary can also alter an entry that they are able to read. More generally, whoever can replace the HTML file can replace the page itself.
- **Quantum computers.** A large quantum computer could open the slot of a beneficiary if it has both the file and the invitation code of that person. The entries of the owner alone and the slots whose invitation code was never intercepted do not have this weakness.
- **Memory.** Secrets are wiped from memory when possible. Copies made by the browser or by the JSON parser are out of reach.
