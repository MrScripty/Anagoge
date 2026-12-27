use crate::catalog::{self, entry, fresh, locale_valid, Locale, Result, Source};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};
fn choose<'a>(
    id: &str,
    src: &'a Source,
    loaded: &'a BTreeMap<String, Locale>,
    lang: &str,
    drafts: bool,
) -> Option<&'a str> {
    let m = src.messages.iter().find(|m| m.id == id)?;
    let mut tag = lang;
    loop {
        if tag == src.locale {
            return Some(&m.text);
        }
        if let Some(e) = loaded.get(tag).and_then(|l| entry(l, id)) {
            if fresh(e, m) && (drafts || e.reviewed) {
                return Some(&e.text);
            }
        }
        match tag.rsplit_once('-') {
            Some((parent, _)) => tag = parent,
            None => return Some(&m.text),
        }
    }
}
fn generated(path: &Path, bytes: &[u8]) -> Result<()> {
    let prior = match fs::read(path) {
        Ok(x) => Some(x),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return Err(e.to_string()),
    };
    catalog::atomic_write(path, bytes, prior.as_deref())
}
fn rust_literal(s: &str) -> String {
    format!("{s:?}")
}
fn csv_field(s: &str) -> String {
    format!("\"{}\"", s.replace('"', "\"\""))
}
// Godot's locale parser is case-sensitive for script and country components.
// Anagoge's catalogs and other exports continue to use lowercase BCP-style tags.
fn godot_locale(tag: &str) -> Result<String> {
    let parts: Vec<_> = tag.split('-').collect();
    let language = parts[0];
    let is_script = |s: &str| s.len() == 4 && s.bytes().all(|c| c.is_ascii_lowercase());
    let is_country = |s: &str| s.len() == 2 && s.bytes().all(|c| c.is_ascii_lowercase());
    let title = |s: &str| format!("{}{}", s[..1].to_ascii_uppercase(), &s[1..]);
    let converted = match parts.as_slice() {
        [_] => language.to_owned(),
        [_, country] if is_country(country) => {
            format!("{language}_{}", country.to_ascii_uppercase())
        }
        [_, script] if is_script(script) => format!("{language}_{}", title(script)),
        [_, script, country] if is_script(script) && is_country(country) => {
            format!(
                "{language}_{}_{}",
                title(script),
                country.to_ascii_uppercase()
            )
        }
        _ => {
            return Err(format!(
                "locale {tag} cannot be represented by the supported Godot CSV locale syntax; use language[-script][-country] or export with --no-godot"
            ));
        }
    };
    Ok(converted)
}
pub fn export(
    root: &Path,
    out: &Path,
    langs: &[String],
    drafts: bool,
    strict: bool,
    no_godot: bool,
) -> Result<()> {
    let src = catalog::source(root)?;
    let mut languages = langs.to_vec();
    languages.push(src.locale.clone());
    languages.sort();
    languages.dedup();
    if languages.iter().any(|l| !locale_valid(l)) {
        return Err("invalid export locale".into());
    }
    let godot_locales = if no_godot {
        None
    } else {
        let converted = languages
            .iter()
            .map(|tag| godot_locale(tag))
            .collect::<Result<Vec<_>>>()?;
        let unique: BTreeSet<_> = converted.iter().collect();
        if unique.len() != converted.len() {
            return Err("duplicate Godot CSV locale after conversion".into());
        }
        Some(converted)
    };
    let mut loaded = BTreeMap::new();
    for language in &languages {
        if language == &src.locale {
            continue;
        }
        let (l, _) = catalog::locale(root, language)?;
        let (missing, stale, draft, reviewed, orphan) = catalog::coverage(&src, &l);
        eprintln!("{language}: reviewed={reviewed} draft={draft} stale={stale} missing={missing} orphan={orphan}");
        if strict && (missing + stale + orphan != 0 || (!drafts && draft != 0)) {
            return Err(format!(
                "release requires complete exact {}translations for {language}",
                if drafts { "" } else { "reviewed " }
            ));
        }
        if strict && drafts && draft > 0 {
            eprintln!("{language}: AI/draft release explicitly requested; {draft} translation(s) not human-reviewed");
        }
        loaded.insert(language.clone(), l);
        let mut tag = language.as_str();
        while let Some((parent, _)) = tag.rsplit_once('-') {
            if parent != src.locale && !loaded.contains_key(parent) {
                let (l, _) = catalog::locale(root, parent)?;
                loaded.insert(parent.into(), l);
            }
            tag = parent;
        }
    }
    let mut maps = BTreeMap::<String, BTreeMap<String, String>>::new();
    for language in &languages {
        let mut map = BTreeMap::new();
        for m in &src.messages {
            map.insert(
                m.id.clone(),
                choose(&m.id, &src, &loaded, language, drafts)
                    .ok_or("source missing")?
                    .into(),
            );
        }
        maps.insert(language.clone(), map);
    }
    if !no_godot && src.messages.iter().any(|m| m.id == "keys") {
        return Err("source ID keys is reserved by Godot CSV".into());
    }
    let mut rs = String::from("// Generated by Anagoge; do not edit. No runtime dependencies.\n");
    rs.push_str("pub fn lookup(locale: &str, id: &str) -> Option<&'static str> {\n let locale = locale.to_ascii_lowercase();\n let mut tag = locale.as_str();\n loop {\n  let found = match (tag,id) {\n");
    for (language, map) in &maps {
        for (id, value) in map {
            rs.push_str(&format!(
                "   ({},{}) => Some({}),\n",
                rust_literal(language),
                rust_literal(id),
                rust_literal(value)
            ))
        }
    }
    rs.push_str("   _ => None,\n  };\n  if found.is_some() { return found; }\n  if let Some((parent,_)) = tag.rsplit_once('-') { tag=parent; } else { break; }\n }\n match id {\n");
    for m in &src.messages {
        rs.push_str(&format!(
            "  {} => Some({}),\n",
            rust_literal(&m.id),
            rust_literal(&m.text)
        ))
    }
    rs.push_str("  _ => None,\n }\n}\n");
    let json = serde_json::to_string_pretty(&maps).map_err(|e| e.to_string())?;
    // JSON string values are valid JS strings; U+2028/2029 are escaped for older parsers.
    let safe = json
        .replace('\u{2028}', "\\u2028")
        .replace('\u{2029}', "\\u2029");
    let js=format!("// Generated by Anagoge; do not edit. No runtime dependencies.\nconst catalog = {safe};\nconst source = {};\nexport function lookup(locale, id) {{\n let tag = locale.toLowerCase();\n while (true) {{\n  if (Object.hasOwn(catalog, tag) && Object.hasOwn(catalog[tag], id)) return catalog[tag][id];\n  const i = tag.lastIndexOf('-'); if (i < 0) break; tag=tag.slice(0,i);\n }}\n return Object.hasOwn(catalog[source], id) ? catalog[source][id] : undefined;\n}}\n",serde_json::to_string(&src.locale).map_err(|e|e.to_string())?);
    let csv = godot_locales.as_ref().map(|locales| {
        // Godot CSV uses locale columns; Godot performs translation lookup and callers interpolate placeholders.
        let mut csv = String::from("keys");
        for language in locales {
            csv.push(',');
            csv.push_str(&csv_field(language));
        }
        csv.push('\n');
        for m in &src.messages {
            csv.push_str(&csv_field(&m.id));
            for language in &languages {
                csv.push(',');
                csv.push_str(&csv_field(&maps[language][&m.id]));
            }
            csv.push('\n');
        }
        csv
    });
    generated(&out.join("messages.rs"), rs.as_bytes())?;
    generated(&out.join("messages.mjs"), js.as_bytes())?;
    generated(&out.join("messages.json"), format!("{json}\n").as_bytes())?;
    if let Some(csv) = csv {
        generated(&out.join("messages.csv"), csv.as_bytes())?;
    } else {
        eprintln!("Godot CSV not exported; any existing messages.csv is unchanged.");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::godot_locale;

    #[test]
    fn godot_locale_canonical_case_and_supported_shape() {
        assert_eq!(godot_locale("fr").unwrap(), "fr");
        assert_eq!(godot_locale("fr-ca").unwrap(), "fr_CA");
        assert_eq!(godot_locale("sr-latn").unwrap(), "sr_Latn");
        assert_eq!(godot_locale("zh-hant-tw").unwrap(), "zh_Hant_TW");
        assert!(godot_locale("en-001").is_err());
        assert!(godot_locale("en-us-x-test").is_err());
    }
}
