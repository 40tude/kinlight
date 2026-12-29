# Web site: user guide and online assistants

Written for the people who use Kinlight, not for developers. Published by GitHub Pages from this folder.
Decisions: `docs/STATUS.md`.

One rule: **a thing is a folder, and inside it there is one folder per language.**

| Path | What it is |
|---|---|
| `guide/en/`, `guide/fr/`, ... | The pages of the user guide, the list of the assistants and the tour. Same file names in every language |
| `assistants/<name>/` | One online assistant: `en/index.md`, its translations, and `images/` shared by all. Copied from `template_assistant.md`. The list builds itself |
| `guide/<language>/images/auto/` | Screenshots written by a script. Never edit them by hand |
| `guide/<language>/images/manual/` | Your own images. A language without one shows the English one |
| `assets/` | The style sheet, the icon, and the drawings in `art/`, written by `docs/assets/guide_art.mjs`: edit the script, not the files |
| `_data/`, `_includes/`, `_layouts/` | The machinery. `_data/i18n/<code>.yml` holds the words of the menu and of the screenshots |
| `index.html`, `404.html` | The entry, which leads to the language of the reader, and the page that sends a missing translation to English |

- `guide/en/version.html` and `guide/en/prepare_csv.html` are linked from the vault files: never move them.
- `guide/en/good_practices.md` holds each advice in full; the other pages say it in one line and link.
- `guide/en/roadmap.md`, "What may come next", is a shorter copy of `docs/open/ROADMAP.md`, without version numbers or dates.
- **Words of the interface:** copy them exactly from `web/strings.<code>.json`, and check them before publishing.
- **New screenshots, in every language:** `cd e2e`, then `npm run shots`.
- **Your own image:** put it in `guide/en/images/manual/`, then add in the page:

```liquid
{% include shot.html file="manual/open-with.png" alt="Choose Chrome" version="0.1.0-beta.1" %}
```

## Preview on your computer

Both ways run from the root of the repository and write nothing in it.

### With WSL: quick, rebuilds while you edit

Needs a WSL distribution with Ruby and its build tools (Ubuntu: `sudo apt install ruby-full build-essential`). Replace
`Ubuntu-26.04` with the name of yours (`wsl -l`). Install Jekyll once, in your Linux home:

```powershell
wsl -d Ubuntu-26.04 -- bash -lc 'GEM_HOME=$HOME/.gems/guide gem install jekyll webrick'
```

Then, each time:

```powershell
wsl -d Ubuntu-26.04 -- bash -lc 'GEM_HOME=$HOME/.gems/guide $HOME/.gems/guide/bin/jekyll serve --source website --destination ~/kinlight_site --disable-disk-cache --force_polling --port 4849'
```

Open <http://localhost:4849>. After a change, wait a few seconds and press F5. `Ctrl+C` stops the server.
This is a recent Jekyll, GitHub publishes with an older one: before publishing, use Docker if in doubt.

### With Docker: the same Jekyll as GitHub

```powershell
docker run --rm -v "${PWD}/website:/github/workspace/website" -v "$env:TEMP\kinlight_guide:/github/workspace/_site" `
  -e GITHUB_WORKSPACE=/github/workspace -e INPUT_SOURCE=website -e INPUT_DESTINATION=_site `
  -e INPUT_BUILD_REVISION=local -e PAGES_REPO_NWO=40tude/kinlight `
  ghcr.io/actions/jekyll-build-pages:v1.0.13
Invoke-Item "$env:TEMP\kinlight_guide\index.html"
```

## Publication

A push to `main` that changes `website/` publishes the site (`.github/workflows/pages.yml`). Once, in the repository on
GitHub: Settings, Pages, Source "GitHub Actions".
