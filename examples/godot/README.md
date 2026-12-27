# Godot 4 localization fixture

English and French Anagoge catalogs, with partial Canadian French and Traditional Chinese (Taiwan) variants. Illustrative translations are drafts. Qualification generates CSV through the actual CLI; no Pumas model is called.

Godot 4.6.3's native CSV importer exposes **Unescape Translations**, enabled by default. Disable it in the Import dock and reimport (the example's checked-in `messages.csv.import` has it disabled). Anagoge exports raw CSV, so interpreting C-style escape sequences otherwise changes literal text such as paths containing backslashes. Standard CSV quoting preserves commas, quotes and actual line breaks. Godot's importer produces native translation resources. Register these language resources in project localization settings (or load them at runtime). To keep the first editor import free of missing-resource warnings, the fixture explicitly loads each imported Translation using the native TranslationServer; the English fallback is configured in `project.godot`. Godot expects title-case script and uppercase country codes; Anagoge converts its lowercase catalog tags for the CSV header, e.g. `fr-ca` to `fr_CA`. Godot CSV export supports language, optional four-letter script, and optional two-letter country shapes; other locale shapes fail clearly. To export only the Rust, JavaScript and JSON artifacts for other tags, pass `--no-godot` and use a dedicated output directory; any old CSV in that directory is left untouched. Use a supported Godot locale, since Godot's own locale data may normalize unknown scripts.

```sh
cargo run --locked -- export examples/godot/catalog generated-godot fr fr-ca zh-hant-tw --drafts
# Copy generated-godot/messages.csv into examples/godot/project/
# Open in Godot 4.6.3 .NET, import, build C#, run either smoke scene.
```

The automated `python examples/godot/qualify.py` obtains [official Godot 4.6.3 .NET release](https://github.com/godotengine/godot-builds/releases/expanded_assets/4.6.3-stable) with pinned SHA-256, generates CSV, runs Godot headless import, checks native resources, builds .NET SDK 8 project and executes both scenes. Linux x64, Windows x64 and macOS universal-binary runners are targeted; only green jobs establish a platform result.

```gdscript
TranslationServer.set_locale("fr")
$Caption.text = tr("menu.save")
$Status.text = tr("status.named").format({"name": "Émilie"})
```

```csharp
TranslationServer.SetLocale("fr");
GetNode<Label>("Caption").Text = Tr("menu.save");
var status = Tr("status.named").ToString().Replace("{name}", "Émilie");
```

Tests cover language switching, a real Label caption, a named substitution, punctuation/backslashes/multiline text, export-resolved parent/source fallback and native configured fallback/unknown IDs. No physical display/font/RTL, exported game packaging, plural forms or Pumas quality claim. Godot, .NET and Python are qualification-only tools; neither Anagoge nor Pumas is a deployed Godot runtime dependency.

[Godot CSV localization](https://docs.godotengine.org/en/4.6/tutorials/i18n/localization_using_spreadsheets.html) and [C# basics](https://docs.godotengine.org/en/4.6/tutorials/scripting/c_sharp/c_sharp_basics.html).
