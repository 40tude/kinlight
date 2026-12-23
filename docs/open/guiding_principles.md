# Guiding principles

Status: open

## History

* 2026-12-22 : Initial draft: seven proposed principles, none validated yet.

## Question

Which few principles guide Kinlight? The decisions are spread over `docs/STATUS.md`, so a new idea is hard to judge quickly.

## Example

Six months from now, somebody proposes a button "Send the file by mail" that goes through a small server. With a page of principles, the answer takes one line: no server.

## Proposed principles

All come from decisions already made. To validate one by one.

### 1. One file

No server, no account, no network. Everything is in one file that opens offline.

- Example: Mary copies her vault on a USB stick. Bob opens it ten years later, with nothing to install.
- Rules out: hosting, sending the file automatically.

### 2. Built for decades

The format is documented, and the file can be read without our code.

- Example: Kinlight is abandoned. A developer writes a decoder from `docs/FORMAT-v1.md`.
- Rules out: a closed format, a dependency on a service.

### 3. No homemade cryptography

Standard algorithms and audited libraries only. The secret is the passphrase, not the method.

- Example: a thief knows everything about Kinlight and still has to find the 6 words.
- Rules out: an invented algorithm, a passphrase chosen by a person.

### 4. Made for the worst day

The reader is under stress, is not a technician and reads little.

- Example: Bob opens the vault the week after an accident. Each screen says what to do next.
- Rules out: jargon, long screens.

### 5. The owner decides

Nothing is shared or saved in their place.

- Example: Mary removes Bob. No other person gets his entries unless she ticks them.
- Rules out: a default heir, automatic saving.

### 6. The page does not spread secrets

A secret leaves the page only by the hand of the person who reads it.

- Example: Bob shows a password and types it himself. Nothing goes to the clipboard.
- Rules out: a "Copy" button on a secret, links and images in entries.

### 7. State the limits

What the tool cannot do is written where people need it.

- Example: when Mary removes Bob, the page says that the file he has still opens.
- Rules out: "unbreakable", letting people believe that a removal closes old files.

## Candidate, not recommended

**Warn rather than block** (web address, late clock). It was never stated as a principle, and it has exceptions: an entry that nobody can read blocks the save.

## Decision

Empty while open. Once settled, the principles move to `docs/PRINCIPLES.md`, linked from `README.md`, `docs/DEVELOPERS.md` and `CLAUDE.md`.
