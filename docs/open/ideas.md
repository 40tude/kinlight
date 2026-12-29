# Ideas inbox

Status: open

## History

* 2026-12-24 : Added: invisible right-to-left characters.
* 2026-12-24 : Favicon moved to "Done".
* 2026-12-23 : Notes of a beneficiary moved to "Rejected".
* 2026-12-22 : Added the section "Web page of the project".
* 2026-12-18 : Added the "Done" section, first idea: diagrams for new developers.
* 2026-12-18 : Initial document

## How to use

* Raw ideas, not decisions. Nothing here is planned.
* Add freely, one item per idea. Sort later.
* When sorted: GitHub issue (to do), spec or `STATUS.md` (decided), or "Rejected" below (with reason).
* When carried out: move it to "Done" below, with the date and where to find the result.

## Guides
* In DEVELOPERS.md, explain how the content of the vault is made "invisible". What makes it "visible" and how solid/secure is this option. What would it take to a hacker having the vault in its hands to crack it and make it visible?
* Add TOC in DEVELOPERS
* Create and start to write QA.md.
* Create and start to write USERS.md (user guide, issue #3)
  * Insist: about 5 beneficiaries is the number to aim for.
  * Bank - My Bank
  * Bank - Swiss Bank
* Link to the user guide on the first screen of the vault?
    * Check: the vault works offline and lives for decades. Will the link still be alive?


## Web page of the project

Questions of 2026-12-22 and first answers. Kept in mind, nothing decided.

* A web page dedicated to Kinlight, held in the repository?
    * Yes: GitHub Pages, free for a public repository (`40tude.github.io/kinlight`).
* Put the user guide and a Q&A there?
    * Yes, a good use for it. Would answer issue #3.
* A link to it on the first screen of `kinlight_creator.html`?
    * Yes. The page still works offline, the link is only used when clicked. Old files keep the link for years: the address must never change.
* A link to the latest release of `kinlight_creator.html`?
    * Yes: `github.com/40tude/kinlight/releases/latest`. Caution: this link skips pre-releases, so alphas and betas marked as such.
* Later, a link on the first screen to check whether a newer version exists?
    * Yes, a link that the user clicks. It can carry the version (`?v=0.1.0`), and the web page answers "up to date" or "new version".
    * No automatic check: the page forbids every network request.

## Tests
* Markdown in note and process
* Mathjax, mermaid

## Interface

* Do we need the button "We are in the same room?" 
    * We should simplify the process if both person are in the same room
* Edit/View button over Note
* Don't make me think principles? 
* Nudge: congratulate, encourage the user after the 6 words are copied correctly.

## Product

* Later: access that needs a second validation.
    * Use case: my wife already has access. I want my daughter to have access, but only if my wife validates too.
    * Today I give my daughter a vault. In 3 years I die. My wife lets my daughter into the vault.
    * To dig: would allow to prepare, and to defer some uses.
    * Close to "Deferred access" in the spec (notary), but different.
* Importer / import format (JSON, Markdown)?
    * Why: editing each entry by hand in the vault may be painful. Some may prefer VS Code (or any editor): edit a JSON, feed it to the vault. Like a CSV import (F-45), but richer.
    * Discuss first: security questions for sure. E.g. how to be sure the owner is the one using the importer?
    * Not sure it is a good idea. Not now, unless there is a real demand.

## Technical

* Invisible right-to-left characters (Unicode bidi controls): pasted into a text, they can change the order in which it is displayed. Nothing runs. The CLI escapes them, the page does not. Nothing decided.

## Done

### Guides

* In DEVELOPERS.md, explain how the content of the vault is made "invisible". What makes it "visible" and how solid/secure is this option. What would it take to a hacker having the vault in its hands to crack it and make it visible?
* Developer onboarding: a `.drawio` about technologies and languages used (Rust, JS, CSS, HTML...), exported as `.webp` images. Who does what, where, how, why?
    * Look first at what exists in `docs/assets/`, and how images are used in `docs/DEVELOPERS.md` and `docs/open/add_beneficiary.md`.
    * Done on 2026-12-18: three pages added to `docs/assets/encryption_flow.drawio` (8 pages in all): which code runs what, from source to one file, life of a vault. Shown in `docs/DEVELOPERS.md`.

### Web page of the project

### Tests

### Interface

* Favicon missing?
    * Done on 2026-12-24: a keyhole of light on the vault file, the creator file and the user guide. See `docs/STATUS.md`, "icon".

### Product

### Technical

* Max size of notes and procedures. What about a buffer overflow?
    * Done on 2026-12-24: no overflow to fear, a huge text only makes the page slow. 10,000 characters each, coded. See `docs/STATUS.md`, "size of Notes and Procedure".







## Rejected

* Notes typed by a beneficiary, shown as "My notes" (2026-12-23): they would be lost at each new file. See `docs/archive/decisions_from_status.md`, "a beneficiary writes nothing".
