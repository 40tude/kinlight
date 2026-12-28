# web

Source of the browser UI (plain HTML, CSS, JavaScript, no framework, no npm package). npm is only for the automated tests of the page, which
live in their own folder, `e2e/` (`docs/archive/page_tests.md`).

| File | Role |
|---|---|
| `index.html` | Template of the page. The build fills each `{{...}}` |
| `style.css` | Look of the page |
| `strings.en-US.json` | **Every** visible text, by key (`area.name`), in English |
| `strings.<code>.json` | The same texts in another language (`docs/open/localization.md`) |
| `app.js` | Screens |
| `engine.js` | Runs `kinlight-wasm`, in a Web Worker when possible |

`cargo run -p xtask -- dist <vault.json>` combines these files with the WebAssembly build of
`kinlight-wasm` and an encrypted vault into one self-contained HTML file, outside of this folder.
Nothing built goes here.

Without a vault, `cargo run -p xtask -- dist` builds a blank page, `kinlight_creator.html`: its vault element holds `null`, and
the page offers to create a vault, or to update the vault of an older file. Any other unreadable content is a damaged vault.

To write a file, `app.js` copies the page as it was opened and only replaces the vault and the name of
its owner in the copy (`vaultFile`). The copy is taken by the first statement of `app.js`, before any change to the page.

To show a text, add it to `strings.en-US.json`, then use `data-text="area.name"` in the HTML or
`text("area.name")` in JavaScript. `data-placeholder="area.name"` fills the hint of a field. Words between two pairs of asterisks, such as `**secret**`, are shown in bold, never as HTML. The build fails when a key is missing or no longer used.

A text that counts something has one sentence per plural form, `{"one": "...", "other": "..."}`, and the code gives
the number as `count`, not formatted: `text()` writes it as the language does.

Another language is one more file, `strings.<code>.json`, such as `strings.pl-PL.json`, found by the build. Each key
holds `en`, the English text it was translated from, and `text`. A text that is missing, or whose `en` is no longer
the English one, is left out and shows in English; the build says so. For French the build fails instead. The list
of languages shows on the first screen only when the file holds more than one.
