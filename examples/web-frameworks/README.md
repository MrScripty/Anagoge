# React and Svelte compatibility fixture

Two independent real framework components in one small production Vite bundle. Each imports the same Anagoge-generated `messages.mjs`. The React component updates state with `useState`; the Svelte 5 component updates reactive state with runes. Neither requires a localization dependency besides the generated module, nor any Anagoge binary, AI process or Pumas endpoint at application runtime.

The fixture deliberately exports the checked-in 18-message French draft catalog using the actual locked Anagoge CLI. This tests consumption, not live translation or linguistic quality. From the root:
```sh
cargo run --locked -- export examples/painting examples/web-frameworks/generated fr --release --drafts
cd examples/web-frameworks
npm ci
npm run build
npx playwright install chromium
npm test
```
Then `npm run preview` opens the two independent components in the production bundle. The browser test uses real Chromium rendered DOM with React and Svelte, not just direct import or SSR: it selects English, French, regional French and missing-locale fallback; validates text and accessible labels, checks an interpolated value renders as text rather than markup, confirms independent state and command identity, and refuses external/network inference requests. Hosted CI runs on Ubuntu, Windows and macOS; this is cross-platform hosted browser evidence, not physical device testing. The fixture does not claim every browser, Unicode font, layout or existing application has been qualified.
