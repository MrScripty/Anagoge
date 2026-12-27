mod catalog;
mod export;
mod pumas;
use catalog::Result;
use std::{path::Path, process::ExitCode};
const USAGE:&str="Anagoge — local developer-time localization\n\
Usage:\n\
  anagoge models --endpoint http://127.0.0.1:PORT\n\
  anagoge status ROOT LOCALE\n\
  anagoge generate ROOT LOCALE --endpoint http://127.0.0.1:PORT --model ALIAS --profile PROFILE [--timeout SECONDS]\n\
  anagoge review ROOT LOCALE ID\n\
  anagoge check ROOT LOCALE [--release] [--drafts]\n\
  anagoge export ROOT OUT LOCALE [LOCALE...] [--release] [--drafts] [--no-godot]\n";
fn run(args: Vec<String>) -> Result<()> {
    if args.is_empty() || (args.len() == 1 && matches!(args[0].as_str(), "--help" | "help")) {
        print!("{USAGE}");
        return Ok(());
    }
    let command = &args[0];
    if command == "models" && args.len() == 3 && args[1] == "--endpoint" {
        for (model, profile) in pumas::models(&args[2])? {
            println!("{}", serde_json::json!({"model":model,"profile":profile}));
        }
        return Ok(());
    }
    if args.len() < 3 {
        return Err(USAGE.into());
    }
    let root = Path::new(&args[1]);
    match command.as_str() {
        "status" | "check" => {
            let mut strict = false;
            let mut drafts = false;
            for a in &args[3..] {
                match a.as_str() {
                    "--release" if command == "check" && !strict => strict = true,
                    "--drafts" if command == "check" && !drafts => drafts = true,
                    _ => return Err(USAGE.into()),
                }
            }
            if drafts && !strict {
                return Err(USAGE.into());
            }
            let s = catalog::source(root)?;
            let (l, _) = catalog::locale(root, &args[2])?;
            if l.locale == s.locale {
                return Err("select a target locale".into());
            }
            let (missing, stale, draft, reviewed, orphan) = catalog::coverage(&s, &l);
            println!("{}: reviewed={reviewed} draft={draft} stale={stale} missing={missing} orphan={orphan}",l.locale);
            if strict && (missing + stale + orphan > 0 || (!drafts && draft > 0)) {
                return Err("release coverage incomplete".into());
            }
            if strict && drafts && draft > 0 {
                eprintln!("AI/draft release explicitly requested; {draft} translation(s) not human-reviewed");
            }
            Ok(())
        }
        "review" if args.len() == 4 => catalog::review(root, &args[2], &args[3]),
        "generate" => {
            let mut endpoint = None;
            let mut model = None;
            let mut profile = None;
            let mut timeout = 120u64;
            let mut timeout_seen = false;
            let mut opts = args[3..].chunks_exact(2);
            if !opts.remainder().is_empty() {
                return Err(USAGE.into());
            }
            for pair in &mut opts {
                match pair[0].as_str() {
                    "--endpoint" if endpoint.is_none() => endpoint = Some(pair[1].as_str()),
                    "--model" if model.is_none() => model = Some(pair[1].as_str()),
                    "--profile" if profile.is_none() => profile = Some(pair[1].as_str()),
                    "--timeout" if !timeout_seen => {
                        timeout = pair[1].parse().map_err(|_| "invalid timeout")?;
                        timeout_seen = true;
                    }
                    _ => return Err(USAGE.into()),
                }
            }
            let n = pumas::generate(
                root,
                &args[2],
                endpoint.ok_or("explicit --endpoint required")?,
                model.ok_or("explicit --model required")?,
                profile.ok_or("explicit --profile required")?,
                timeout,
            )?;
            println!("generated {n} draft(s)");
            Ok(())
        }
        "export" if args.len() >= 4 => {
            let mut languages = vec![];
            let mut strict = false;
            let mut drafts = false;
            let mut no_godot = false;
            for a in &args[3..] {
                match a.as_str() {
                    "--release" if !strict => strict = true,
                    "--drafts" if !drafts => drafts = true,
                    "--no-godot" if !no_godot => no_godot = true,
                    x if !x.starts_with('-') => languages.push(x.to_owned()),
                    _ => return Err(USAGE.into()),
                }
            }
            if languages.is_empty() {
                return Err(USAGE.into());
            }
            export::export(
                root,
                Path::new(&args[2]),
                &languages,
                drafts,
                strict,
                no_godot,
            )
        }
        _ => Err(USAGE.into()),
    }
}
fn main() -> ExitCode {
    match run(std::env::args().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("anagoge: {e}");
            ExitCode::FAILURE
        }
    }
}
