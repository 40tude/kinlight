# Ideas inbox

Status: open

## History

* 2026-12-18 : Initial document

## How to use

* Raw ideas, not decisions. Nothing here is planned.
* Add freely, one item per idea. Sort later.
* When sorted: GitHub issue (to do), spec or `STATUS.md` (decided), or "Rejected" below (with reason).

## Guides

* Start the Q&A.
* Start the user guide (issue #3). Insist: about 5 beneficiaries is the number to aim for.
* Link to the user guide on the first screen of the vault?
    * Check: the vault works offline and lives for decades. Will the link still be alive?

## Interface

* Favicon.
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

* Developer onboarding: a `.drawio` about technologies and languages used (Rust, JS, CSS, HTML...), exported as `.webp` images. Who does what, where, how, why?
    * Look first at what exists in `docs/assets/`, and how images are used in `docs/DEVELOPERS.md` and `docs/open/add_beneficiary.md`.
* Max size of notes and procedures. What about a buffer overflow?
    * To check: classic overflow unlikely (Rust, JS). Real question: does a huge text freeze or crash the page? See "Maximum file size" in the spec.

## Rejected

Nothing yet.
