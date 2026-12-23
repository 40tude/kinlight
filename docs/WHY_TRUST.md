# Why you can trust Kinlight

Kinlight is in alpha: use fake data only for now.

## What protects your vault

- **No homemade cryptography.** Kinlight only uses public, standardized algorithms that experts have studied for years:
  - **Argon2id** (RFC 9106, winner of the Password Hashing Competition) turns your passphrase into a key. Each guess
    needs 64 MiB of memory, which makes mass guessing with graphics cards very expensive.
  - **AES-256-GCM** (a NIST standard) encrypts each entry and detects any change.
  - **HPKE** (RFC 9180, over X25519) gives each person their own access. Modern secure messaging (MLS) uses it too.
- **Strong passphrases by design.** Kinlight draws 6 random words for each person. A million fast graphics cards would
  need about 390 years on average to find the passphrase of one given person. This is an estimate, not a measurement:
  see [the calculation](DEVELOPERS.md#how-long-to-open-a-stolen-file).
- **No server, no account.** Your vault is a file that stays in your hands. Without a passphrase nobody can read it,
  including us, and there is no server of ours to break into.
- **Open and verifiable.** The code is open source, the [format](FORMAT-v1.md) is documented, and an independent decoder
  shows that a vault can be read without our code. If Kinlight disappears, your loved ones can still open the file with
  their passphrase.
- **Built for decades.** The file needs no installed program: a web browser is enough, even offline. A computer or an
  Android phone opens it directly. On an iPhone or iPad it takes a detour, because the file preview of iOS runs no
  JavaScript: [the Shortcuts app can open it in Safari](archive/decisions.md#iphone-findings-of-2026-12-20), but it is
  not simple yet.

## What it cannot do

- Nobody independent has audited the code yet.
- A file that was sent cannot be taken back: a person you removed can still open the copy they have.
- A lost passphrase cannot be recovered.
- Kinlight cannot protect a passphrase that is kept with the file, or typed on an infected device, or typed in a fake
  page.
- A future quantum computer: AES-256 is expected to resist, X25519, which gives each person their access, is not.
  Somebody who has both the file and the invitation code of a person could one day open what this person sees.
