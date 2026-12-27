use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};
pub type Result<T> = std::result::Result<T, String>;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub version: u32,
    pub locale: String,
    pub messages: Vec<Message>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Message {
    pub id: String,
    pub text: String,
    pub context: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Locale {
    pub version: u32,
    pub locale: String,
    pub entries: Vec<Entry>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub id: String,
    pub source_text: String,
    pub source_context: String,
    pub text: String,
    pub reviewed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<String>,
}

pub fn locale_valid(s: &str) -> bool {
    let mut parts = s.split('-');
    let Some(first) = parts.next() else {
        return false;
    };
    (2..=8).contains(&first.len())
        && first.bytes().all(|c| c.is_ascii_lowercase())
        && s.len() <= 40
        && parts.all(|p| {
            !p.is_empty()
                && p.len() <= 8
                && p.bytes()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        })
}
fn id_valid(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 128
        && s.as_bytes()[0].is_ascii_alphabetic()
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))
}
pub fn slots(text: &str) -> Result<BTreeMap<String, usize>> {
    if text.trim().is_empty()
        || text.len() > 16384
        || text
            .chars()
            .any(|c| c.is_control() && c != '\n' && c != '\t')
    {
        return Err(
            "text must be nonempty UTF-8, at most 16 KiB, without unsupported controls".into(),
        );
    }
    let mut names = BTreeMap::new();
    let mut rest = text;
    while let Some(i) = rest.find(['{', '}']) {
        if rest.as_bytes()[i] == b'}' {
            return Err("unmatched '}'".into());
        }
        let after = &rest[i + 1..];
        let j = after.find('}').ok_or("unmatched '{'")?;
        let name = &after[..j];
        if name.is_empty()
            || !name.as_bytes()[0].is_ascii_alphabetic()
            || !name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
        {
            return Err(format!(
                "invalid placeholder {{{name}}}; only named ASCII placeholders are supported"
            ));
        }
        *names.entry(name.to_owned()).or_insert(0) += 1;
        rest = &after[j + 1..];
    }
    Ok(names)
}
pub fn valid_translation(source: &str, target: &str) -> Result<()> {
    if slots(source)? != slots(target)? {
        return Err("placeholder names and occurrence counts must match source".into());
    }
    Ok(())
}
fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T> {
    let data = fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_slice(&data).map_err(|e| format!("{}: {e}", path.display()))
}
pub fn source(root: &Path) -> Result<Source> {
    let mut v: Source = read_json(&root.join("source.json"))?;
    if v.version != 1 || !locale_valid(&v.locale) {
        return Err("unsupported source version or locale (use lowercase hyphen tags)".into());
    }
    let mut seen = BTreeSet::new();
    for m in &v.messages {
        if !id_valid(&m.id) || !seen.insert(m.id.clone()) {
            return Err(format!("invalid or duplicate source ID {}", m.id));
        }
        if m.context.trim().is_empty() || m.context.len() > 4096 {
            return Err(format!(
                "{}: context must be nonempty and <=4096 bytes",
                m.id
            ));
        }
        slots(&m.text).map_err(|e| format!("{}: {e}", m.id))?;
    }
    v.messages.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(v)
}
pub fn locale_path(root: &Path, language: &str) -> Result<PathBuf> {
    if !locale_valid(language) {
        return Err("invalid locale; use lowercase hyphen tags such as fr-ca".into());
    }
    Ok(root.join("locales").join(format!("{language}.json")))
}
pub fn locale(root: &Path, language: &str) -> Result<(Locale, Option<Vec<u8>>)> {
    locale_for_review(root, language, None)
}
fn locale_for_review(
    root: &Path,
    language: &str,
    review_id: Option<&str>,
) -> Result<(Locale, Option<Vec<u8>>)> {
    let path = locale_path(root, language)?;
    let raw = match fs::read(&path) {
        Ok(x) => Some(x),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    let mut v: Locale = match raw.as_deref() {
        Some(data) => {
            serde_json::from_slice(data).map_err(|e| format!("{}: {e}", path.display()))?
        }
        None => Locale {
            version: 1,
            locale: language.into(),
            entries: vec![],
        },
    };
    if v.version != 1 || v.locale != language {
        return Err(format!("{}: mismatched locale/version", path.display()));
    }
    let mut seen = BTreeSet::new();
    for e in &v.entries {
        if !id_valid(&e.id) || !seen.insert(e.id.clone()) {
            return Err(format!("invalid or duplicate locale ID {}", e.id));
        }
        if review_id != Some(e.id.as_str()) {
            valid_translation(&e.source_text, &e.text).map_err(|x| format!("{}: {x}", e.id))?;
        } else {
            slots(&e.text).map_err(|x| format!("{}: {x}", e.id))?;
        }
    }
    v.entries.sort_by(|a, b| a.id.cmp(&b.id));
    Ok((v, raw))
}
pub fn fresh(e: &Entry, m: &Message) -> bool {
    e.source_text == m.text && e.source_context == m.context
}
pub fn entry<'a>(l: &'a Locale, id: &str) -> Option<&'a Entry> {
    l.entries.iter().find(|e| e.id == id)
}
static TEMP: AtomicU64 = AtomicU64::new(0);
pub fn atomic_write(path: &Path, bytes: &[u8], expected: Option<&[u8]>) -> Result<()> {
    let dir = path.parent().ok_or("path must have a parent")?;
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let actual = match fs::read(path) {
        Ok(x) => Some(x),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return Err(e.to_string()),
    };
    if actual.as_deref() != expected {
        return Err(format!(
            "{} changed since read; not writing",
            path.display()
        ));
    }
    if actual.as_deref() == Some(bytes) {
        return Ok(());
    }
    let name = path
        .file_name()
        .ok_or("missing file name")?
        .to_string_lossy();
    let tmp = dir.join(format!(
        ".{name}.{}.{}.tmp",
        std::process::id(),
        TEMP.fetch_add(1, Ordering::Relaxed)
    ));
    let operation = (|| -> Result<()> {
        let mut f = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp)
            .map_err(|e| e.to_string())?;
        f.write_all(bytes)
            .and_then(|_| f.sync_all())
            .map_err(|e| e.to_string())?;
        drop(f);
        let again = match fs::read(path) {
            Ok(x) => Some(x),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => return Err(e.to_string()),
        };
        if again.as_deref() != expected {
            return Err(format!("{} changed during write", path.display()));
        }
        fs::rename(&tmp, path).map_err(|e| format!("atomic replace {}: {e}", path.display()))?;
        Ok(())
    })();
    if operation.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    operation
}
pub fn replace_locale(root: &Path, l: &mut Locale, prior: Option<&[u8]>) -> Result<()> {
    l.entries.sort_by(|a, b| a.id.cmp(&b.id));
    let mut bytes = serde_json::to_vec_pretty(l).map_err(|e| e.to_string())?;
    bytes.push(b'\n');
    atomic_write(&locale_path(root, &l.locale)?, &bytes, prior)
}
pub fn coverage(src: &Source, l: &Locale) -> (usize, usize, usize, usize, usize) {
    let (mut missing, mut stale, mut draft, mut reviewed, mut orphan) = (0, 0, 0, 0, 0);
    for m in &src.messages {
        match entry(l, &m.id) {
            None => missing += 1,
            Some(e) if !fresh(e, m) => stale += 1,
            Some(e) if e.reviewed => reviewed += 1,
            Some(_) => draft += 1,
        }
    }
    for e in &l.entries {
        if !src.messages.iter().any(|m| m.id == e.id) {
            orphan += 1
        }
    }
    (missing, stale, draft, reviewed, orphan)
}
pub fn review(root: &Path, language: &str, id: &str) -> Result<()> {
    let src = source(root)?;
    if src.locale == language {
        return Err("source locale does not need review".into());
    }
    let m = src
        .messages
        .iter()
        .find(|m| m.id == id)
        .ok_or("unknown source ID")?;
    let (mut l, raw) = locale_for_review(root, language, Some(id))?;
    let e = l
        .entries
        .iter_mut()
        .find(|e| e.id == id)
        .ok_or("missing translation")?;
    valid_translation(&m.text, &e.text)?;
    e.source_text = m.text.clone();
    e.source_context = m.context.clone();
    e.reviewed = true;
    e.model = None;
    e.profile = None;
    replace_locale(root, &mut l, raw.as_deref())
}
