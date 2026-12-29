# Guiding principles

The few rules that guide Kinlight. A new idea is judged against them first. The detailed decisions are in
[STATUS.md](STATUS.md) and [archive/decisions_from_status.md](archive/decisions_from_status.md).

Example: somebody proposes a button "Send the file by mail" that goes through a small server. Principle 1 answers: no
server.

## 1. One file

No server, no account, no network. Everything is in one file that opens offline.

- Example: Mary copies her vault on a USB stick. Bob opens it ten years later, with nothing to install.
- Never: hosting, sending the file automatically.

## 2. Built for decades

The format is documented, and the file can be read without our code.

- Example: Kinlight is abandoned. A developer writes a decoder from `docs/FORMAT-v1.md`.
- Never: a closed format, a dependency on a service.
- Assumption: a browser can still open an HTML file with JavaScript. It is not a given everywhere: the file preview of
  iOS runs no JavaScript.

## 3. No homemade cryptography

Standard algorithms and audited libraries only. The secret is the passphrase, not the method.

- Example: a thief knows everything about Kinlight and still has to find the 6 words.
- Never: an invented algorithm, a passphrase chosen by a person.

## 4. Made for the worst day

The reader is under stress, is not a technician and reads little.

- Example: Bob opens the vault the week after an accident. Each screen says what to do next.
- Never: jargon, long screens.

## 5. The owner decides

Nothing is shared or saved in their place.

- Example: Mary removes Bob. No other person gets his entries unless she ticks them.
- Never: a default heir, automatic saving.

## 6. The page does not spread secrets

A secret leaves the page only by the hand of the person who reads it.

- Example: Bob shows a password and types it himself. Nothing goes to the clipboard.
- Never: a "Copy" button on a secret, links and images in entries.

## 7. Be honest about the limits

What Kinlight cannot do is said where the person needs to know it.

- Example: Mary removes Bob. The page tells her that the copy Bob already has still opens, so she changes the
  passwords that matter.
- Never: calling Kinlight "unbreakable", and letting the owner think that removing a person takes back the files
  already sent.
