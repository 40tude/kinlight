**The pitch: "why you can trust Kinlight"**

- **No home-made crypto.** Kinlight only uses public, standardized algorithms that experts have reviewed for years, the same ones that protect banking and messaging apps:
  - **Argon2id** (RFC 9106, winner of the Password Hashing Competition) turns your passphrase into a key. Each guess costs 64 MiB of memory, which makes mass guessing with GPUs very expensive.
  - **AES-256-GCM** (a NIST standard) encrypts each entry and detects any tampering.
  - **HPKE** (RFC 9180, over X25519) gives each beneficiary their own access. It's the same building block used in modern TLS and in MLS messaging.
- **Strong passphrases by design.** Each passphrase is 6 random words, about 66 bits. As a rough order of magnitude, a million GPUs would still need tens of thousands of years to try them all.
- **Zero knowledge, no server.** Your vault is a file that stays in your hands. Nobody, including us, can read it or lose it in a data breach.
- **Open and verifiable.** The code is open source and the format is documented, and an independent decoder proves the format can be read without our code. If Kinlight disappears, your heirs can still open the file.
- **Built for decades.** Rust and well-known RustCrypto libraries, and AES-256 holds up even against future quantum computers.

**Stay honest; it builds trust.** Don't say "military grade" or "unbreakable". Do say the real limits:
- the code hasn't been independently audited yet;
- X25519 (the invitation part) is not post-quantum;
- the weak points are where the passphrase is kept and the device it's typed on.



