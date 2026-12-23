# Back to the cryptography: from the passphrase to a protected vault

Status: decided

## History

* 2026-12-23 : Translated from French, shortened, taken over into the reference documents and moved to `archive/`.
* 2026-12-23 : Initial document: questions of the author and the answers, in French.

## Question

The author asked, in turn:

1. How does a passphrase end up protecting the whole file, step by step, and what is each algorithm for?
2. Can this be one table: input, output, algorithm, and why this one rather than another?
3. Why must the guest send an invitation code, and why do the 4 control words on the phone prove that it is the right
   person? What could an attacker do during that call?

## Example

Mary is the owner, Bob is the guest. A hacker sends Mary their own code in the name of Bob, then calls her.

## What came out

- The page is not encrypted, the entries are. Argon2id and X25519 make the keys of a person, HPKE opens their slot, and
  AES-256-GCM encrypts each entry. A first answer that left out X25519 and HPKE was wrong and is not kept.
- The invitation code carries the public key of the guest. It is not a secret.
- The control words show that the code was not replaced. They do not show who made it.
- Conclusion of the author: what matters is that the owner calls the guest at a number already known, for example the
  owner calls their daughter on her usual mobile number. This also explains the button "We are in the same room": with
  the person in front of you, there is no doubt about who they are.

## Decision

The owner makes the call, at a number that they had before the invitation. Full record in `docs/STATUS.md`,
"Decided on 2026-12-23 (who calls to compare the control words)".

The table of attacks and the reasons for each algorithm are in `docs/DEVELOPERS.md`, "Who calls whom" and "From the
passphrase to an entry". The advice is in `docs/WHY_TRUST.md`, "Use it with care".

Rejected: a new document with the whole translation, and archiving without taking anything over.
