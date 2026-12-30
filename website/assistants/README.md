# Online assistants

An assistant helps the owner of a vault decide what to write in it. **Start with the guide: `docs/ASSISTANTS.md`.**
Decisions: `docs/open/assistants.md`.

One folder per language, as in `website/guide/`:

```text
assistants/
  template_assistant.md     copy it to start an assistant
  assets/                   working files: the drawing of the decision tree
  en/                       every assistant, in English
    index.md                the list, built by itself
    tour.md                 the 360 degree tour
    phone_orange_fr/        one assistant ("fr" is its country, not a language)
      index.md
      images/               its images
  fr/                       the same names, for what is translated
```

- **A new assistant must be written in English**, even if its subject matters to one country only. An assistant in
  another language alone is not listed. Copy `template_assistant.md` to `en/<subject_provider>[_<country>]/index.md`.
  The name is the address of the page: it does not change after publication. Translations are optional and come after.
- **A translation:** `docs/LOCALIZATION.md`, "Translating the web site". An image that you do not make again is taken
  from the English folder.
