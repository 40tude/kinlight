# web

Source of the browser UI (plain HTML, CSS, JavaScript, no framework, no npm).

| File | Role |
|---|---|
| `index.html` | Template of the page. The build fills each `{{...}}` |
| `style.css` | Look of the page |
| `strings.en-US.json` | **Every** visible text, by key (`area.name`) |
| `app.js` | Screens |
| `engine.js` | Runs `kinlight-wasm`, in a Web Worker when possible |

`cargo run -p xtask -- dist <vault.json>` combines these files with the WebAssembly build of
`kinlight-wasm` and an encrypted vault into one self-contained HTML file, outside of this folder.
Nothing built goes here.

To show a text, add it to `strings.en-US.json`, then use `data-text="area.name"` in the HTML or
`text("area.name")` in JavaScript. The build fails when a key is missing or no longer used.
