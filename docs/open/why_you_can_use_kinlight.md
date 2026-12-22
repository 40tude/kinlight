# The pitch: why you can trust Kinlight

Status: open

## History
* 2026-12-22 : Cracking time aligned with docs/DEVELOPERS.md (3,000 guesses per second).
* 2026-12-18 : Aligned with docs/README.md (Status line, history order, template).
* 2026-12-17 : Initial document


## Pitch

- **No home-made crypto.** Kinlight only uses public, standardized algorithms that experts have reviewed for years, the same ones that protect banking and messaging apps:
  - **Argon2id** (RFC 9106, winner of the Password Hashing Competition) turns your passphrase into a key. Each guess costs 64 MiB of memory, which makes mass guessing with GPUs very expensive.
  - **AES-256-GCM** (a NIST standard) encrypts each entry and detects any tampering.
  - **HPKE** (RFC 9180, over X25519) gives each beneficiary their own access. It's the same building block used in modern TLS and in MLS messaging.
- **Strong passphrases by design.** Each passphrase is 6 random words, about 66 bits. As a rough order of magnitude, a million GPUs would need about 780 years to try them all, so 390 years on average to find the passphrase of one given person. This is an estimate, not a measurement: it assumes 3,000 guesses per second on each GPU, extrapolated from a published test on an RTX 5090. The calculation is in `docs/DEVELOPERS.md`, "How the encryption protects a vault".
- **Zero knowledge, no server.** Your vault is a file that stays in your hands. Nobody, including us, can read it or lose it in a data breach.
- **Open and verifiable.** The code is open source and the format is documented, and an independent decoder proves the format can be read without our code. If Kinlight disappears, your heirs can still open the file.
- **Built for decades.** Kinlight is written in Rust, with well-known RustCrypto libraries. The file needs no server, no account and no installed program: a web browser is enough, even offline.


## Stay honest 

Don't say "military grade" or "unbreakable". 

Do say the real limits:
- the code hasn't been independently audited yet;
- AES-256 is expected to resist future quantum computers, but X25519, which gives each person their access, is not. Someone who has both the file and the invitation code of a beneficiary could one day open what that person sees;
- the weak points are where the passphrase is kept and the device it's typed on.
