use std::{fs, process::Command};

#[test]
fn unsupported_godot_locale_does_not_block_other_outputs_when_opted_out() {
    let root = std::env::temp_dir().join(format!("anagoge-godot-export-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let source = root.join("source.json");
    let out = root.join("generated");
    fs::write(
        &source,
        r#"{"version":1,"locale":"en","messages":[{"id":"test.message","text":"Hello","context":"Caption"}]}"#,
    ).unwrap();
    let run = |extra: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_anagoge"))
            .arg("export")
            .arg(&root)
            .arg(&out)
            .args(extra)
            .output()
            .unwrap()
    };
    let rejected = run(&["en-001"]);
    assert!(!rejected.status.success());
    assert!(String::from_utf8_lossy(&rejected.stderr).contains("--no-godot"));
    assert!(!out.exists());
    let first = run(&["fr-ca"]);
    assert!(first.status.success());
    let csv = out.join("messages.csv");
    let original = fs::read(&csv).unwrap();
    assert!(String::from_utf8_lossy(&original).starts_with("keys,\"en\",\"fr_CA\"\n"));
    let other = run(&["en-001", "--no-godot"]);
    assert!(other.status.success());
    assert_eq!(fs::read(&csv).unwrap(), original);
    let value: serde_json::Value =
        serde_json::from_slice(&fs::read(out.join("messages.json")).unwrap()).unwrap();
    assert_eq!(value["en-001"]["test.message"], "Hello");
    let _ = fs::remove_dir_all(root);
}
