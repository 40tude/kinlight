# End to end tests of the page

Welcome! You do not need to know anything about testing web pages to start here.

**e2e** means **end to end**: a test goes through the whole chain, as a person does, from one end to the other. It opens the real HTML file that people receive, in a real browser, clicks, types, and checks what is on the screen. Nothing is faked and nothing is taken apart.

## See a test run

This is the best way to discover the tests. In PowerShell, from the root of the repository:

```powershell
cd e2e
npx playwright test --ui
```

A window opens, and it is empty on the right: nothing has run yet. That is normal.

1. On the left, move over a test and press the triangle next to it.
2. The column **Actions** fills with the steps: `Navigate` (`page.goto` in the code), `Fill`, `Click`, `Expect`.
3. Click a step to see the page at that moment. The tabs **Before** and **After** show what it changed.
4. At the bottom, the tab **Source** highlights the matching line of the test.

After a run, the window looks like this. The step `Fill` is selected: the list of steps is in the middle, the page on the right, the code at the bottom.

<img src="assets/img00.webp" alt="The Playwright window after the first test passed: tests on the left, steps in the middle, the lock screen of the page on the right, the source line at the bottom" width="100%">

Only one configuration is active when the window opens (`chromium-computer`, shown at the top left). To try the others, such as the phone, press `>` next to the filter and tick them. No risk of breaking anything.

The first time on a machine, install what is needed (you also need Rust, the `wasm32-unknown-unknown` target and Node.js, see "Get started" in [DEVELOPERS.md](../docs/DEVELOPERS.md#get-started)):

```powershell
cd e2e
npm ci                   # the packages, at the recorded versions
npx playwright install   # Chromium, Firefox and WebKit, about 1.5 GB, outside the repository
```

On Linux, use `npx playwright install --with-deps` to also get the system libraries of the browsers.

### When you are done

The window stays open, so that you can run tests again. Just close it. In the meantime the terminal shows a waiting cursor: the command is still running, and you get the prompt back once the window is closed. If you do not, press `Ctrl+C` in the terminal.

## Other useful commands

Still from `e2e/`:

```powershell
npx playwright test                              # everything, in the four configurations
npx playwright test --project=chromium-computer  # one configuration
npx playwright test open_sample                  # one file
npx playwright test --headed                     # show the browser windows
```

You do not have to build the page first: the tests do it, with `xtask`. One thing to remember: with `--ui`, the pages are built when the window opens. After a change in `web/`, close the window and start again.

## What to read

| Read | To learn |
|---|---|
| [DEVELOPERS.md, "Tests"](../docs/DEVELOPERS.md#tests) | How the tests of the project are run, the Rust ones included |
| [page_tests.md](../docs/archive/page_tests.md) | What a page test is, and why these choices (start with "The notions") |
| [issue #6](https://github.com/40tude/kinlight/issues/6) | The scenarios: what is written and what is left |
| [web/README.md](../web/README.md) | The files of the page that is tested |
| [Playwright, "Writing tests"](https://playwright.dev/docs/writing-tests) | The tool itself |

## What is in this folder

Read them in this order.

| File | What you find there |
|---|---|
| `tests/open_sample.spec.js` | The first scenario, short and commented. Start here |
| `tests/whole_story.spec.js` | The second one: from the blank page to the new file that Bob opens. `test.step` names each part, and `--ui` shows it as a group |
| `tests/remove_beneficiary.spec.js` | The third one: with 5 entries, Mary edits then removes Bob. Two tests share their start: the entries that nobody else would see go to Han, or to nobody |
| `tests/html_is_text.spec.js` | The fourth one: HTML pasted in every field, names included, stays text, also in the saved file |
| `tests/limits.spec.js` | The fifth one: a name and notes above their limit are refused, and nothing is cut |
| `tests/import.spec.js` | The sixth one: Mary imports a CSV file, looks at the preview, saves, and Bob sees what she gave him. Then the refusals |
| `tests/idle.spec.js` | The seventh one: the clock of the page is moved forward. An idle vault locks, or is hidden when something is not saved, and the 6 words are removed |
| `tests/language.spec.js` | The eighth one: a second language is added to the built page. It follows the browser, can be changed, and stays in the saved file |
| `tests/witness.spec.js` | The ninth one: today's page updates each file of `test-vectors/witness`, then everybody opens the new one |
| `tests/kinlight.js` | What scenarios share: texts and buttons of the page, people of the sample vault, typing and writing down a passphrase, opening and saving a file |
| `playwright.config.js` | The four configurations: Chromium on a computer and as a phone, Firefox, WebKit |
| `guide/shots.spec.js` | Not a test: it takes the screenshots of the user guide, with `npm run shots` |
| `build-pages.js` | Builds the two pages before the tests |
| `package.json` | The only place of the project that uses npm packages |

## Write your own test

Add a file `tests/something.spec.js`. A test has three parts:

1. **Set up** the situation: `page.goto(process.env.KINLIGHT_SAMPLE_PAGE)` for the sample vault, `KINLIGHT_BLANK_PAGE` for the page that creates one.
2. **Act** as a person: fill a field, press a button.
3. **State** what must be true, with `expect(...)`.

## Rules that will save you time

- **A passphrase is typed with `typePassphrase`, never with `fill`.** When `fill` fails, Playwright prints what it was typing. A passphrase drawn by the page is read with `writeDownPassphrase`, for the same reason. Never assert the value of a secret field either.
- **Fake data only.** The people of the sample vault are public test values.
- **No fixed pause** such as "wait 3 seconds". `expect` already waits: wait for something visible.
- **A test that fails now and then is a bug**, in the test or in the page. There is no automatic retry. Run it again and again with `--repeat-each=20` and find the cause.
- **The page does not change for the tests.**

## When something goes wrong

| You see | Try |
|---|---|
| `Executable doesn't exist` | `npx playwright install` |
| An error from `cargo` before any test | `rustup target add wasm32-unknown-unknown`, then `cargo run -p xtask -- dist` from the root to read the full message |
| A test fails and you do not know why | Run it with `--ui` and look at the step before the failure |

No screenshot or report is kept after a run, on purpose: it could hold what was typed.

Have fun, and do not hesitate to break a test on purpose: seeing it fail is the best way to trust it.
