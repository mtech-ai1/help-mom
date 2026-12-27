# Site

- Render no text as raw HTML (`set:html`): the content's fields are plain text,
  and its Markdown Astro renders itself.
- The scripts in `public/` hold no text of their own: they read what they show
  from the page.
- `public/assets/og/` comes from `assets/marketing/render.sh`; change the
  script, not the images.
- `src/benchmarks/benchmark.json` is a run of the guidance model evals, as the
  run wrote it, which `mise run site:import-benchmark` copies in, writing too
  what the settings window's menu of guidance models shows of it, in
  `crates/settings`; never edit either by hand. The benchmarks page exists only
  once a run is imported. Its images, in `public/assets/benchmarks/`, are not
  kept: `mise run site:benchmark-assets` makes them, and `mise run site:build`
  runs it first.
- The demos' clips come from scripts: their voices, in
  `public/assets/demo/voices/`, from `scripts/demoVoices/`, and their other
  sounds from `scripts/makeDemoSounds.ts`. When a text that a demo says changes,
  in any language, make its clips again with `--clips`. The voices cost money:
  the QA never makes them.
- In the privacy policy's Markdown, mark what the developer has still to confirm
  with a `TO CONFIRM` HTML comment, which the build drops. In `.astro`
  templates, write comments in JavaScript (`{/* */}`): HTML comments reach the
  pages.
- Write the stylesheets in logical properties (`margin-inline`, `inset-inline`,
  `text-align: start`), so that a right-to-left language mirrors the page: a
  language's direction comes from `src/languages/languageDirection.ts` alone.
  Physical properties belong only inside what is drawn left to right in every
  language: the demo's screen, the privacy policy's diagrams, which a
  right-to-left page mirrors whole, and the benchmarks' screenshots.
- A commercial term or a contact detail of the offer lives only in
  `src/content/offer/`: the landing pages' and the sales assistant's texts name
  it by its placeholder, and no component states one.
- The sales assistant answers through `SalesAssistantResponder`, and its
  matching is pure TypeScript under `src/salesAssistant/`, tested without a
  browser; only `src/salesAssistant/widget/` touches the page. When a phrase of
  its knowledge base changes, add what visitors type to
  `hebrewKnowledgeBase.test.ts`.
