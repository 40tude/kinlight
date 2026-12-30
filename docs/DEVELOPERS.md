# Kinlight developer guide

This guide is for a developer who discovers the project. It assumes that you can read basic Rust. It does not assume that you know cryptography.

## Table of contents

- [What Kinlight does](#what-kinlight-does)
- [What exists today](#what-exists-today)
- [Get started](#get-started)
  - [See a vault open](#see-a-vault-open)
  - [See it in a browser](#see-it-in-a-browser)
  - [Create a vault](#create-a-vault)
  - [Build the command-line decoder](#build-the-command-line-decoder)
  - [The independent decoders](#the-independent-decoders)
- [The words used in the code](#the-words-used-in-the-code)
- [How a vault works](#how-a-vault-works)
  - [How a beneficiary is added](#how-a-beneficiary-is-added)
  - [Who calls whom](#who-calls-whom)
  - [Choices made in the invitation screens](#choices-made-in-the-invitation-screens)
  - [Why a version is not always the real time](#why-a-version-is-not-always-the-real-time)
- [How the encryption protects a vault](#how-the-encryption-protects-a-vault)
  - [The page is not hidden, its content is](#the-page-is-not-hidden-its-content-is)
  - [From the passphrase to an entry](#from-the-passphrase-to-an-entry)
  - [Why it can be trusted](#why-it-can-be-trusted)
  - [How long to open a stolen file](#how-long-to-open-a-stolen-file)
  - [What the encryption does not protect against](#what-the-encryption-does-not-protect-against)
- [One file, nothing else](#one-file-nothing-else)
  - [Why a vault is about 1.2 MB](#why-a-vault-is-about-12-mb)
- [Use the engine from Rust](#use-the-engine-from-rust)
- [Where to read the code](#where-to-read-the-code)
  - [How the owner edits](#how-the-owner-edits)
  - [How one screen serves the owner and the guest](#how-one-screen-serves-the-owner-and-the-guest)
  - [Why the page reopens the last saved vault](#why-the-page-reopens-the-last-saved-vault)
  - [How a vault gets a newer page](#how-a-vault-gets-a-newer-page)
  - [How a file is written](#how-a-file-is-written)
- [Tests](#tests)
  - [Rust and decoder](#rust-and-decoder)
  - [The page](#the-page)
  - [The witness vaults](#the-witness-vaults)
  - [What is still tried by hand](#what-is-still-tried-by-hand)
  - [What GitHub checks](#what-github-checks)
  - [When a sample vault test fails](#when-a-sample-vault-test-fails)
- [The user guide](#the-user-guide)
- [Versioning](#versioning)
  - [Three numbers, not to be mixed](#three-numbers-not-to-be-mixed)
  - [The scheme](#the-scheme)
  - [Rules](#rules)
  - [Example](#example)
  - [Rejected](#rejected)
  - [Old tags](#old-tags)
- [Releases](#releases)
  - [How to release](#how-to-release)
  - [The address for problem reports](#the-address-for-problem-reports)
  - [Why it is done this way](#why-it-is-done-this-way)
- [Common tasks](#common-tasks)
- [Rules that protect users](#rules-that-protect-users)
- [Other documents](#other-documents)

## What Kinlight does

An owner writes down what their loved ones will need one day: accounts, passwords, step-by-step procedures. Everything is stored in one encrypted HTML file, the **vault**. Each person opens the same file with their own passphrase and sees only what the owner shared with them. There is no server and no account.

## What exists today

The engine and a command-line decoder are written and tested. The browser interface can create an empty vault and open a vault. The owner can also edit the entries, choose who sees them, invite, edit and remove beneficiaries, search the entries, save a new file, and update the vault of an older file to a newer page. A lost passphrase cannot be recovered or replaced, by design: the owner removes the person and invites them again.

| Part | Role | State |
|---|---|---|
| `crates/kinlight-core` | File format, encryption, invitations | Working |
| `crates/kinlight-cli` | Command-line decoder, read only | Working |
| `crates/kinlight-wasm` | Bridge between the engine and the browser | Working |
| `xtask` | Builds the single HTML file | Working |
| `web` | Browser interface | Creates a vault, opens it, lets the owner edit and save the entries, invites people |
| `test-vectors` | Sample vault with fake data, independent decoders in JavaScript and Rust, CSV files to try the import | Working |
| `e2e` | Tests of the page in real browsers | Eight scenarios, more to come |
| `prototypes` | Earlier mockups, frozen | Reference only |

`docs/STATUS.md` says what is done and what comes next. It is always more recent than this table.

## Get started

You need:

- Rust 1.89 or later, installed with [rustup](https://rustup.rs).
- Node.js 24.7 or later, only for the JavaScript decoder and the tests of the page.

The commands below are for PowerShell. They also work in other shells.

```powershell
git clone https://github.com/40tude/kinlight
cd kinlight
cargo test --workspace
```

If the repository is in a folder synced by OneDrive, first copy `.cargo/config.toml.example` to `.cargo/config.toml` and set `target-dir` to a folder outside OneDrive.

### See a vault open

The sample vault contains fake data. This command asks for a passphrase and prints what the person sees:

```powershell
cargo run -p kinlight-cli -- test-vectors/v1/family.vault.json
```

Type the passphrase, then press Enter. Nothing appears while you type and the cursor does not move: this is normal. Pasting may not work, depending on your terminal. Letter case does not matter, but hyphens do.

| Passphrase | Who | Entries |
|---|---|---|
| `CHERRY-MOUNTAIN-LAMP-VIOLIN-OCEAN-TIGER` | The owner | All 3 |
| `BICYCLE-CLOUD-TOAST-CASTLE-GIRAFFE-RIVER` | Bob | 2 |
| `SAND-GUITAR-SNOW-FOREST-BANANA-WINDOW` | Han | 2 |

Same file, three different views: this is the heart of the project.

### See it in a browser

This needs the WebAssembly target of Rust, installed once:

```powershell
rustup target add wasm32-unknown-unknown
cargo run -p xtask -- dist test-vectors/v1/family.vault.json
```

The second command prints the path of one HTML file, which holds the page, the engine and the sample vault. Open it in a browser and type one of the passphrases above. `web/README.md` explains the files of the page.

### Create a vault

Without a vault, the same command builds a blank page, `kinlight_creator.html`:

```powershell
cargo run -p xtask -- dist
```

Open it in a browser: it offers to create a vault, then saves it as a new file, such as `kinlight_vault_Mary_POPPINS_20261216_112543.html`. The name of the owner is in the file name and in the file, where the first screen reads it. No other name is readable. The new file opens in the browser, in the command-line decoder and in the independent decoders.

### Build the command-line decoder

The program also accepts the complete HTML file of a vault. The command below builds the executable (`kinlight.exe` on Windows) in the `release` folder of your target directory:

```powershell
cargo build --release -p kinlight-cli
```

It prints passwords in clear on the screen: with a real vault, do not redirect the output to a file. If an entry is damaged, the others are still shown, with a warning. The exit code is 0 when the vault opens, 1 when it does not, and 2 when the command line is wrong.

### The independent decoders

`kinlight-cli` is built from the same core as the page. Two other decoders share no code with it: they were written from [FORMAT-v1.md](FORMAT-v1.md) only, and show that a vault can be opened without Kinlight.

| Folder | Language | How to run it |
|---|---|---|
| `test-vectors/v1/js` | JavaScript, Node.js modules only | [README](../test-vectors/v1/js/README.md) |
| `test-vectors/v1/rust` | Rust, HPKE written by hand | [README](../test-vectors/v1/rust/README.md) |

The Rust one is a project of its own, outside the workspace: `cargo test --workspace`, `clippy` and `fmt` run at the root do not see it. Run `cargo` from its folder. If the repository is in OneDrive, copy its `.cargo/config.toml.example` too: Cargo reads a `.cargo/config.toml` according to the folder where it is run.

## The words used in the code

| Word | Meaning |
|---|---|
| Vault | The encrypted file |
| Entry (FR *fiche*) | One element of the vault: an account, a device, a contract |
| Owner | The person who edits the vault |
| Beneficiary | A person who reads part of the vault |
| Passphrase | The 6 words that open the vault. Never called "password" |
| Password | A secret stored inside an entry. It never opens the vault |
| Slot | The encrypted block that holds the keys of one person |
| Invitation code | What a future beneficiary sends to the owner. Not a secret |
| Control words | 4 words read by phone to check that the code was not replaced. Not a secret |

Everything is written in US English: interfaces, messages, code, comments, developer documentation and sample data. The screens can be translated, one file per language (see "Show a text in the page"). Some tests keep accented text on purpose, to check that it survives encryption. A fiche (French) is called an "Entry" everywhere: interfaces, code and file format. Only the specification mentions `fiche`, as the French term.

## How a vault works

The diagrams of this guide are the pages of `docs/assets/encryption_flow.drawio`. After a change, run `docs/assets/export_diagrams.ps1`.

Start here: the life of a vault, over the years.

<img src="assets/flow_08_life_of_a_vault.webp" alt="Life of a vault: create, fill, invite, save and send, keep up to date, open, remove a person" width="100%">

Picture a wall of small safes and a row of key boxes.

1. Each entry is locked in its own safe, with its own random key.
2. Each person has one key box, the slot. It holds the keys of the entries that this person may read.
3. A passphrase opens one key box only.

```text
passphrase --> key pair --> opens one slot --> entry keys --> opens some entries
```

When the owner saves, all the entry keys are drawn again and all the slots are rebuilt.

What the vault file holds. In the vault block, only the header is readable without a passphrase. Outside of it, the page holds the name of the owner:

<img src="assets/flow_03_vault_anatomy.webp" alt="Anatomy of the vault file: page, engine, header, slots and entries" width="100%">

How a passphrase becomes a readable entry, for the owner and for every guest alike:

<img src="assets/flow_02_key_chain.webp" alt="Key chain: passphrase, Argon2id, X25519 key pair, HPKE opens the slot, AES-256-GCM opens the entries" width="100%">

### How a beneficiary is added

The owner must never know the passphrase of a beneficiary, yet must be able to fill their slot. Public-key encryption solves this: the passphrase gives a pair of keys, one secret and one public. The public key can only lock.

Here is the whole story with two people who are far from each other. Mary is the owner, Bob is the guest. The diagram shows who does what and which cryptography runs at each step; the list below gives the same steps in more detail.

<img src="assets/flow_01_who_does_what.webp" alt="Who does what when a beneficiary is added, with the cryptography of each step" width="70%">

**Before.** Mary opens `kinlight_creator.html`, only once. The page draws her 6 words, she writes them down and types them back. Her vault is saved as a new file. She adds her entries and saves. Each save writes a new file, and only the last one counts. She is still the only person who can open it.

The numbers are those of the diagram above.

1. Mary sends this file to Bob, by email for example. He cannot read anything in it. It only gives him the page and the identity of the vault.
2. Bob opens the file, presses **Send my invitation code**.
3. The page draws **his passphrase, 6 secret words**. He writes them down and types them back. Mary never knows them.
4. The page turns his passphrase into a pair of keys, one secret and one public.
5. The page shows an **invitation code**, which carries the public key. Bob copies it and sends it to Mary in a message. It is not a secret: it can only lock a slot for Bob, not open it. He can then close the page.
6. Mary opens her vault, chooses **Add a beneficiary** and pastes the code.
7. Her page shows **4 control words**, and they compare them by phone, in order: Mary calls Bob, at a number that she already had (see [Who calls whom](#who-calls-whom)). Bob opens the file, presses **Prove my identity** and types his 6 words: he finds his control words. If the words are the same, the code is really his. If not, Bob first checks his 6 words on paper, because a wrong word gives other words. If they still differ, the code was replaced on the way, and they stop. Bob never reads his 6 words aloud.
8. Mary types the name of Bob, ticks the entries that he can see and adds him. Then she saves. The new file has a slot for him, and the page names the people who must receive it.
9. Mary sends this **new file** to Bob.
10. Bob opens it with his 6 words.
11. He sees only his entries, read only. He does not need the first file any more and can delete it, because it will never open with his passphrase.

**Later.** Mary changes her vault, saves and sends the new file, every 6 months and after each important change. Bob keeps the same passphrase. No new invitation is needed. When something serious happens to Mary, Bob opens the last file that he received, with his paper.

When both people share one computer, the code is copied from one tab to the other and step 7 is not needed.

Steps 3 to 8 in detail: what Bob computes, what travels in clear, what Mary checks, and why replacing the code is caught by the control words.

<img src="assets/flow_04_invitation.webp" alt="The invitation: invitation code and control words, on Bob's device, in the open and on Mary's device" width="100%">

Step 8: what Save does, and why the first file never opens with Bob's passphrase.

<img src="assets/flow_05_save_two_vaults.webp" alt="What Save does, and the difference between the first vault and the new one for Bob" width="100%">

Three traps for a developer:

- **Bob is in no file before step 8.** If he types his 6 words in the first file to open it, he gets "Wrong passphrase".
- **The page of Bob saves nothing.** If he closes it before he wrote down his 6 words, he starts again, with another passphrase and another code.
- **A file that was sent cannot be taken back.** Unticking an entry only changes the next files.

All the decisions are in [decisions_from_status.md](archive/decisions_from_status.md), "invitation screens". The exact algorithms are in [FORMAT-v1.md](FORMAT-v1.md). You do not need them to work on the interface.

### Who calls whom

The control words show that the code was not replaced on the way. They do not show who made it. A hacker sends Mary their own code in the name of Bob, then calls her: the 4 words match, because it really is their code.

So the rule is: **the owner makes the call, at a number that they had before the invitation.** Never a number given in the message, and never a call that they receive. Mary knows the number of her daughter and calls it. In the same room, she sees who holds the device, and there is nothing to compare (button **We are in the same room**).

| What an attacker tries | What happens | What protects Mary |
|---|---|---|
| Reads the message of Bob and copies the code | Nothing useful: the code locks a slot for Bob, it opens nothing | The code is not a secret |
| Replaces the code of Bob with their own | Without a check, Mary would fill a slot for the attacker | The words that Bob reads are not those that Mary sees |
| Poses as Bob: sends their own code, then calls Mary | **The 4 words match** | Only Mary: she hangs up and calls Bob at his usual number |
| Imitates the voice of Bob | Mary may be fooled | Calling the known number, asking something that only Bob knows, or meeting |
| Steals the phone of Bob before the call | They can make the invitation in his place and answer the call | The voice of Bob, a question, or meeting |

If Mary is fooled, the attacker can open what she ticked for this false Bob, and nothing else, once they have a copy of the new file. A file that was sent cannot be taken back: she removes this person, changes the passwords that they could see, saves and sends the new file.

The screen of the owner says it (`person.compare_intro`): "Call the person yourself, at a number you already had". A separate warning box and a box to tick ("I called a known number") were rejected: more to read, and a box is ticked without thinking.

### Choices made in the invitation screens

**Where a guest proves who they are (decided on 2026-12-20).** Bob wrote down his 6 words, sent the code and closed the page. Mary calls to compare the control words. In real tests, people opened the file again, pasted their passphrase in the first field and read "Wrong passphrase": the way through was a button "Start" that they did not connect with the call. So the lock screen now has **Open my vault**, then **I confirm my identity with the owner** with its two steps: **Send my invitation code** and **Prove my identity**. The second one asks for the 6 words and shows the 4 control words, then what happens next: open the new vault, and only then delete this file. Under them, **Show my invitation code** is the way back to the code. The code screen shows no control words. A wrong passphrase also points to **Prove my identity**, with the same text for everybody. Other solutions were rejected:

- Two buttons both called **Start**: Mary cannot say on the phone which one to press.
- A button or a screen that appears after the failure: one sentence in the message is enough, with Mary on the phone.
- The block of the guest first: it serves once, the vault is opened many times.
- Asking first "are you invited?": one more click for everybody, also on the day when the vault is really needed.

**The guest's screens (decided on 2026-12-20).** People do not read. **Send my invitation code** now leads straight to the 6 words: the screen that announced the whole story first is gone. The code screen keeps three short lines: send this code, close but keep this file, press **Prove my identity** when the owner calls. What happens to the new vault is said later, under the control words. No page has to stay open: Bob comes back three weeks later, types his 6 words and finds the same code and control words.

- **Trap: step 1 always draws a new passphrase.** A Bob who presses it again has two papers, and the code he already sent belongs to the first one. So the way back to the code is **Prove my identity**, then **Show my invitation code**. Rejected: a button "I already have my passphrase on paper" on the passphrase screen, one more choice to read before having any words.
- The passphrase screen of a guest has a **Back** button: without it, a press by mistake leaves only a reload.
- The check screen keeps its own warning (`invite.check_warning`), which repeats the shorter one of the passphrase screen (`invite.warning`).
- The hint "No passphrase yet?" names the button. It is inside the field on a computer and under it on a phone (`app.js`), where it would be cut off.
- On a computer, the check screen puts the cursor in the field. On a phone, only a returning guest gets that, because the keyboard hides the text.
- The vault version sits under the two blocks, outside of them. The pale blue stays for the control words only (spec I-09).

**Entries that nobody sees.** The vault of Mary has three entries: bank, phone, surprise. She adds Bob, her first beneficiary, and ticks only the bank. The save will be refused, because every entry needs at least one beneficiary who sees it. If she learned it only then, she would already have hung up. So the form lists the phone and the surprise before she adds Bob. She can still add him, then add Paul, who will see the other two, and save once. Two other solutions were rejected:

- Refusing to add Bob: Mary would have to show him the surprise, then untick it once Han is there.
- Saying nothing before the save.

**Adding is not saving.** Mary changed the password of the bank, then adds Bob and Han. **Add this beneficiary** only changes the opened vault, as for an entry, and **Save** writes one file with everything. The page then says to send it to Bob and Paul. It also names the people who already had a file and whose view changed, such as Anna when Mary gives her one more entry: `session.sent` in `app.js` keeps what each person sees in the last file, and the save compares. One button that adds and saves was rejected: the first of the two files would already be out of date, and the change of the bank would leave without Mary asking for it.

**Removing a person.** Mary removes Bob, the only one who sees the entry of the bank. The page says that the file Bob already has still opens, lists what he can see, and offers to give the bank to Paul in the same step (`askRemoval` in `app.js`). Nothing prevents Mary from removing Bob and choosing nobody: the save is then refused until the bank has a reader.

**Many people.** From 5 beneficiaries, the checkboxes of people go in a dropdown, and from 11 it has a search field (`peopleChoice` in `app.js`). The list of the browser with multiple choice was rejected: it is hard to use on a phone, and needs Ctrl+click on a PC. The "Beneficiaries" section is folded in the same way (`foldedPeople`): **Edit** and **Remove** appear on the chosen row only, and the form or the question is below the list. **Edit** changes the name and the entries (`askEdit`). While its form holds changes, **Save** and the other actions that draw the screen again are refused (`refusedForOpenForm`).

**Many entries.** Mary has 200 entries and gives Riri all those of the bank: she types "bank", then **Tick all**. From 5 entries, the entries of a person are in a list with a search on the titles, **Tick all** and **Untick all** on the rows shown, and **Show ticked only** (`entryChoice`). The vault screen has the same search, over a list of one line per entry with the chosen one below (`entryList`, 5 rows in sight: `ENTRY_ROWS_IN_SIGHT`). Categories were rejected for now: titles with a common start do the job.

**A pasted code.** Mary selects the code in a mail and takes a line break with it. The field drops what cannot be seen (blanks, dashes changed by mail programs) and shows the code in its normal form. Anything else is refused with the reason (`checkReceivedCode`), and so is a code that somebody of the vault already has (`code_holder` in the core). This is stricter than the reader of `docs/FORMAT-v1.md`, which keeps only letters and digits: the page is where a person can still fix the mistake.

**Two kinds of words.** The control words and the passphrase come from the same word list, so they must never look alike. The passphrase is in capital letters, in one line with hyphens, in a black frame, with a red warning. The control words are in small letters, numbered, each in its own blue shape, and the page says that they open nothing. Keep this difference in any new screen.

### Why a version is not always the real time

The version of a vault is the time of the device when the owner saves. Everyone relies on one rule: **the highest version is the newest file**. A wrong clock would break it. Here is an example with two devices:

1. On a PC that is on time, the owner saves on December 16, 2026 at 11:25:43. The version is `20261216_112543`.
2. The owner opens this file on an old phone found in a drawer. Its battery was empty and it has no network, so it believes that it is March 3, 2024.
3. The owner changes the password of the bank and saves. With the time of the phone, the version would be `20240303_091500`.

The newest file would look like the oldest one. A beneficiary who receives both would keep the highest version, and so **the old password**, and nobody would notice. The opposite mistake has the same effect: after one save on a device that is a year ahead, all the next files, saved at the right time, would look older. This is rare, but a vault must last for decades and go through old devices.

So `OwnerVault::save` compares the time of the device with the version of the opened file, or of the last save:

- The time of the device is later, the normal case: it becomes the version.
- The time of the device is the same or earlier: the version is the one of that file plus one second, here `20261216_112544`. The date is not the real one, but the order is right. Two saves in the same second follow this rule too.

When the device is more than one minute behind, the page also tells the owner to check its date (`is_clock_behind`). Below one minute it says nothing: two devices that are on time often differ by a few seconds.

Two other solutions were rejected:

- Doing the same without a message: the owner would not know that the clock is wrong.
- Refusing to save until the clock is right: after one save on a device set to 2031, the vault would be blocked until 2031.

One limit remains. A page knows only the file that it opened. If the owner opens the same old file twice on a device that is behind, the two new files can have the same version. The message about the clock is there to avoid this.

## How the encryption protects a vault

This chapter answers three questions: how the content is hidden in the HTML file, why this can be trusted, and how long somebody who stole a file would need to open it. The exact bytes are in [FORMAT-v1.md](FORMAT-v1.md).

### The page is not hidden, its content is

Anybody can open a vault file in a text editor and read the page, the program and the name of the owner. This is normal: the program is public anyway. The entries are in the same file as encrypted text, in the `kinlight-vault` element.

So the lock screen is not a door in front of readable data. The page has no "is the passphrase right?" test that a hacker could remove. Without a passphrase, the keys that decrypt the entries cannot be computed, and no change to the page helps.

### From the passphrase to an entry

Mary types her 6 words. The page then does this, on her device only:

| Step | What happens | Algorithm | Why |
|---|---|---|---|
| 1 | The 6 words and the salt of the vault become a 32-byte seed | Argon2id, 64 MiB of memory, 3 passes | Makes each guess slow and costly |
| 2 | The seed becomes a pair of keys, one secret and one public | X25519 | Lets Mary lock a slot for Bob without knowing his passphrase |
| 3 | The secret key opens the slot of this person | HPKE, with AES-256-GCM | One file, a different view for each person |
| 4 | The keys found in the slot open the entries | AES-256-GCM, one random key per entry | Bob cannot open an entry that is not shared with him |

Why these algorithms and not others:

- **Argon2id rather than PBKDF2.** PBKDF2 is older and needs almost no memory, so graphics cards try passphrases much faster against it.
- **X25519 rather than RSA.** Any 32-byte seed gives a key pair, so the same passphrase gives the same keys on every device without storing them. With RSA, searching for the two primes from a seed has no common standard procedure. The keys are also much shorter, which keeps the invitation code short.
- **AES-256-GCM rather than AES-CBC.** CBC alone does not detect that the content was changed.
- **HPKE rather than our own assembly.** It is a standard recipe to encrypt for a public key, so nothing has to be invented.

A **salt** is a random value stored in clear in the file. It is different for each vault, so a table of guesses computed for one vault is useless against another.

AES-256-GCM also detects changes. If one bit of an entry is modified, or if an entry is swapped with another one or with an older copy, it does not open.

### Why it can be trusted

- **Nothing is invented here.** The algorithms are public standards, studied by experts for years: Argon2id (RFC 9106), HPKE (RFC 9180), X25519 (RFC 7748), AES-256-GCM (NIST SP 800-38D). Kinlight only chooses the parameters and calls known Rust libraries, in one short file, `crypto.rs`.
- **The secret is the passphrase, not the method.** The code and the format are public. A hacker who knows everything about Kinlight still has to find the 6 words.
- **Nobody chooses a weak passphrase.** The page draws the 6 words at random.
- **Nothing leaves the device.** There is no server to attack, and a rule in `index.html` forbids the page to use the network.
- **It can be checked.** The tests compare our calls with published examples of Argon2id, AES-256-GCM and the X25519 key pair. Two decoders that share no code with the Rust crates, in JavaScript and in Rust, open the same sample vault.

What is missing, to say as clearly as the rest: **nobody independent has audited Kinlight yet**. A review comes after `0.1.0` and does not block it. About its libraries, [NCC Group reviewed](https://www.nccgroup.com/research/public-report-rustcrypto-aesgcm-and-chacha20pluspoly1305-implementation-review/) an earlier version of `aes-gcm` in 2020, and Cloudflare reviewed version 0.8 of `hpke`, which [has had no formal audit](https://github.com/rozbb/rust-hpke). We use later versions of both.

### How long to open a stolen file

A hacker finds the USB stick of Mary. They copy the file and try passphrases on their own machines, so nothing can block them after three mistakes. Only two things stop them: the number of possible passphrases, and the cost of each try.

**The number of passphrases.** 6 words from a list of 2048 give 2048^6 = 2^66, about 74 billion billion.

**The cost of a try.** We count 3,000 tries per second for one RTX 5090, a very fast graphics card. This is an estimate, not a measurement of Kinlight: [a test on this card](https://github.com/openwall/john/issues/5809) reached 11,465 tries per second with Argon2d, 3 passes and 16 MiB. Argon2id does nearly the same work, and Kinlight uses 4 times more memory, so we divide by 4 and round up.

**The result**, to find the passphrase of one given person:

| The hacker has | Average time | Time to try everything |
|---|---|---|
| 1 card | 390 million years | 780 million years |
| 1,000 cards | 390,000 years | 780,000 years |
| 1 million cards | 390 years | 780 years |

The formula is `2^66 / (3,000 x number of cards)` seconds, and half of it on average. At the 445 W measured in the same test, the average search uses about 1,600 TWh of electricity, however many cards share the work.

Three things change these numbers:

- **More people in the vault.** One try is tested against all the slots at almost no extra cost. If any passphrase will do, the average is `780 / (people + 1)` years with 1 million cards: about 160 years for Mary and 3 beneficiaries, 70 years for 10 people.
- **Faster hardware.** A stolen file can be kept for decades. With cards 1,000 times faster than today, 1 million of them would need about 5 months.
- **A paper that is partly read.** Each known word, with its place, divides the time by 2048. With one card, 3 missing words take at most 33 days, 2 missing words 23 minutes, 1 missing word less than a second.

For comparison, if people chose their own passphrase and it was among the billion most common ones, one card would find it in 4 days at most. This is why Kinlight imposes the 6 words.

Attacking the keys instead of the passphrase is much harder: an entry key is one of 2^256 random values, and the best known attack on X25519 needs about 2^128 operations.

### What the encryption does not protect against

A real hacker will not try 2^66 passphrases. They will look for an easier way:

- **The paper with the 6 words**, or a photo of it. File and passphrase must never be kept or sent together.
- **An infected device.** A program that records the keyboard or the screen sees the passphrase and the entries.
- **A fake page.** Somebody who can replace the file can replace the page with one that steals the passphrase. No page can prove that it is genuine (spec S-15).
- **A beneficiary.** They can copy what they see, and an old file keeps opening with their passphrase after they are removed.
- **Visible information.** The file shows the name of the owner, the save date, the number of people and entries, and their approximate size.
- **A future quantum computer.** With the file and the invitation code of Bob, a large one could open what Bob sees. None exists today. The file alone is not enough, because it does not contain his public key in clear.

If a file is stolen but no passphrase is, there is no emergency, but the file can be kept until hardware is faster: change the important passwords calmly. If a passphrase may be known too, the owner must quickly change the passwords stored in the entries that this person sees: a new vault does not close the stolen one.

## One file, nothing else

The application is one HTML file. It needs no server, no account and no network, and the page forbids the browser to load anything from it. The page holds no npm package and no third-party JavaScript: npm is only for the automated tests of the page, in `e2e/`. The engine has few direct dependencies, listed in the diagram.

<img src="assets/flow_07_source_to_file.webp" alt="From the source code to one HTML file: compile, assemble, dependencies and decoders" width="100%">

### Why a vault is about 1.2 MB

Because **every vault carries the whole program**. This is what lets it open offline in 20 years, with nothing to install.
The data of the owner is almost nothing in it. Measured on the sample vault (3 entries, `0.1.0-beta.5`), 1,236 KB in all:

| Part | Size | Share |
|---|---|---|
| **The Rust engine**, compiled to WebAssembly | 1,012 KB | **82%** |
| The code of the screens (`app.js`) | 92 KB | 7% |
| The "glue" between JavaScript and the engine | 76 KB | 6% |
| The texts of the interface | 21 KB | 2% |
| **The encrypted data** | 11 KB | **1%** |
| The style and the rest of the page | 24 KB | 2% |

Why the engine weighs so much:

- **WebAssembly** is Rust translated into a format that the browser runs. It holds the encryption (Argon2id, AES-GCM,
  the invitation), the reading of JSON and CSV, the word list of the passphrases, and the code of the Rust standard
  library that they use. The weight of each one was not measured.
- **It is written in Base64**, binary turned into text so that it fits in an HTML file. This adds one third: about
  760 KB become 1,012 KB.

## Use the engine from Rust

This is the whole life of a vault. `kinlight-core` reads no file and no clock: the caller provides the text of the vault and the save time.

```rust
use kinlight_core::{Entry, OwnerVault, Passphrase, PersonName, Unlocked, Vault};

fn main() -> kinlight_core::Result<()> {
    // The owner creates a vault and saves it once, still empty.
    let owner_pass = Passphrase::generate()?;
    let mut owner = OwnerVault::create(PersonName::new("Mary", "Poppins")?, &owner_pass)?;
    let first_file = owner.save("20261216_100000".parse()?)?;

    // Bob opens this file and gets a passphrase and an invitation code.
    let bob_pass = Passphrase::generate()?;
    let invitation = first_file.invite(&bob_pass)?;

    // The owner adds Bob, shares an entry with him, and saves again.
    let bob = owner.add_beneficiary(PersonName::new("Bob", "Razowski")?, invitation.code())?;
    let bank = owner.add_entry(Entry::new("Bank (SAMPLE)"))?;
    owner.set_visible(&bank, &bob, true)?;
    let json = owner.save("20261216_112543".parse()?)?.to_json();

    // Bob opens the new file.
    match Vault::from_json(&json)?.unlock(&bob_pass)? {
        Unlocked::Beneficiary(view) => println!("{} entries", view.entries().len()),
        Unlocked::Owner(_) => println!("this is the owner"),
    }
    Ok(())
}
```

To read the full API documentation in your browser:

```powershell
cargo doc --no-deps -p kinlight-core --open
```

## Where to read the code

Which layer does what, for each action of a person:

<img src="assets/flow_06_who_runs_what.webp" alt="Which code runs what: app.js, engine.js, kinlight-wasm, kinlight-core and the Rust libraries, for each action" width="100%">

All the source files below are in `crates/kinlight-core/src`. This order goes from the simplest to the most technical.

| File | What you find there |
|---|---|
| `lib.rs` | The list of public types |
| `entry.rs` | An entry and the name of a person |
| `limits.rs` | Every size limit, one constant each |
| `passphrase.rs` | Drawing and reading a passphrase |
| `owner.rs` | Everything the owner can do, and `save` |
| `import.rs` | Import of a CSV file: read it, say what an import would do, do it (`docs/archive/csv_import.md`) |
| `vault.rs` | Reading and writing the JSON, and `unlock` |
| `invitation.rs` | Invitation code and control words |
| `slot.rs` | The content of a slot once decrypted |
| `crypto.rs` | The only file that calls the encryption and key derivation libraries (`invitation.rs` also hashes with SHA-256) |
| `error.rs`, `id.rs`, `words.rs` | Errors, identifiers and save time, word list |

The command-line decoder is in `crates/kinlight-cli/src`:

| File | What you find there |
|---|---|
| `main.rs` | Command line, passphrase input, warnings |
| `source.rs` | Finding the vault in an HTML or JSON file, and the error messages |
| `render.rs` | Printing what the person can see |

The browser side has three parts:

| Folder | What you find there |
|---|---|
| `web` | The page: HTML template, style, texts, screens (`app.js`) and the code that runs the engine (`engine.js`) |
| `crates/kinlight-wasm/src` | The classes that JavaScript sees. They only translate: every rule stays in `kinlight-core` |
| `xtask/src` | The `dist` task: `engine.rs` compiles the WebAssembly, `page.rs` puts everything into one file |

The page never touches the vault itself. `app.js` sends each request to `engine.js`, which runs in a Web Worker because opening a vault is slow on purpose. If a browser refuses the worker, the page runs the same code itself.

### How the owner edits

The engine keeps the opened `OwnerVault` in the worker, with the changes that are not saved yet. The page only has a copy of the entries, to show them. Each change goes to the engine first (`putEntry`, `removeEntry`, `setVisible`, `addBeneficiary`, `editBeneficiary`, `removeBeneficiary`, `acceptLoss`; `checkCode` changes nothing). **Lock** frees the vault in the engine and removes every entry from the page.

In `app.js`, `session` describes the opened vault. `session.changed` says that something is not saved: it shows the banner, and `hasUnsavedWork` also looks at the open form, of an entry, of a new beneficiary or of an edited one (`session.editing`). Both are used to warn before **Lock** and before the page is closed or reloaded. A phone can close a page in the background without this warning.

### How the vault locks by itself

The rule is E-07 of the spec; the section "automatic lock" of `app.js` holds it, and `IDLE_LOCK_MINUTES` is the delay.
To change it, also change the spec, `website/guide/en/qa.md` and the two durations of `e2e/tests/idle.spec.js`. The page compares the time of the clock with the time of the last click, key, touch or scroll. It does not
count seconds: a browser slows or stops the timers of a tab in the background, and a computer that sleeps stops them.
For the same reason, the first move after a long time checks the delay before it counts as activity.

What happens depends on the screen (`leaveIdleScreen`). A vault with nothing to lose is locked. A vault with changes
(`hasUnsavedWork`) is only hidden: the class `veiled` keeps every screen as it is, out of sight, and `isOwnerPassphrase`
in the engine checks the passphrase without opening the vault again. The secrets stay in memory meanwhile, which is
accepted: this protects from someone who passes by.

### How a CSV file is imported

The page reads the bytes of the file and gives them to the engine (`readCsv`), which keeps the table in the worker. The
page receives the first two lines only, to show the columns. `previewCsv` asks what an import would do, without doing
it. `importCsv` computes this again, then does it. `closeCsv`, and **Lock**, drop the table. Every rule is in
`import.rs` of the core (`docs/archive/csv_import.md`). The address of the guide page about CSV files is written in
`app.js` and saved in every vault: never move that page.

### How one screen serves the owner and the guest

Both get a passphrase, write it down and type it back, so they share the `setup-screen` of `index.html`. `FLOWS` in `app.js` gives the texts that differ, for three cases: `create` (the owner), `invite` (a guest) and `prove` (a returning guest, who gets the control words and can see the code again). In the last case the page did not draw the passphrase, so it cannot check it: a wrong word that is in the word list gives another code, without any error.

### Why the page reopens the last saved vault

Saving writes a new file, but the open page is still the old one, with the old vault inside. Without care, this would happen:

1. The owner changes a password and saves. The new file is right.
2. The owner locks the vault, then types the passphrase again in the same page.
3. The page opens the vault that it contains: the old one. The change seems to be lost.
4. The owner changes something else and saves. This file is the newest, but it has the old password. **The first change is really lost.**

So the page keeps the last saved vault in memory, still encrypted, and opens this one after a lock (`vaultJson` in `app.js`). The lock screen shows its version. The other solution was to refuse to open the page again and to ask for the new file. It was rejected because finding a file again is hard on a phone.

One limit remains: a page that is reloaded, or opened again from the old file, shows the old vault, because a page cannot change its own file. This is why the message after a save names the file that is replaced.

### How a vault gets a newer page

A file keeps the page it was saved with, so a fix never reaches it by "Save". The creator file therefore offers
"Update a vault I already have" (spec A-10, reasons in `docs/archive/update_vault.md`).

<img src="assets/flow_09_update_vault.webp" alt="Update a vault: only the vault is taken from the old file, the page comes from the new creator" width="100%">

- `readOldFile` in `app.js` parses the chosen file with `DOMParser`, which runs nothing and loads nothing, and takes
  three texts: the vault block, the owner name (shown only) and the program version (compared only). **Never put a
  node of this document in the page.** The page that "Save" copies is the one of the creator.
- A file is refused when its program version is higher (`isNewerProgram`), when the core cannot read it, or when its
  format revision is higher (`Vault::is_newer`).
- Until the first save, the page is in update mode: `update` for the lock screen, `session.update` for the open vault.
  Only the owner passphrase goes further. The vault counts as not saved.
- After the first save, `updatedFile` holds the name of the last file: the name of the page is the creator, not the
  file that the next save replaces.

When you add a field to the vault, increase `FORMAT_REVISION` in the core.

### How a file is written

A vault file is always written by the page that is open. The first statement of `app.js` copies the page before anything changes it. `vaultFile` puts a new vault in this copy, with the name of its owner in the `kinlight-owner` element, and `download` gives the result to the person. Keep this copy first: a change made to the page before it would end up in every saved file.

The vault element of a blank page holds `null`. This is the only value that shows the creation screen. An empty, cut or missing vault is a damaged one, and the page says so when the person tries to open it.

To understand the behavior quickly, start with `crates/kinlight-core/tests/vault.rs`. Each test is a short story, such as `removed_beneficiary_cannot_open_the_next_file`.

## Tests

There are two families of tests:

| Family | What it runs | State |
|---|---|---|
| Rust and decoder | The engine, the command-line decoder, the assembly of the file, the sample vault. No browser | Written |
| Page (end to end) | The built HTML file, in real browsers | Nine scenarios written, more to come |

### Rust and decoder

| Command | What it checks |
|---|---|
| `cargo test --workspace` | Everything in Rust |
| `cargo test -p kinlight-core --test vault` | The life of a vault, through the public API |
| `cargo test -p kinlight-core --test vectors` | The committed sample vault still opens |
| `cargo test -p kinlight-core --test witness` | Files made by earlier versions still open and save, see [The witness vaults](#the-witness-vaults) |
| `cargo test -p kinlight-cli` | The command-line decoder, run on the sample vault |
| `cargo test -p kinlight-wasm` | The classes given to JavaScript, run natively |
| `cargo test -p xtask` | The assembly of the HTML file |
| `node test-vectors/v1/js/decode.mjs` | A decoder that shares no code with the Rust crates agrees with them |
| `cargo run`, from `test-vectors/v1/rust` | The same, for a decoder in Rust that is a project of its own |

To run one test, add part of its name: `cargo test -p kinlight-core --test vault removed`.

Before each commit, these four commands must succeed:

```powershell
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
node test-vectors/v1/js/decode.mjs
```

### The page

**Today** nine scenarios are written: Bob opens the sample vault, the whole story from the blank page to the new file that Bob opens, Mary edits then removes Bob in a vault of 5 entries, HTML pasted in every field stays text, a text above its limit is refused without being cut, Mary imports a CSV file, an idle page locks, hides or forgets what it shows, a page with a second language follows the browser and can be changed, and today's page updates the witness vaults of earlier versions. The later ones (issue #6) are not: after a change in `web`, still build the file with `xtask` and try it in a browser, with a vault and without one. The reasons and the rejected options are in [page_tests.md](archive/page_tests.md).

New to these tests? Start with [e2e/README.md](../e2e/README.md).

| File of `e2e/` | What you find there |
|---|---|
| `playwright.config.js` | The four configurations and the rules of a run |
| `build-pages.js` | Builds the two pages before the tests |
| `tests/kinlight.js` | What the scenarios share: texts, sample people, typing a passphrase |
| `tests/*.spec.js` | One scenario per file |

**What a page test is.** A program that plays the user: it opens the built file, clicks, types, reads what is shown and compares. It has three parts: set up the situation, do what the user does, state what must be true. Example: open a vault with 5 entries and a beneficiary, press "Edit" on this person, expect their form on the screen. With 4 entries, this test would miss a bug that happened.

**Tools.** [Playwright](https://playwright.dev) drives the browser and waits by itself for what appears. The tests are written in JavaScript, in the folder `e2e/`, which has its own `package.json`. npm is for these tests only: the page holds no npm package, and it does not change for the tests.

**Once**, with Rust, the WebAssembly target and Node.js installed (see "Get started"):

```powershell
cd e2e
npm ci                   # the packages, at the recorded versions
npx playwright install   # Chromium, Firefox and WebKit
```

**Then**, from `e2e/`:

```powershell
npx playwright test                              # everything
npx playwright test --project=chromium-computer  # one configuration
npx playwright test --ui                         # a window that shows each step
```

The test command builds the two pages with `xtask` before it starts, so it never tests an old file. With `--ui`, the pages are built when the window opens: after a change in `web`, close it and start again.

Each scenario runs in four configurations: Chromium on a computer, Chromium as a phone (360 px, touch), Firefox and WebKit on a computer. An emulated phone is not a phone, and WebKit is not Safari: a real phone and a real Mac are still tried by hand.

The browsers are installed outside the repository. `node_modules` stays in `e2e/`, ignored by git. Results go to the temporary folder of the system, and are not kept: after a failure, Playwright writes there a copy of the screen, with what was typed in its fields.

On GitHub, the same tests run on Windows and Linux, after the other checks. No report is kept there: read the log, then run the failed test at home.

**A test that fails now and then** is a bug, in the test or in the page. Tests are never retried automatically. Run it many times to reproduce it (`npx playwright test --repeat-each=20`) and fix the cause, without a fixed pause: wait for something visible. If it cannot be fixed at once, mark it `test.fixme` and open a GitHub issue.

**Passphrases never appear in the output**, even the fake ones: the error of Playwright quotes what it types. Type them only with the function made for it, never assert the value of a secret field, and record no trace in the CI.

### The witness vaults

**Why.** An owner creates a vault, keeps the file for years, then one day opens it or updates it with a newer Kinlight.
If a change broke this, we must learn it from a test, not from a family. A **witness** is a vault file made by one
version of Kinlight, kept in the repository and **never changed again**. Every later version is tested against it.

It is not the sample vault of `test-vectors/v1`:

| | Sample vault (`test-vectors/v1`) | Witness (`test-vectors/witness`) |
|---|---|---|
| Holds | The encrypted JSON | The whole HTML file, as a person receives it |
| When the format changes | Created again | Left as it is, another one is added |
| Answers | Does the code still match the documented format? | Can today's code still use yesterday's files? |

**Where.**

```text
test-vectors/witness/
  0.1.0-beta.6/            the version that made the file
    witness.html           page and vault
    witness.expected.json  passphrases (public test values) and what each person sees
```

The vault is small and holds each case that can break once: an owner, two beneficiaries who see different entries, a
third one (Zoë) who sees nothing, an entry with every field filled, one with accents, emoji, quotation marks and `<b>`,
one with a long procedure, one with a title only.

**What is checked**, for every folder found (a new witness needs no new test):

| Test | What it does | Where |
|---|---|---|
| Open | Takes the vault out of the old file; each person sees the same entries, and the invitation codes are the same | `crates/kinlight-core/tests/witness.rs` |
| Save | The owner saves it again with today's engine; nothing is lost | same file |
| Update | Today's creator page takes the old file ("Update a vault I already have"), saves it, and each person opens the new one | `e2e/tests/witness.spec.js` |

Only the fields that the witness knew are compared: a field added later is empty in an old vault, which is correct.

**When it runs.** With `cargo test --workspace` and with the page tests, so before each commit and on GitHub at each
push and pull request. Nothing special to start:

```powershell
cargo test -p kinlight-core --test witness
cd e2e; npx playwright test witness; cd ..
```

**When it fails,** the code is wrong, not the witness. Fix the code. Never create a witness again to make a test pass.

**When to add one:** at release `0.1.0`, then at each release that adds a field to the format (`FORMAT_REVISION`), or
creates a new format such as `kinlight-v2` (the `v1` witnesses stay and are still tested). If a new format has to
convert an old vault, that conversion needs its own test.

**How to add one.** First make the example `make_witness.rs` fill what is new. Then, from the root, with the version of
`Cargo.toml`:

```powershell
$folder = "test-vectors/witness/0.1.0"
cargo run -p kinlight-core --example make_witness -- $folder   # refuses a folder that exists
$page = cargo run -p xtask -- dist "$folder/witness.vault.json"
Copy-Item $page "$folder/witness.html"
Remove-Item "$folder/witness.vault.json"                       # it is inside the page now
```

For a version already tagged, the page must come from the tag. Replace the line `$page = ...` with:

```powershell
$source = "$env:TEMP\kinlight_witness\source"
git worktree add $source v0.1.0-beta.6
Copy-Item "$folder/witness.vault.json" $source
Push-Location $source
$page = cargo run -p xtask -- dist witness.vault.json
Pop-Location
```

After the copy, `git worktree remove --force $source`. A `.gitattributes` rule stops git from changing the line ends
of these files.

### What is still tried by hand

No test says whether a screen is understood or pleasant, or whether a saved file is found again on a phone.

**Before each tag that changes `web/`:**

- On a PC, open the file with a double click.
- On a phone, open a vault received as an attachment, save it, and find the new file again.
- Look at the screens that changed.

**Before the beta:** a real Firefox, several phones, the message shown on an iPhone, and tries with real people. **Before `0.1.0`:** Safari on a real Mac.

**Every bug found by hand gets a test**, when a test can see it.

### What GitHub checks

Two workflows in `.github/workflows` check the code. They run on a push to `main`, on a pull request and by hand.

| Workflow | What it does |
|---|---|
| `checks.yml` | On Windows and Linux, with the latest stable Rust and Node.js LTS: the four commands above, the Rust decoder (format, lints, run), then the blank page, the page with the sample vault and the tests of the page. A third job, on Linux, runs the tests, both decoders and both builds with the minimum versions |
| `audit.yml` | `cargo audit`: known flaws in the dependencies, of the workspace and of the Rust decoder. It also runs once a week |

A red run warns and blocks nothing. Compiled dependencies and `cargo-audit` are cached between runs. The built pages are thrown away. The workflows only use the official actions of GitHub, with a read-only token, except for `release.yml` (see "Releases"). The reasons are in `docs/archive/decisions_from_status.md`, "CI".

The minimum versions are written in three places, to change together: "Get started", `rust-version` in `Cargo.toml` and the "minimum" job of `checks.yml`.

### When a sample vault test fails

It means that the file format changed, and that vaults already saved may no longer open. This is almost always a bug to fix in the code. If the change is intended, update `docs/FORMAT-v1.md` and both independent decoders, then create a new sample:

```powershell
cargo run -p kinlight-core --example make_test_vectors -- test-vectors/v1
```

One run writes the same sample in three places: `v1/` for the tests of Kinlight, `v1/js/` and `v1/rust/`
so that each decoder runs on its own. A new format gets its own folder, such as `test-vectors/v2/`: `v1/`
is then frozen, and the CI runs the decoders of the current format only.

From release `0.1.0`, the `kinlight-v1` format must not change any more (see "Versioning").

## The user guide

For the people who use Kinlight, in `website/`: a Jekyll site (the user guide in `website/guide/`, the online assistants in `website/assistants/`) published by GitHub Pages
(`.github/workflows/pages.yml`). Files, images and local preview: [website/README.md](../website/README.md).

- `website/guide/en/roadmap.md` ("What may come next") is a shorter copy of [open/ROADMAP.md](open/ROADMAP.md), without version
  numbers or dates: keep it in step by hand.
- The words of the interface are copied by hand: after a change in `web/strings.en-US.json` or
  `web/strings.fr-FR.json`, search the guide.
- The guide is in English and in French (`website/guide/en/`, `website/guide/fr/`): change both in the same commit. No check holds it, the
  French page only shows a banner. How to translate: [LOCALIZATION.md](LOCALIZATION.md).
- A link that takes the reader away in the middle of steps (download, advice) opens a new tab:
  `{:target="_blank" rel="noopener"}`.
- A link to a title (`#owner`) needs the same name in every language: a translated title carries `{: #owner}`.
- After a change of screen or of version, run `npm run shots` in `e2e/`. It plays the story of Mary and Bob with
  `e2e/guide/shots.spec.js` and writes `website/guide/<language>/images/auto/`, in English and in each language that has screens
  and a guide (`e2e/guide/languages.js`). The story is played on a phone and on a computer; `ON_A_COMPUTER` in the script says which pictures come from the computer (`wide=true` in the page). It is not a test, and `npx playwright test` leaves it out.
- The drawings come from `docs/assets/guide_art.mjs` (`node docs/assets/guide_art.mjs`), which writes
  `website/assets/art/`. They are original: never take an image from the web.

### Languages and online assistants

Why: an online assistant helps the owner decide what to write in the vault, and people we do not know must be able to
add one, or a translation, by adding files only. Writing an assistant, the tour and its decision tree:
[ASSISTANTS.md](ASSISTANTS.md). Decisions, with examples and rejected options: [open/assistants.md](open/assistants.md).
Some assistants still hold fake content, to test the layout.

One rule: **a thing is a folder, and inside it there is one folder per language**, English included. So a translator
copies `en` to `pl` and changes no link: every language is at the same depth. The user guide and the assistants have the
same shape.

```text
website/
  _data/i18n/<code>.yml       a language of the site: its name, the menu, the categories, the words of the screenshots
  _data/categories.yml        the tree of the assistants: families and categories
  _includes/lang.html         the language of a page, read from the folder named after a language
  index.html, 404.html        the entry of the site; a missing translation is sent to English
  guide/<code>/               en, fr: the pages, images/auto/, images/manual/
  assets/                     style, icon, drawings without words
  assistants/
    template_assistant.md     what a contributor copies, not published
    assets/                   working files: the drawio of the decision tree of the tour
    <code>/index.md, tour.md  the list and the 360 degree tour
    <code>/<subject_provider>/  one assistant: index.md, images/
```

- **The tree** is `_data/categories.yml`: families, then categories, each with a `level` (`start`, `important`,
  `later`), in the order in which a loved one needs them. It covers what is digital only: an account, a device or a
  file. The words (names, levels, one hint per category) are in `_data/i18n/<code>.yml`, so a new category is one
  line in the tree and two lines per language. The level shows as a colored dot **and** a word, because some readers
  do not tell red from green, and paper may be black and white.
- **The 360 degree tour** shows the whole tree, empty categories included, with a drawing per family
  (`assets/art/family-<family>.svg`, written by `docs/assets/guide_art.mjs`) and the hint of each category: reading
  it must give ideas. The list shows only what holds an assistant, without drawings and hints.
- **Nothing is registered.** Jekyll walks all the pages: an assistant is a page under `assistants/en/` with a `category`,
  and a language of the site is a file in `_data/i18n/` and a folder of pages. `_includes/assistant_list.html` builds the list.
- **The language of a page** comes from its path: a folder named after a language. The English page is the same path
  with `en` in its place. A contributor writes no `lang`, no layout and no path to the style sheet: the layout
  computes the way back to the root from the address.
- **The header** (logo, name, list of languages) is drawn as the first screen of the vault, with its sizes copied in
  `assets/style.css`. It has its own line so that the menu keeps the whole width: with a longer language than English,
  the list beside the menu cut the words on a phone. The logo is not a link, and the header is not printed.
- **The list of languages** is the only part that needs a script (end of `_layouts/default.html`). It follows the
  browser and remembers a choice. A page without translation stays in English: a link to it gets `404.html`, whose
  script loads the `en` one.
- **A screenshot** is taken from the folder of the language of the page when it is there, else from `en`
  (`_includes/shot.html`). When the browser forbids storage, it
  does not move by itself, else English could not be chosen.
- **An image of an assistant** works the same way (`_includes/pic.html`): a translator copies no image, only the ones
  made again. A missing English image is not detected.
- **A translation behind English** says so: its `translated_from` holds the `last_modified_date` of the English page it
  was made from, and the layout shows a banner when the two differ.
- **`last_modified_date`** is filled by `.githooks/pre-commit` for every staged page of `website/` that has the line. Turn
  it on once per clone: `git config core.hooksPath .githooks`. A translation committed with its English page also gets
  that date as `translated_from`.
- **Not done yet:** no check of pull requests. A wrong `category` puts the assistant under "Not sorted" at the bottom
  of the list; a forgotten date is not seen.

### Which address is written in the vault

**One site, two addresses:**

- `https://www.40tude.fr/kinlight/`: the domain of the author;
- `https://40tude.github.io/kinlight/`: the address given by GitHub. Today it forwards to the first one, as mail is
  forwarded to a new home.

**The only question is which one is written in the vault file.** Once a file is sent, it cannot be changed.

Example: in 5 years the author stops paying for `40tude.fr` and removes it from the GitHub settings. A beneficiary
opens their old vault and clicks the link.

| Written in the file | What the beneficiary sees |
|---|---|
| `www.40tude.fr/kinlight/` | an error, or the site of somebody else |
| `40tude.github.io/kinlight/` | the guide |

So the file holds `https://40tude.github.io/kinlight/`, in `web/index.html`, under the first screen. **Do not replace
it with the address that the browser shows.** It still depends on the names of the GitHub account and of the
repository: settle them before `0.1.0`.

### Is there a newer version?

Decided on 2026-12-24. Example: Mary creates her vault with `0.1.0-alpha.12`. Six months later a bug is fixed. Her file
cannot know it, and she does not think of looking on GitHub.

- Under the version of the program, on the first screen, the link "Is there a newer version of Kinlight?" leads to
  `https://40tude.github.io/kinlight/guide/en/version.html?v=<program version>`.
- **The file checks nothing by itself.** The person clicks. The rule that forbids every network request stays.
- **A page of the guide in the middle** (`website/guide/en/version.md`), not a direct link to the releases: the address in a sent
  file never changes, but this page can. It says in plain words what to do, then links to `releases/latest`.
- **The program version is in the address.** The page shows it, so nobody has to go back to read it. One day the page
  can warn the people who run a version with a serious flaw. It had to be there from the start: a sent file cannot add
  it. GitHub learns this number, nothing else about the vault.
- **The page holds no latest number** and never says "up to date": a forgotten update would mislead.
- **Publish the page before a release that holds the link**, or the link leads to an error.
- Like the guide link, it depends on the names of the account and of the repository: GitHub redirects `github.com` links
  after a rename, not `github.io` sites.

Rejected: a check by the file, at opening or with a button (needs the network, and a flaw would have a way out); a
direct link to the releases; a page that shows the latest number; "Check for a newer version" (read as the version of
the vault); the word "Kinlight Engine" (not a plain word, a third word next to "vault" and "file").

## Versioning

Decided on 2026-12-21. Kinlight follows [Semantic Versioning](https://semver.org), with a 0.x phase before `1.0.0`.

### Three numbers, not to be mixed

| Number | Example | Says | Where |
|---|---|---|---|
| Version of the program | `0.1.0-alpha.8` | Which Kinlight this is | `version` in `[workspace.package]` of `Cargo.toml`, then the git tag `v0.1.0-alpha.8` |
| Format of the file | `kinlight-v1` | Which files a program can read | Inside every vault, `docs/FORMAT-v1.md` |
| Version of the content | `20261216_112543` | Which save is the newest | Inside every vault and in its file name |

"V(-1)", "V0" and "V1" name the generations of the project (and `kinlight-v1` the format): they are not release numbers.

### The scheme

| Version | Meaning |
|---|---|
| `0.1.0-alpha.N` | Alphas on the way to the first release. Fake data only. The counter goes on from the first alpha |
| `0.1.0-beta.N` | Betas on the way to the same release. Fake data only, given to people whom nobody helps |
| `0.1.0` | The first release. Real data is allowed, so the format is frozen: fields may be added, none is removed |
| `0.2.0`, `0.3.0`, up to `0.99.0` | One minor version per main feature of `docs/open/ROADMAP.md` |
| `0.3.1` | A fix only, no new feature |
| `1.0.0` | A promise, defined by criteria written in `docs/open/ROADMAP.md`. It is not the first release |

A suffix says which release the program leads to: `0.1.0-alpha.8` is an alpha of `0.1.0`. Numbers compare as numbers, so `0.10.0` comes after `0.9.0`.

### Rules

- The version is written once, in `Cargo.toml`. It is the version being prepared. Change it before the commit that you tag, and run `cargo build --workspace` so that `Cargo.lock` follows.
- A tag is the name of the version with a `v` in front, on the commit that carries it. Tags are annotated.
- Each tag has a line in the log of `docs/STATUS.md`, later moved to `docs/archive/log_from_status.md`.

```powershell
git tag -a v0.1.0-alpha.12 -m "alpha.12: what changed in one line"
git push origin v0.1.0-alpha.12
```

Pushing a tag prepares a release, see "Releases".

### Example

Mary's friend asks which Kinlight he has. The page shows `0.1.0-beta.2`: a beta of the first release, so fake data only. After the first release, `0.1.0`, a page showing `0.4.0` has the four features that came after it. The number is under the first screen: `xtask` writes the version of the workspace in the page, and the page adds "Test version. Do not store real passwords." as long as the number has a suffix.

### Rejected

- **`YY.MM` (26.12, 27.04).** It needs a release calendar, and there is none, and there will not be one.
- **A plain counter (1, 2, 3).** It says neither the stage nor the size of the change.
- **Calling the first release `1.0.0`.** It would be presumptuous: `1.0.0` has to be earned.

### Old tags

On 2026-12-21, `v1.0.0-alpha.1` to `v1.0.0-alpha.7` became `v0.1.0-alpha.1` to `v0.1.0-alpha.7`, on the same commits. They were named for the first release when the project did not have this scheme. `proto-v-1` and `proto-v0` stay as they are: they are prototypes, not releases.

## Releases

People download `kinlight_creator.html` from the [releases](https://github.com/40tude/kinlight/releases) of GitHub. It is the only official place (spec S-15).

### How to release

1. In `Cargo.toml`, set the version. Run `cargo build --workspace`, commit, push `main` and wait for the checks to be green.
2. Tag and push the tag (see "Versioning", "Rules"). `release.yml` starts.
3. On GitHub, under "Releases", a **draft** appears after a few minutes. Only you see it.
4. Download `kinlight_creator.html` from the draft. Open it on a PC and on a phone, and create a test vault.
5. Press the pencil of the draft, then **Publish release**. Leave "Set as a pre-release" unticked.

A draft that you do not want to publish can stay a draft, or be deleted.

**If the workflow fails,** nothing is published. It refuses a tag that does not match the version of `Cargo.toml`, and a release text that still holds `REPORT_ADDRESS` instead of the e-mail address. Fix on `main`, then tag the next number: a pushed tag is not moved.

The release text is `.github/release-notes.md`. The workflow adds the checksum at the end. To compare a downloaded file with it:

```powershell
Get-FileHash .\kinlight_creator.html
```

The release text also gives the commands for macOS and Linux. It gives none for phones: Android has no tool built in, and Kinlight does not work on an iPhone or iPad.

### The address for problem reports

The address is `kinlight.help@gmail.com`, created on 2026-12-24. This checklist creates such an address and forwards it to your own mailbox, `<you>@gmail.com` here. **Never write your own address in the repository:** it is public. Screen names may change.

**Create the account, through Gmail**

Go through **Gmail** (the Gmail app on the phone, or [gmail.com](https://www.google.com/gmail/about/) in a private window), not through the sign-up page of a Google account. That page can create an account **without** a mailbox.

- [ ] Start "Create an account", for personal use.
- [ ] First name: `Kinlight`, no last name. People see this name when you answer.
- [ ] Date of birth.
- [ ] On the screen that creates a Gmail address, choose to create your own, and type the name. This screen is also the only way to know whether the name is free: "That username is taken" means no. A Gmail name is never given again, even after its account is deleted, and dots do not count (`kin.light` is `kinlight`).
- [ ] Finish the form, with a strong password kept in your password manager.

**Wrong path, close the window:** a screen asks for an e-mail address or a phone number that you already own, or shows an identifier ending in `@id.gle`.

With Outlook instead of Gmail, create the address at [signup.live.com](https://signup.live.com).

**Protect the account**

- [ ] Turn on two-step verification.
- [ ] As a recovery address, give `<you>@gmail.com` (it is not shown to the people who write).

**Forward, for a Gmail address** ([help](https://support.google.com/mail/answer/10957?hl=en)), signed in as the **new** account, on a computer:

- [ ] Settings, "See all settings", "Forwarding and POP/IMAP", "Add a forwarding address": `<you>@gmail.com`.
- [ ] In your own mailbox, open the message from Google and confirm.
- [ ] Back in the new account, reload the page, choose "Forward a copy of incoming mail to", keep the Gmail copy, "Save Changes".

**Forward, for an Outlook address** ([help](https://support.microsoft.com/en-us/outlook/turn-on-or-off-automatic-forwarding-in-outlook-com)), signed in as the **new** account:

- [ ] Settings, "Mail", "Forwarding": enable it, enter `<you>@gmail.com`, tick the option that keeps a copy, save.

**Check**

- [ ] From a third address, send a message to the new address. It arrives in your mailbox. Look in the spam folder too.
- [ ] **Answer from the new account, not from your own mailbox:** an answer sent from your mailbox shows your own address. On a phone with both accounts in the Gmail app, the message is in both: open the one in the Kinlight mailbox and check the "From" field.
- [ ] Gmail does not forward spam: look at the spam folder of the new account from time to time.
- [ ] Sign in to the new account at least once a year. Google and Microsoft may delete an account unused for two years.
- [ ] If the address changes, change it in `.github/release-notes.md`, `website/guide/en/qa.md` and here.

### Why it is done this way

Decided on 2026-12-24. The full text, with examples and rejected options, is in [decisions_from_status.md](archive/decisions_from_status.md).

- **GitHub builds the file, not your PC.** It is built from a clean copy of one commit. A change that you did not commit cannot slip into it, and there is no build command to remember.
- **A draft first.** The file that you try is exactly the file that people get.
- **`contents: write`.** A workflow runs on a machine of GitHub, which gets a temporary key to the repository. `read` lets it read the code. `write` also lets it change things: create a release, but also change code or tags. GitHub has no key for releases only. So only one job has it, the one that creates the draft. It starts on a tag only, never on a pull request, and runs no code of the project: the file is built by another job, which can only read.
- **SHA-256 in the release text.** A fingerprint of the file. Few people check it. It does not protect against somebody who takes over the GitHub account.
- **Not marked "Pre-release".** The link `releases/latest`, used by the guide and the README, skips pre-releases.

## Common tasks

**Change a limit.** Change its constant in `crates/kinlight-core/src/limits.rs`, then the spec (F-50) and `docs/STATUS.md`. The page gets the value from the engine (`limits` in `engine.js`) and no text holds a number. The Rust tests follow the constants; `e2e/tests/limits.spec.js` writes the values of the first name and of the notes. A limit applies to what is written, so an older vault stays readable, except `MAX_BENEFICIARIES`, which a reader also checks: never lower it.

**Add a limit.** Add its constant to `limits.rs`, check it where the value is written (never where a vault is read), add it to `crates/kinlight-wasm/src/limits.rs` and to `limits` in `engine.js`. For a text field, `data-limit="name"` on the field gives its count.

**Add a field to an entry.** Never remove a field, and go through every step:

1. `crates/kinlight-core`: add it to the `Entry` struct in `entry.rs`, with `#[serde(default)]` so that older vaults still open, and to its `new` function. Give it a limit (see above). Increase `FORMAT_REVISION` in `lib.rs`.
2. `crates/kinlight-wasm/src/entry.rs`: add its getter and setter.
3. `web/engine.js`: add it to the list of fields in `putEntry`, and to `readEntry`. **A field forgotten here is erased when the owner edits an entry in the page.**
4. `web`: add it to `ENTRY_FIELDS` and `entryCard` in `app.js`, to the form in `index.html`, and its label to `strings.en-US.json`.
5. Update `docs/FORMAT-v1.md`, `render.rs` in `kinlight-cli`, the two decoders of `test-vectors` if they have to know the field, the example that creates the sample vault, and the tests.
6. In `make_witness.rs`, fill the new field, and add a witness at the next release (see
   [The witness vaults](#the-witness-vaults)).

**Add an action for the owner.** Add a method to `OwnerVault` in `owner.rs`, and a test in `tests/vault.rs`. To use it in the page, add the matching method in `crates/kinlight-wasm/src/owner.rs`, then an operation in `web/engine.js` that calls it, and in `app.js` the screen that sends the request with `askEngine`.

**Show a text in the page.** Add it to `web/strings.en-US.json` under a key such as `unlock.open`. Then use `data-text="unlock.open"` in the HTML or `text("unlock.open")` in JavaScript. A text may mark words in bold with two asterisks on each side, such as `**secret**`: the page builds the bold element itself, never HTML. `data-placeholder="key"` fills the hint of a field. Never write a visible text anywhere else. The build fails when a key is missing or no longer used.

**Translate the page.** `web/strings.<code>.json` adds a language: the build finds it (`xtask/src/strings.rs`), and no list of languages exists elsewhere, so removing one is deleting its file. Each key holds `en`, the English text it was translated from, and `text`. A translation that is missing or behind the English one is left out of the file, which shows English there; the build prints a warning, or fails for French. A text that counts something has one sentence per form of `Intl.PluralRules`, with `count` given as a number. For translators and reviewers: [LOCALIZATION.md](LOCALIZATION.md). Decisions: [open/localization.md](open/localization.md).

**Show an error to the user.** Use the `is_*` methods of `Error`, such as `is_wrong_passphrase`. Do not show the text of the error: it is meant for developers. `explain` in the `source.rs` file of `kinlight-cli` is an example. The page receives a code instead, such as `wrong_passphrase`, and `app.js` gives the text of each code.

## Rules that protect users

- Never commit a real vault. Use fake data only, in samples (`test-vectors/`, `prototypes/`), tests (`e2e/` and the Rust tests) and docs.
- Never print or log a passphrase or decrypted content, even in a test. One exception: a failed test may show the titles and texts of the sample data, which are public in this repository. Never a passphrase.
- Do not write your own cryptography. If `crypto.rs` is not enough, discuss it first.
- A wrong passphrase gives one message, always the same, whatever was typed. In the page, it advises to check that there is no space before or after the passphrase. It says nothing else about the expected form, and the input is never trimmed: a space stays an error.
- The page never uses the network, and a rule in `index.html` forbids it. Do not relax this rule. It allows images
  written in the file itself (`img-src data:`), for the icon: nothing is fetched. The same drawing is in
  `web/index.html` and in `website/assets/`, each time as an SVG and as a 64 pixel PNG for the browsers that show no
  SVG icon (Safari before version 26): change the four.
- Put decrypted content in the page as text, never as HTML.
- Product decisions are recorded in `docs/STATUS.md`, and the older ones in `docs/archive/decisions_from_status.md`. If one is missing, ask instead of guessing.

## Other documents

| Document | Read it to |
|---|---|
| [PRINCIPLES.md](PRINCIPLES.md) | Know the rules that guide the project |
| [STATUS.md](STATUS.md) | Know what is done, decided and next |
| [decisions_from_status.md](archive/decisions_from_status.md) | Know why a past decision was taken, and what was rejected |
| [FORMAT-v1.md](FORMAT-v1.md) | Understand every byte of the file, or write a decoder |
| [SPECIFICATION.md](SPECIFICATION.md) | Know what the product must do |
| [README.md](README.md) | Find a document and know where to file a new one |
| [CLAUDE.md](../CLAUDE.md) | See the project decisions and conventions in short form |
