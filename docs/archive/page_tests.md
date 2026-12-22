# Automated tests of the page

Status: decided

## History

* 2026-12-22 : Archived: the first four scenarios run, also in the CI. The later ones are listed in issue #6.
* 2026-12-22 : Scenario 4 written: the first four scenarios run.
* 2026-12-22 : Scenario 3 written, as two tests with the same start: the entries that nobody else would see go to Han, or to nobody and the save is refused.
* 2026-12-22 : Scenario 2 written: saved files are caught and opened in the four configurations.
* 2026-12-22 : First CI run: browsers installed in 38 s on Linux and 4 min on Windows, tests in 5 to 9 s. Job of 6 min 22 s on Windows.
* 2026-12-22 : Scenario 1 written: Playwright works with the page in the four configurations.
* 2026-12-22 : All questions settled, not coded. Stays open: to see again when the four scenarios run.
* 2026-12-22 : Initial document: the notions.

## Question

How to test the page automatically, then in the CI (issue #6, `docs/open/ROADMAP.md`)? This document is written for a developer who has never tested a web page.

## Example

On 2026-12-20, "Edit" on a beneficiary did nothing, but only from 5 entries. `cargo test` passed: it runs the Rust code, and the bug was in `web/app.js`, which no test runs. The check made by hand two days earlier had not tried 5 entries.

## The notions

A **page test** is a program that plays the user: it opens the page, clicks, types, reads what is shown and compares it with what was expected. It has three parts. For the bug above:

| Part | Meaning | Example |
|---|---|---|
| Setup | Put the page in the situation to check | Open a vault with 5 entries and one beneficiary |
| Action | Do what the user does | Press "Edit" on the beneficiary |
| Assertion | State what must be true. When it is not, the test fails and says where | The form of the beneficiary is on the screen |

The setup matters as much as the rest: with 4 entries, this test would have passed and missed the bug.

A **headless** browser is a real browser without a window on the screen. A CI machine has no screen.

## Kinds of tests

| Kind | What it is | For Kinlight |
|---|---|---|
| Unit test | Calls one function, without a screen. Example: Évrard is sorted before Zola | Little use: the page is not split into modules, so it would have to change |
| Simulated page | An imitation of the page in memory, such as jsdom | No layout, and the Web Worker and the network policy are not those of a browser |
| End to end | A real browser on the real built file | Tests the file that people receive, unchanged |
| Visual | Compares screenshots | Fails for one changed pixel |

## Options

### The tool that drives the browser

The tool is a remote control: the test says "click", and the tool does it in the browser. One more notion matters here, **waiting**: Bob presses "Open" and the page computes for about a second before the entries appear. A test that looks at once sees nothing and fails for no reason. A good tool waits by itself.

Versions checked on 2026-12-22.

| | Playwright 1.66.1 (recommended) | Puppeteer 26.3.0 | Selenium 4.55.0 |
|---|---|---|---|
| Browsers | Chrome, Edge, Firefox, WebKit | Chrome, Firefox | All the real ones, Safari on a Mac included |
| Automatic waiting | Yes | Partly | Mostly written by hand |
| Weight | A few hundred MB of browsers, less with the installed Chrome or Edge | Downloads a Chrome | One driver per browser |

WebKit is the engine of Safari, not Safari: a try on a real Mac is still needed. Checked on 2026-12-22: Playwright works with this page (local file, Web Worker, network policy) in the four configurations.

## Decision

Also in `docs/STATUS.md`:

* **End to end tests only** (2026-12-22): a real browser on the file built by `xtask`, unchanged. Example: Mary adds Bob, saves, and Bob opens the new file. Price: slower than a unit test, and a browser must be installed. Rejected: JavaScript unit tests (`app.js` would have to be split, so the delivered page would change), a simulated page (it can say that all is well when the real browser blocks the Web Worker), and screenshot comparison (too many failures for nothing).
* **Playwright drives the browser** (2026-12-22): the beta criteria need Firefox and Safari, and it waits by itself. Rejected: Puppeteer (nothing for Safari), Selenium (more code for the same test), Rust crates limited to Chrome (`chromiumoxide`, `headless_chrome`).
* **JavaScript, with npm for the tests only** (2026-12-22): their own folder and `package.json`. The interface uses no npm package and the delivered page does not change. Example: Bob opens the sample vault and must see "Sample bank (BOB ONLY)" and not "Ledger wallet (HAN ONLY)". Price: npm packages to keep up to date and to watch. Rejected: Python (a third language in the project, more packages) and Rust (`playwright-rs` is the work of one person, before 1.0, and ships a Node.js runtime anyway).
* **First four scenarios, in this order** (2026-12-22):
  1. Bob opens the sample vault and sees his 2 entries. Small on purpose: it shows that Playwright works with this page.
  2. The whole story: Mary creates a vault, invites Bob, saves, and Bob opens the new file.
  3. With 5 entries, Mary edits then removes Bob, including the entries that nobody else would see (V-03, S-08). The "Edit" bug.
  4. HTML pasted in every field stays text (F-47).

  Later: update of a vault, wrong passphrase, lists and search, damaged vault. Rejected: writing everything at once (a problem with the tool would show late), and one test per screen (bugs often hide in a sequence, such as save then open again).
* **Four configurations** (2026-12-22): every scenario runs in each of them, with the browsers that come with Playwright, so that they are the same on every machine. Start with the first one, then turn on the others as soon as scenario 1 passes.

  | Browser | Screen | For |
  |---|---|---|
  | Chromium (engine of Chrome and Edge) | Computer, 1280 px | The common case |
  | Chromium | Phone, 360 px, touch | Android |
  | Firefox | Computer | Needed for the beta |
  | WebKit | Computer | Close to Safari on a Mac |

  **Emulation** makes the browser behave as a phone: narrow screen, a finger instead of a mouse. The page makes the difference (`onComputer` in `web/app.js`). An emulated phone is not a phone: finding a saved file or opening an attachment is still tried by hand. Rejected: WebKit as a phone (it would simulate an iPhone, not supported in V1, C-03), Firefox as a phone (not really emulated), the installed Chrome and Edge (versions differ), and Chromium alone.
* **Folder `e2e/`, one command** (2026-12-22): the test command first builds the two pages with `xtask`. Example: `web/app.js` is changed, `xtask` is forgotten, and the tests would pass on the old file. Price: a short compilation at each run. Rejected: building by hand before, and a PowerShell script around (not the same on Linux). The commands are in `docs/DEVELOPERS.md`, "Tests".
* **CI** (2026-12-22): the page tests are the last steps of the two "latest" jobs of `checks.yml`, Windows and Linux, in the four configurations. Example: a stranger proposes a change of `web/app.js` that breaks "Edit", and it shows before the merge. Playwright and the browsers are installed by commands, without a third-party action. No report is kept, because it would hold copies of the built page: read the log, then reproduce at home. Measured at the first run: Linux job 1 min 27 s, Windows job 6 min 22 s, of which 4 min to install the browsers. Rejected: Linux only, the "minimum" job, a separate workflow, and caching the browsers (advised against by Playwright).
* **Flaky tests** (2026-12-22): a flaky test passes most of the time and fails now and then without any change. Example: Mary saves, locks, and the test types at once. It may be the test that is too quick, or the page that loses what is typed too early, which Bob could meet. No automatic retry. Reproduce with `--repeat-each=20`, fix the cause, never add a fixed pause: wait for something visible. A test that cannot be fixed at once is set aside with `test.fixme` and a GitHub issue, so that it still shows as not run. Price: a red run now and then that must be looked at. Rejected: retries, removing the test, and longer timeouts everywhere.
* **No passphrase in the output** (2026-12-22), even a fake one. Example: the passphrase field is not found, and the error of Playwright quotes what it was about to type, up to the public log of the CI. Passphrases are typed by one function only:

  ```javascript
  async function typePassphrase(field, passphrase) {
    try {
      await field.fill(passphrase);
    } catch {
      throw new Error("could not type the passphrase");
    }
  }
  ```

  Never assert the value of a secret field (a failure would print both values), and record no trace in the CI. Check with a failure made on purpose, then read the log. Price: a less detailed error at this place. The function is not enough alone: after any failure, Playwright writes a copy of the screen in the output folder, with the typed passphrase, so the output is not kept (`preserveOutput: "never"`).
* **Sample data may show in a failure** (2026-12-22): its titles and texts are public in the repository. Example: Bob does not see the right entries, and the failure lists their titles. Passphrases stay forbidden. Rejected: masking them, a failure would then say almost nothing. Rejected: accepting it because the data is fake (the habit would be copied), filling the field without the typing of Playwright (the test would no longer act as a user), and filtering the log afterwards.
* **Tried by hand** (2026-12-22): tests check that a button does what it must, not that people understand what to do or find a saved file again on a phone. The short fixed list is in `docs/DEVELOPERS.md`, "What is still tried by hand". Every bug found by hand gets a test, when a test can see it. Rejected: nothing written (a case is forgotten), everything by hand at each tag (too long, steps get skipped), and renting phones online (paid, and the file would go to an outside service).
* **Flaws in the npm packages** (2026-12-22): nothing more than the Dependabot alerts and security updates already decided. Playwright runs the tests only and is not in the delivered page. Its browsers change when its version does: raise it by hand before the beta, then at each version. Rejected: `npm audit` in the CI, and automatic version updates.
