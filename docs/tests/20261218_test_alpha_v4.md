# Testing for alpha.4

Status: open

## History
* 2026-12-18 : 
* 2026-12-18 : Initial document


## Ce qu'il faut tester

Pour tes tests, plus tard, avec un coffre neuf sur le S25 :

- [x] Invite au moins 5 personnes (le PC peut les jouer) pour voir la liste déroulante. Vérifie que l'ascenseur reste affiché.
- [x] Retire une personne qui est seule à voir une entrée, donne cette entrée à une autre, puis Save.
- [x] Vérifie que la page nomme bien les personnes à qui envoyer le nouveau fichier.
- [x] Renomme quelqu'un et regarde le tri "NOM, Prénom".

## Plan for alpha.5

Approved on 2026-12-18. One commit per step, push at the end. Tag `v1.0.0-alpha.5` waits for hand tests or an explicit go.

| Step | Items | Work | Done |
|---|---|---|---|
| 0 | all | Decisions in `STATUS.md`, specification updated | yes |
| 1 | F9, F2, F6 | Removal wording, form messages and focus, smaller buttons on a computer | yes |
| 2 | F1, F4 | Invitation code field (small Rust addition with tests) | yes |
| 3 | F7, F8 | Entry list with search and "Tick all"; search on "Entries" | yes |
| 4 | F3, F5 | Folded beneficiary list; "Edit" with entries (reuses step 3) | yes |

Defaults chosen: search looks at entry titles only; on "Entries" the search field shows from 5 entries. After each step, check in a headless browser, phone width included. At the end: `DEVELOPERS.md`, `dist`, list of hand tests.

## Hand tests for alpha.5

On a computer, then on the S25, with a new file from `cargo run -p xtask -- dist`:

- [ ] Paste a code with two ENTER after it: the field cleans it. Paste two codes, then a code already used: each is refused with its reason.
- [ ] Add a person with more than 5 entries: search, "Tick all", "Show ticked only", "Untick all".
- [ ] Search on the "Entries" screen.
- [ ] With 5 beneficiaries or more: unfold the list, choose a row, "Edit" name and entries, "Keep these changes", then "Save" and check who is named.
- [ ] With an "Edit" form changed and still open, press "Save": it must be refused.
- [ ] "Remove" a person and read the question.
- [ ] "Add this beneficiary" with empty names, then type them: the message goes away.
- [ ] S25: the keyboard does not open by itself on "Who is it", and the buttons keep their size.

## Feedback

### F1 - Invitation code field accepts anything (ergonomics)

- Screen: "Paste the invitation code".
- Seen: two codes can be pasted into the field; nothing reacts while typing or pasting.
- Asked: the format is known, so restrict the input or at least validate the pattern.
- Today: "Continue" refuses it (length and checksum), with a message about an incomplete code, which is wrong for two codes.
- Also seen: a code followed by two ENTER is accepted (only letters and digits are read).
- Decided (2026-12-18): strict on what is visible, clean what is invisible.
  - Spaces, line breaks and dashes changed by mail programs are cleaned: the field is rewritten as `KL1-XXXX-...`, then "Code complete.". Lowercase is turned into uppercase.
  - Anything else (words, `!`, a second code) is refused, with the reason.
  - A missing or changed character is refused.
  - The page does not pick a code out of a longer text.
- The check runs as soon as the field changes, after a pause when typing by hand.

### F2 - "Who is it" step: message stays, focus (bug, ergonomics)

- Seen: "Add this beneficiary" with both names empty shows the required-names message. It stays after both names are typed.
- Asked: remove it as soon as possible. Also: is the first name focused when the step opens?
- Today: the message is cleared only when the step changes. The focus goes to the title, not to "First name".
- Decided (2026-12-18):
  - The message goes away as soon as both names hold something. It comes back only at the next "Add", if a name is empty again. Same rule on the other forms.
  - Focus goes to "First name" on a computer. On a phone it stays on the title, so that the keyboard does not cover the screen.

### F3 - "Beneficiaries" section is too long (ergonomics)

- Seen: each person takes a name and a row of two buttons. Heavy with 5 people, unusable with 6, even on a computer.
- Good: the "Visible to" list (folded, 5 rows in sight, scrollbar).
- Asked: use that kind of list everywhere when there are many names.
- Decided (2026-12-18):
  - From 5 people, "Beneficiaries" is the same folded list, with search above 10. Below 5, the current display stays.
  - A row shows the name only; "Rename" and "Remove" appear on the chosen row.
  - The removal question is shown below the list, not inside it.

### F4 - A code already in use is reported too late (ergonomics)

- Seen: pasting the code of an existing beneficiary leads to "Compare the control words" without any remark.
- Today: the duplicate is refused only at the last step, "Add this beneficiary", after the words, the names and the entries.
- Decided (2026-12-18):
  - Refused in the code field, with the immediate check of F1, naming the person who has this code. Say so when it is the code of the owner.
  - Only the same code is recognized. A new passphrase gives a new code; the duplicate then shows at the name, as today.
  - Needs a small addition in Rust ("whose code is this?") with its tests.

### F5 - Edit a beneficiary, not only rename (feature)

- Seen: what a person sees can only be changed entry by entry.
- Asked: change it from the person too; "Rename" becomes "Edit".
- Decided (2026-12-18): "Edit" opens first name, last name and "Entries this person can see", like the form that adds a person, with the same warning. The form is shown below the list (see F3). "Visible to" in the entries does not change.

### F6 - Buttons are too big (ergonomics)

- Asked: smaller buttons.
- Today: at least 2.9rem high (about 46 px) on every device, text 18 px.
- Decided (2026-12-18): all buttons smaller on a computer (about 40 px, text 16 px); no change on a phone, where a finger needs the room.
- Tested on a computer only so far.

### F7 - Choosing entries for a person, with many entries (ergonomics, feature)

- Seen: "Entries this person can see" shows every entry. A real case has about 200.
- Asked: a list above 5 entries? An "All" button?
- Categories: not now. Hard to define, nobody would agree.
- Decided (2026-12-18): from 5 entries, a list with 5 rows in sight, a scrollbar, a count and a search field; not folded, since it is the point of the screen. "Tick all" and "Untick all" act on the rows shown, so on the search result. Ticks add up from one search to the next. "Show ticked only" lists everything ticked, to check before keeping.
- User guide: advise a common start for titles ("Bank - ...", "Gym - ..."), which gives categories without a feature.

### F8 - No search in the main "Entries" list (feature)

- Seen: every entry is listed one below the other. With about 200, finding one means scrolling the whole page.
- Decided (2026-12-18): a search field on this list, in alpha.5, with the same search as F7 (spec F-46, filters excluded).

### F9 - Wording of the removal question (wording)

- Seen: "they", "them" and "their" all mean the one person being removed, next to "files".
- No new rule to send the file again after a removal: the others see the same entries. Changed passwords and new readers are already named after "Save".
- Decided (2026-12-18):
  - "Remove {name}? Copies of your vault file that this person already has will still open with their passphrase. The removal only changes the files you save from now on."
  - "{name} can see these entries:"