# Anagoge

Developer-time localization for everyday Rust and web apps. Keep one plain UTF-8 JSON source catalog under Git, generate draft translations with a model already running in **Pumas Library**, review them, and export static catalogs. Your shipped application performs no inference, requires no Pumas installation, and can remain fully offline.

## Quickstart

Rust/Cargo is needed only to build the tool. The three direct dependencies are `serde`, `serde_json`, and `ureq` (HTTP only; default TLS and compression features disabled). The committed Cargo.lock pins the 20 resolved third-party packages (3 direct, 17 transitive including derive and HTTP internals). Use `cargo build --locked`.

```sh
cargo build --locked
cargo run -- status examples/painting fr
cargo run -- export examples/painting anagoge-example-output fr --drafts
```

The painting example is an independent 18-message sample (menus, tools and status), with illustrative French **drafts**, not human-certified translations. For your project create `localization/source.json`:

```json
{
  "version": 1,
  "locale": "en",
  "messages": [
    { "id": "menu.save", "text": "Save", "context": "File menu command" },
    { "id": "status.saved", "text": "Saved {name}", "context": "Status after saving a file" }
  ]
}
```

List locally served chat-capable aliases and exact profiles with `cargo run -- models --endpoint http://127.0.0.1:8080` (Pumas discovery). Explicitly select one; there is no automatic selection. Use the actual loopback port Pumas reports; the following address, alias and profile are illustrative, not defaults:

```sh
cargo run -- generate localization fr --endpoint http://127.0.0.1:8080 --model local-alias --profile local-profile
cargo run -- status localization fr
# Edit localization/locales/fr.json with a human-reviewed translation.
cargo run -- review localization fr menu.save
cargo run -- review localization fr status.saved
cargo run -- check localization fr --release
cargo run -- export localization generated fr --release
```

Anagoge uses Pumas [Model operations v1](https://github.com/MrScripty/Pumas-Library/blob/main/docs/contracts/model-operations-v1.md), checks exact model/profile capability first, and requests a finite chat text result. It validates correlation, requires a normal stop and exact JSON response, then checks placeholders. Only numeric loopback HTTP addresses with explicit ports are accepted; no DNS names, proxies, redirects, automatic downloads, external services or retries. One bounded request per changed message. If a request fails, stop and keep prior locale bytes; a server may still have admitted an operation whose outcome is unknown. The default timeout is 120 seconds per request (override `--timeout` in 1–3600 seconds). The caller selects a trustworthy *local* serving profile; Anagoge does not control or attest where Pumas itself runs its provider.

## Catalog and review workflow

- IDs are stable, unique ASCII names starting with a letter; dot, underscore and hyphen permitted. Each source has a nonempty translator context. Locale tags are lowercase ASCII hyphenated, e.g. `fr-ca`.
- Locale files record source text and context alongside translation and a reviewed boolean; a changed source or context makes the translation stale. Model/profile provenance accompanies generated drafts, not a certificate that the current text is unedited. Explicit human review clears those model/profile fields.
- Re-running generation with no pending work sends zero requests. Missing or stale drafts are generated; valid current translations, reviewed stale translations and removed/orphan entries are preserved. `status` reports missing, stale, draft, reviewed and orphan counts.
- A reviewer edits text then invokes `review ROOT LOCALE ID` to explicitly approve it for the **current** source text/context, including stale reviewed entries; this refuses placeholder mismatches. Review is not automatic translation quality certification.
- Catalog writes are staged, validated and atomically renamed in the same directory. They refuse a detected concurrent file/source change. This is not a multi-writer lock; do not edit the catalog during the final commit step or run concurrent generators. On a failed batch old locale contents survive.
- The initial syntax supports literal text plus named ASCII placeholders such as `{name}`, including repeated/reordered placeholders with exact occurrence counts. No literal brace escaping, ICU MessageFormat, plural/gender rules or HTML/markup safety analysis yet. Runtime interpolation is application-specific. Render translated text as text, not unsanitized HTML. Bidirectional layout, font support, Unicode shaping and true localization quality remain the app/reviewer's responsibility.

## Static runtime outputs

`export ROOT OUT fr fr-ca` writes deterministic `messages.rs`, `messages.mjs`, `messages.json` and Godot-compatible quoted `messages.csv`. They share one resolved source; do not maintain them independently. Normal export includes only current reviewed translations, falls back from regional tag to parent and then source, and reports coverage. `--drafts` explicitly permits current drafts; stale values never ship. `--release` rejects requested locales unless every source ID has a current reviewed translation and no orphan entries; it is not a linguistic quality guarantee. To ship AI translations without human review, explicitly use `--release --drafts` on check/export: it still requires every exact target locale entry current and valid, with no missing/stale/orphan or fallback. The CLI reports unreviewed draft counts. Export checks release coverage before touching files; individual output writes are atomic, not a multi-file filesystem transaction.

- **egui / Bevy / WGPU-based apps:** `include!("generated/messages.rs");` then `lookup("fr", "menu.save")` returns `Option<&'static str>`. Neither egui, Bevy nor WGPU itself supplies the localization layer; call the lookup from your UI.
- **Svelte / React / plain JS:** `import { lookup } from "./generated/messages.mjs";` then `lookup(locale, "menu.save")`; both use a plain string, `undefined` for unknown ID. JSON is also available if you use a separate i18n system.
- **Godot:** put generated `messages.csv` in the project, import it using Godot's CSV translation importer, enable the resulting translations in Project Settings, then use `tr("menu.save")` and named placeholder formatting in your own code. CSV uses case-sensitive Godot locale tags (e.g. `fr-ca` becomes `fr_CA` and `zh-hant-tw` becomes `zh_Hant_TW`); fallback text is pre-resolved for exported locales. Godot CSV currently supports language, optional four-letter script and optional two-letter country shapes; use a supported engine locale. Disable **Unescape Translations** in the Godot CSV Import dock and reimport to preserve literal backslash sequences. For other locale tag shapes, export with `--no-godot` to a dedicated folder; no CSV is created or removed and any previous CSV remains unchanged. See [Godot fixture](examples/godot/README.md). Use the exported locale set explicitly; Godot's behavior outside it may differ from the standalone lookup, including unknown IDs returning the key. No new Godot runtime library.

Migrate one literal at a time: replace a UI call such as `renderLabel("Save")` with `renderLabel(lookup(locale, "file.save") ?? "Save")`. Define that stable ID, source text and context in `source.json`, which the team owns and reviews. If an agent or human changes the source label, update the catalogue and any temporary source fallback literal together. See the actual runnable `examples/painting/runtime.mjs` example. These are dependency-free lookup artifacts, not automatic source-code extraction or a replacement for framework text layout or translation tooling.

## Verification

`cargo test` exercises the actual CLI against a local controlled HTTP fixture, including chunked Pumas responses, failure preservation, zero-request rerun, reviewed staleness, explicit selection, deterministic exports and release fallback. The generated Rust runtime is also compiled and executed. The hosted workflows run the CLI and five-framework qualification on Linux (x64), Windows (x64), and macOS (Apple silicon target):

- [React and Svelte browser fixture](examples/web-frameworks/README.md): production Vite build and real Chromium DOM interaction.
- [egui and Bevy fixture](examples/rust-consumers/README.md): egui text paint output and Bevy App/ECS native UI Text updates, headless.
- [Godot fixture](examples/godot/README.md): actual Godot 4.6.3 .NET native CSV import, GDScript and C# scenes, language switching and fallback, placeholder and punctuation fidelity.

See [GitHub Actions](https://github.com/MrScripty/Anagoge/actions) for the exact result of each revision. These are independent consumer fixtures, not validation of your existing apps, physical GPU/display output, exported game packaging, every locale's layout or a live Pumas model. The released apps do not require Anagoge, Pumas, or fixture dependencies.

Apache-2.0.
