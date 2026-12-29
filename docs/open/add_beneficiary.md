# Adding a beneficiary: every step, for each person

Status: open

## History
* 2026-12-22 : Vocabulary decided, and not as proposed below: "vault" inside Kinlight, "file" outside (see `docs/archive/decisions_from_status.md`). The section "Vocabulary" and the last section are older.
* 2026-12-20 : Real tests: new lock screen and "Prove my identity" (see "Decisions of 2026-12-20"; the table and the diagrams above it are older).
* 2026-12-18 : Added the five diagrams (section "The same story as diagrams").
* 2026-12-18 : Aligned with docs/README.md (Status line, history order, template).
* 2026-12-17 : Initial document 

Working document, written on 2026-12-17 to agree on the steps before simplifying them. It describes what the page does today (`v0.1.0-alpha.1` plus the unpublished screen changes), not what it should do. Mary is the owner, Bob is the guest. The reasons for each choice are in `docs/archive/decisions_from_status.md` ("invitation screens") and `docs/DEVELOPERS.md`.

The table below describes today. What was decided on 2026-12-17 about the guest's screens is in "Decisions", after the table. The slides with the ideas and the current screens, side by side, are in `docs/assets/invitations.pptx`. The questions at the end say which ones are answered.

## Who is afraid of what

- **Mary** wanted this. She fears breaking her vault, sending the wrong vault, or letting a stranger in. She is still a beginner on these screens.
- **Bob** asked for nothing. He receives a vault and a request. He fears doing something wrong, being asked for a "secret", and not understanding why he must write 6 words on paper.

## Vocabulary (proposal to validate)

One word per thing, in this document, in the interface, in the spec and between us. A file and the page that shows it are the same object, so we only name the object.

| Say | Do not say | Meaning |
|---|---|---|
| **vault** | vault file, vault page, page, invitation page, invitation file | The HTML file that holds the data, any copy of it. Mary sends a vault, Bob opens a vault, Bob deletes a vault. This is already the definition in `CLAUDE.md` |
| **creator** | | `kinlight_creator.html`: only creates vaults, holds nothing |
| **first vault**, **new vault** | old vault | For Bob: the vault Mary sent first (nothing readable for him), then the vault that holds his entries. Mary's new vault replaces the one she opened |
| **screen** | page | What is shown at one step: the lock screen, the check screen |
| **invitation code** | invitation | The code only. The button "I've been invited" is how the guest starts |
| **control words** | | The 4 words read aloud. Never mixed up with the **passphrase**, the 6 secret words |
| **entry** | fiche | One element of the vault |
| **file name**, **Downloads folder** | | "File" stays only here, where the operating system speaks |

The interface says "page" and "file" in many places today (see the end of this document for the list). Not validated yet. The texts decided below follow the table, except in two places where "file" is still used for a vault ("keep the file", "delete this file"): to settle when the texts are written in the interface.

## The whole story in one view

Screens are named by their title. "Outside" means outside Kinlight: mail, messages, the file manager. Marks in the last column: **RISK** where people may go wrong, **NEW** for a step that the page or the spec did not have before this table.

| # | Who | Where | What happens | Notes |
|---|---|---|---|---|
| | | | **Prepare** | |
| 00 | Mary | Outside | Decides to add Bob among her beneficiaries | |
| 01 | Mary | Phone call | Tells Bob that she will send him a vault, why, and that he will have to write 6 words on paper | **NEW**. An unexpected email with an `.html` attachment that asks for a "passphrase" looks like phishing. Whether mail programs block such attachments is not tested |
| 02 | Mary | Outside | Sends her latest vault to Bob (email, USB stick, cloud) | **RISK**: she may send an older vault. It still works for the invitation, because every vault of the same owner gives the same code |
| 03 | Bob | Outside | Receives the vault and opens it in a browser (double click, or from the mail app) | On a phone, a mail app may show a preview and not open the vault |
| | | | **Bob draws his passphrase** | |
| 04 | Bob | Lock screen | Reads the two blocks. Presses **Start** in the block **I've been invited** | **Done 2026-12-17.** The first block "I have my passphrase" has a grey hint in its field, "No passphrase yet? See below" |
| 05 | Bob | You have been invited | Reads the 4 numbered lines. Presses **Draw my passphrase** | **Done 2026-12-17.** Two other buttons: "I already have my passphrase on paper", "Back" |
| 06 | Bob | Your passphrase | Reads the 6 words and the red warning. Writes the 6 words on paper | The warning: secret, never read aloud, never sent, cannot be recovered |
| 07 | Bob | Your passphrase | Presses **I have written it down** | |
| 08 | Bob | Check your copy | Types the 6 words from his paper | A wrong word, or a space before or after, is refused. Letter case does not matter |
| 09 | Bob | Check your copy | Presses **Show my invitation code**. Waits | About 0.3 s on a PC, about 2.5 s on an old phone, with a waiting message |
| 10 | Bob | Your invitation code | Presses **Copy the code** | If the clipboard is refused, the code is selected and the screen says to copy it by hand |
| 11 | Bob | Outside | Opens his mail or messaging app, writes to Mary, pastes the code, sends | The screen does not send anything. Bob must know how to paste |
| 12 | Bob | Outside | Closes the vault, keeps the file. Waits for Mary's call | **Done 2026-12-17.** Step 2 of the list "What to do next". See row 20 |
| | | | **Mary prepares the call** | |
| 13 | Mary | Outside | Receives Bob's message and copies the code | |
| 14 | Mary | Outside | Opens her latest vault | |
| 15 | Mary | Lock screen | Types her own passphrase. Presses **Open**. Waits | |
| 16 | Mary | Opened for Mary | Presses **Add a beneficiary** | |
| 17 | Mary | Paste the invitation code | Reads the 3 numbered lines. Pastes the code | |
| 18 | Mary | Paste the invitation code | Presses **Continue**. Waits | Her 4 control words are computed here, so the call comes after this row. Refusals: damaged code, code of another vault, code already used |
| | | | **The call** | |
| 19 | Mary | Phone call | Calls Bob. Her control words are on her screen | |
| 20 | Bob | Outside | Reopens his vault | **RISK / NEW**, now announced by step 3 of the list. He closed it at row 12 and the 4 words were only on that screen. On a phone, the browser may also drop the screen when Bob switches to his messages |
| 21 | Bob | Lock screen | Presses **I've been invited** | |
| 22 | Bob | You have been invited | Presses **I already have my passphrase on paper** | **Done 2026-12-17** |
| 23 | Bob | Find your invitation code again | Types his 6 words. Presses **Show my invitation code**. Waits | If one word is wrong but exists in the word list, he gets another code and other words, without any error |
| 24 | Bob | Your invitation code | Reads his 4 control words aloud | He never reads his 6 words. The screen is the same as at row 10: no "type my passphrase again" button any more |
| 25 | Mary | Compare the control words | Compares with her 4 words. Presses **The words are the same** | If they differ, Mary presses **The words are different** and asks Bob to check his paper, then compares again. If they still differ, they stop. In the same room, Mary presses **We are in the same room** and rows 11 to 12 and 19 to 24 are skipped |
| 26 | Bob | Your invitation code | Closes the vault | |
| | | | **Mary adds Bob and saves** | |
| 27 | Mary | Who is it, and what can they see? | Types the first name and the last name of Bob | Refused: a name left empty, a name already used |
| 28 | Mary | Who is it, and what can they see? | Ticks the entries that Bob may see | A red list names the entries that nobody sees yet: each needs somebody before the save |
| 29 | Mary | Who is it, and what can they see? | Presses **Add this beneficiary**. Waits | Warning above 10 beneficiaries. Refused: passphrase already used, 999 beneficiaries. No undo |
| 30 | Mary | Opened for Mary | Reads "Bob RAZOWSKI is added, but not in your file yet", sees "You have unsaved changes" | She can add another person before saving |
| 31 | Mary | Opened for Mary | Presses **Save** | Refused while an entry is seen by nobody. The new vault is written, usually in Downloads |
| 32 | Mary | Opened for Mary | Reads the name of the new vault and "Now send this new file to: Bob RAZOWSKI" | |
| 33 | Mary | Outside | Finds the new vault in the Downloads folder | |
| 34 | Mary | Outside | Sends the new vault to Bob | **RISK**: the first vault is still in her mail and in Downloads. If she sends it again, Bob reads "Wrong passphrase" and cannot know why |
| 35 | Mary | Outside | Deletes the vault she had opened, which the new one replaces | Optional. The screen says the new vault replaces it |
| | | | **Bob opens the new vault** | |
| 36 | Bob | Outside | Receives the new vault and opens it in a browser | |
| 37 | Bob | Lock screen | Types his 6 words in the field "I have my passphrase" | |
| 38 | Bob | Lock screen | Presses **Open**. Waits | "Wrong passphrase" if he typed a wrong word or opened the first vault |
| 39 | Bob | Opened for Bob | Sees his entries, read only | If Mary ticked nothing for him: "There is no entry for you in this vault" |
| 40 | Bob | Outside | Deletes the first vault | **NEW**, told at step 4 of the list "What to do next". The first vault never opens with his passphrase. The screen cannot say it: the new vault does not know the name of the first one, and a browser cannot delete a file |

Later, no new invitation is needed. Mary sends a new vault every 6 months and after each important change. Bob keeps his passphrase and opens the most recent vault he received.

## The same story as diagrams

Source: `docs/assets/encryption_flow.drawio` (pages 1 to 5). Run `docs/assets/export_diagrams.ps1` to rebuild the images. They show the cryptography of each step, which the table above does not.

**Who does what, when** (rows 01 to 40, grouped):

<img src="../assets/flow_01_who_does_what.webp" alt="Who does what when a beneficiary is added, with the cryptography of each step" width="70%">

**The key chain** (from 6 words to a readable entry):

<img src="../assets/flow_02_key_chain.webp" alt="Key chain: passphrase, Argon2id, X25519 key pair, HPKE opens the slot, AES-256-GCM opens the entries" width="100%">

**Anatomy of the vault** (rows 02, 34, 36):

<img src="../assets/flow_03_vault_anatomy.webp" alt="Anatomy of the vault file: page, engine, header, slots and entries" width="100%">

**The invitation** (rows 04 to 25):

<img src="../assets/flow_04_invitation.webp" alt="The invitation: invitation code and control words, on Bob's device, in the open and on Mary's device" width="100%">

**Save and the two vaults** (rows 29 to 40):

<img src="../assets/flow_05_save_two_vaults.webp" alt="What Save does, and the difference between the first vault and the new one for Bob" width="100%">

## Decisions of 2026-12-17: the guest's screens

Reasons, with an example: Bob closes the vault after sending his code. Mary comes back from holiday three weeks later and calls. Bob has not kept any page open for three weeks, so he must reopen the vault and find his 4 control words again. This works: the same passphrase always gives the same code and the same words. The screens therefore tell him how to come back, and explain the whole story at the start, so that nothing surprises him. The aim of every change is less text and more guidance.

**Screen 1, lock screen**
- Two separate blocks, with "or" between them. The first, "I have my passphrase", keeps the field, "Show what I type" and **Open**. The second is titled **I've been invited**, keeps the text "The owner has just invited you, or you want to see your invitation code again", and its button is **Start**.
- A short grey hint inside the passphrase field: "No passphrase yet? See below". It must fit on a phone, and stay readable.
- The second block is not titled "I don't have my passphrase": Bob who comes back has his passphrase on paper, and would type it in the first field.
- The file version stays, small and grey, at the bottom, outside the card.
- Do not use the pale blue of the control words for the second block (spec I-09).

**Screen 2, Your invitation**
> The owner of this vault wants to share it with you. Here is how it works:
> 1. **Passphrase**: 6 words. Write them on paper and keep them **secret**.
> 2. **Invitation code**: not secret. You send it to the owner.
> 3. **Control words**: 4 words, not secret. You read them to the owner by phone.
> 4. The owner then sends you the vault. You open it with your 6 words.

Buttons: **Draw my passphrase**, **I already have my passphrase on paper**, **Back**. "Saved" was rejected for the second one: it suggests a copy on a device, and "Save" already means writing a vault.

**Screen 3, Your passphrase**
> Write these 6 words on paper, exactly as shown: with the hyphens, without any space.
> `AUTO-COPY-LEISURE-OCTOBER-COFFEE-ARREST`
> **Secret.** Never read it aloud and never send it, not even to the owner. If you lose it, nobody can recover it.

Button: **I have written it down**. The sentence "It will open the new file that the owner sends you" is gone: screen 2 says it.

**Screen 4, Check your copy**: unchanged. The red warning stays, although it repeats screen 3.

**Screen 5, Your invitation code**: the code, **Copy the code**, then the list below, then the blue block "Control words" as today. The 4 words are shown at the first visit too, because screen 2 announced them. The screen is the same when Bob comes back.
> **What to do next**
> 1. Send the code to the owner, with the tool of your choice.
> 2. Close this vault, but keep the file: you need it when the owner calls.
> 3. When the owner calls, even weeks later, open this vault again. Press "I've been invited", then "I already have my passphrase on paper", and type it. You will find 4 control words to read to the owner.
> 4. The owner then sends you a new vault. Open it with your 6 words, then delete this file: it never opens with your passphrase.

The list goes in the order in which Bob lives it. The advice to delete comes at the end, because Bob needs the first vault for the call. The reminder "It is not a secret and it does not open anything" next to the code is kept from today's screen, to be confirmed when the text is written.

**Texts to fix while writing them** (franglais in the slides): "want" to "wants", "Sent the code" to "Send the code", "You sent it" to "You send it", "owner call you" to "owner calls you", "Write it down paper" to "on paper", "his vault" to "the vault".

**Written in the interface on 2026-12-17.** Differences from the brief, to confirm: step 3 of the list says 'In the block "I've been invited", press "Start"' because "I've been invited" is now a title; the screen of the code has no "Type my passphrase again" button nor the sentence about other words, to be the same at each visit; the check screen keeps its earlier warning. Other texts still say 'choose "I've been invited"' (`person.step_invited`, `person.foreign_code`, `person.passphrase_in_use`, `person.differ_retype`).

## Decisions of 2026-12-20: coming back for the call

Real testers could not get past rows 20 to 23: they pasted their passphrase in the first field. Rows 04 and 21 to 23 change.

- Lock screen: "Open the vault", "or", then "Confirm your identity with the owner": step 1 "Send my invitation code" (row 04), step 2 "Prove my identity" (rows 21 to 23 in one button).
- "Prove my identity": the 6 words, then a screen with the 4 control words only.
- The code screen (rows 09 to 11) shows no control words any more.
- "Wrong passphrase" also points to "Prove my identity".

## Rows per person

| | Rows | Where |
|---|---|---|
| **Bob** | 21 | 15 on screens, 6 outside |
| **Mary** | 20 | 11 on screens, 7 outside, 2 phone calls (rows 01 and 19) |

Bob's rows 20 to 24 and 26 exist only because he closed the vault at row 12.

## Details by screen

### Bob's screens (rows 04 to 10)

The code is 64 characters long, written in groups of 4. The 4 control words are on the same screen as the code, in blue numbered shapes, under the title "Control words". The 6 passphrase words are in capital letters, in a black frame. The two lists must never look alike (spec I-09).

A damaged vault is refused at row 05, before Bob writes anything down.

### Mary's screens (rows 15 to 18, 27 to 32)

Mary's screens for one beneficiary are: the Beneficiaries card, the paste screen, the compare screen, the details screen, then back to her vault.

**Refusals, each with its own message**
- A code that is damaged or incomplete (a letter changed, a line missing).
- A code made with another vault.
- A code whose passphrase already opens this vault: the same person is already added, or the same code was pasted twice.
- A first or last name left empty.
- A name already used by another beneficiary, upper or lower case ignored.
- The maximum of 999 beneficiaries.

**Warnings.** Above 10 beneficiaries: "it is easy to tick the wrong name". An entry seen by nobody: she must tick it for somebody before saving, or the save is refused.

**What Mary must understand**
- Adding Bob changes nothing in the vault yet. Only Save does.
- The page cannot undo an addition. Until removal exists, the only way back is to lock the vault, which also loses her other unsaved changes.

### What Bob must understand

- The 6 words are secret and stay on paper. The 4 control words are not secret and are read aloud. Both lists come from the same words, so this is the main risk of confusion.
- The first vault will never open with his passphrase. Only the new one will.
- Bob must not read his 6 words on the phone. Mary must not ask for them.

### Errors on opening (rows 38 and 39)

- "Wrong passphrase", with the advice to check for a space before or after. Possible causes: a typing mistake, or the first vault instead of the new one. The page cannot tell which.

## Questions to settle before simplifying

These are not decisions. Each one is a place where a person may hesitate.

1. **Vocabulary.** Do we adopt the table "Vocabulary" above, in the interface too? The strings that would change are listed below.
2. **Closing the vault (rows 12 and 20 to 24).** Decided: Bob closes the vault, and the screen tells him how to come back (screen 5). The words are not lost: he finds them again with his passphrase. Fewer steps when coming back remain possible later.
3. **Warning Bob first (row 01).** Is a call or a message before row 02 part of the procedure, or only advice in the guide?
4. **The lock screen (row 04).** Decided: the field stays, in its own block, with a short hint that sends the guest to the second block (screen 1).
5. **Writing and typing back (rows 06 to 08).** Is typing the 6 words back needed for every guest? It proves that they were written down correctly, but it is the longest step for a beginner.
6. **The code (rows 10 and 11).** Could Bob send the code in a way that needs no pasting (a link, a QR code, a file)? The page cannot know which mail he uses (decided on 2026-12-16).
7. **The control words (rows 19 to 25).** Is the phone call needed when Mary knows Bob well? It is the step that costs a call, and also what protects against a replaced code.
8. **Ticking entries (row 28).** Tick while adding Bob, or later, entry by entry (the "Visible to" boxes already exist)? Today both are possible.
9. **The two vaults (rows 34 and 40).** Can the page make sure that Mary sends the new vault and that Bob deletes the first one? Naming the new vault after the save is done. The first vault never changes, so it cannot say that it is out of date. Bob's side is decided: screen 5 tells him to delete the first vault once the new one opens.
10. **Undo (row 29).** Should adding a beneficiary be undoable before Save, without locking?
11. **Three kinds of words.** "Passphrase", "invitation code" and "control words" look alike. Are three names too many?

## Interface strings that would change with the vocabulary

Where the interface says "page" for a vault or a screen (`web/strings.en-US.json`): `unlock.unsupported_format`, `unlock.unexpected`, `invite.welcome_passphrase`, `invite.welcome_code`, `invite.unusable_passphrase`, `invite.can_close`, `create.done_delete`, `create.done_delete_unnamed`, `create.unexpected`, `vault.save_damaged`. Where it says "file" for a vault: the sentences after Save, the "send this new file" line, the invitation steps, and `person.step_send`. Nothing is changed until the vocabulary is validated.


