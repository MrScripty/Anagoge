use serde_json::{json, Value};
use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc, Mutex,
    },
    thread,
    time::Duration,
};
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        static N: AtomicUsize = AtomicUsize::new(0);
        let p = std::env::temp_dir().join(format!(
            "anagoge-test-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::SeqCst)
        ));
        fs::create_dir(&p).unwrap();
        Self(p)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn write(path: &Path, value: Value) {
    fs::write(path, serde_json::to_vec_pretty(&value).unwrap()).unwrap();
}
fn source(root: &Path, a: &str, ctx: &str, b: &str) {
    write(
        &root.join("source.json"),
        json!({"version":1,"locale":"en","messages":[{"id":"menu.a","text":a,"context":ctx},{"id":"menu.b","text":b,"context":"Second item"}]}),
    )
}
fn cli(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_anagoge"))
        .args(args)
        .output()
        .unwrap()
}
fn ok(args: &[&str]) -> Output {
    let r = cli(args);
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    r
}
fn read_request(stream: &mut TcpStream) -> (String, Vec<u8>) {
    let mut reader = BufReader::new(stream);
    let mut first = String::new();
    reader.read_line(&mut first).unwrap();
    let mut length = 0;
    loop {
        let mut line = String::new();
        assert!(reader.read_line(&mut line).unwrap() > 0);
        if line == "\r\n" {
            break;
        }
        if let Some((name, value)) = line.split_once(':') {
            if name.eq_ignore_ascii_case("content-length") {
                length = value.trim().parse().unwrap()
            }
        }
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body).unwrap();
    (first, body)
}
fn response(stream: &mut TcpStream, value: Value, chunked: bool) {
    let payload = serde_json::to_vec(&value).unwrap();
    if chunked {
        write!(stream,"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n").unwrap();
        for chunk in payload.chunks(7) {
            write!(stream, "{:X}\r\n", chunk.len()).unwrap();
            stream.write_all(chunk).unwrap();
            stream.write_all(b"\r\n").unwrap()
        }
        stream.write_all(b"0\r\n\r\n").unwrap();
    } else {
        write!(stream,"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",payload.len()).unwrap();
        stream.write_all(&payload).unwrap()
    }
}
struct Server {
    base: String,
    requests: Arc<Mutex<Vec<String>>>,
    behavior: Arc<AtomicUsize>,
    stop: Arc<AtomicUsize>,
    join: Option<thread::JoinHandle<()>>,
}
impl Server {
    fn new() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let requests = Arc::new(Mutex::new(vec![]));
        let behavior = Arc::new(AtomicUsize::new(0));
        let stop = Arc::new(AtomicUsize::new(0));
        let (r, b, s) = (requests.clone(), behavior.clone(), stop.clone());
        let join = thread::spawn(move || {
            while s.load(Ordering::SeqCst) == 0 {
                match listener.accept() {
                    Ok((mut stream, _)) => {
                        // Accepted sockets can inherit nonblocking mode (notably on Windows).
                        // Only the listening socket is polled; read the HTTP request in blocking mode.
                        stream.set_nonblocking(false).unwrap();
                        stream
                            .set_read_timeout(Some(Duration::from_secs(3)))
                            .unwrap();
                        let (first, body) = read_request(&mut stream);
                        if first.starts_with("GET /v1/served-models HTTP/") {
                            r.lock().unwrap().push("models".into());
                            response(
                                &mut stream,
                                json!({"supported_contract_versions":[1],"models":[{"model":"fixture","profile":"local","capabilities":[{"capability":"chat_generation","input_formats":["messages"],"output_formats":["text"],"availability":{"state":"available"}}]},{"model":"image","profile":"local","capabilities":[]},{"model":"blocked","profile":"local","capabilities":[{"capability":"chat_generation","input_formats":["messages"],"output_formats":["text"],"availability":{"state":"unavailable"}}]}]}),
                                true,
                            );
                        } else if first
                            .starts_with("GET /v1/capabilities?model=fixture&profile=local HTTP/")
                        {
                            r.lock().unwrap().push("GET".into());
                            response(
                                &mut stream,
                                json!({"supported_contract_versions":[1],"model":"fixture","profile":"local","capabilities":[{"capability":"chat_generation","input_formats":["messages"],"output_formats":["text"],"availability":{"state":"available"}}]}),
                                false,
                            );
                        } else {
                            assert!(first.starts_with("POST /v1/model-operations HTTP/"));
                            let v: Value = serde_json::from_slice(&body).unwrap();
                            assert_eq!(v["contract_version"], 1);
                            assert_eq!(v["model"], "fixture");
                            assert_eq!(v["profile"], "local");
                            assert_eq!(v["stream"], false);
                            assert_eq!(v["capability"], "chat_generation");
                            assert_eq!(v["input"]["kind"], "messages");
                            assert_eq!(v["output"], "text");
                            let input: Value = serde_json::from_str(
                                v["input"]["messages"][1]["content"].as_str().unwrap(),
                            )
                            .unwrap();
                            assert_eq!(input["source_locale"], "en");
                            assert_eq!(input["target_locale"], "fr");
                            let id = input["id"].as_str().unwrap();
                            r.lock().unwrap().push(id.into());
                            if b.load(Ordering::SeqCst) == 3 {
                                stream.write_all(b"HTTP/1.1 307 Temporary Redirect\r\nLocation: http://127.0.0.1:1/\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").unwrap();
                                continue;
                            }
                            let injected=match b.load(Ordering::SeqCst){1=>"broken".into(),2=>"{\"text\":\"malformed\"".into(),4=>serde_json::to_string(&json!({"text":"A {wrong}"})).unwrap(),_=>serde_json::to_string(&json!({"text":format!("FR {}",input["text"].as_str().unwrap())})).unwrap()};
                            response(
                                &mut stream,
                                json!({"contract_version":1,"request_id":v["request_id"],"result":{"kind":"text","text":injected,"finish_reason":"stop"}}),
                                true,
                            );
                        }
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(5))
                    }
                    Err(e) => panic!("{e}"),
                }
            }
        });
        Self {
            base,
            requests,
            behavior,
            stop,
            join: Some(join),
        }
    }
    fn count(&self) -> usize {
        self.requests.lock().unwrap().len()
    }
}
impl Drop for Server {
    fn drop(&mut self) {
        self.stop.store(1, Ordering::SeqCst);
        let result = self.join.take().unwrap().join();
        if !thread::panicking() {
            result.unwrap();
        }
    }
}
fn generate(root: &str, s: &Server) -> Output {
    cli(&[
        "generate",
        root,
        "fr",
        "--endpoint",
        &s.base,
        "--model",
        "fixture",
        "--profile",
        "local",
        "--timeout",
        "5",
    ])
}
#[test]
fn real_cli_generates_only_missing_or_stale_drafts_and_preserves_failures() {
    let t = Temp::new();
    let root = t.0.to_str().unwrap();
    source(&t.0, "Hello {name}", "Title", "Save");
    let server = Server::new();
    assert!(generate(root, &server).status.success());
    assert_eq!(server.count(), 3);
    let path = t.0.join("locales/fr.json");
    let original = fs::read(&path).unwrap();
    assert!(generate(root, &server).status.success());
    assert_eq!(server.count(), 3);
    assert_eq!(fs::read(&path).unwrap(), original);
    source(&t.0, "Welcome {name}", "Title", "Save");
    assert!(generate(root, &server).status.success());
    assert_eq!(server.count(), 5);
    ok(&["review", root, "fr", "menu.a"]);
    let reviewed = fs::read(&path).unwrap();
    let reviewed_data: Value = serde_json::from_slice(&reviewed).unwrap();
    assert!(reviewed_data["entries"][0].get("model").is_none());
    assert!(reviewed_data["entries"][0].get("profile").is_none());
    source(&t.0, "Greetings {name}", "New context", "Save");
    assert!(generate(root, &server).status.success());
    assert_eq!(server.count(), 5);
    assert_eq!(fs::read(&path).unwrap(), reviewed);
    source(&t.0, "Greetings {name}", "New context", "Save {file}");
    for behavior in [1, 2, 4, 3] {
        server.behavior.store(behavior, Ordering::SeqCst);
        let before = server.count();
        assert!(!generate(root, &server).status.success());
        assert_eq!(server.count(), before + 2);
        assert_eq!(fs::read(&path).unwrap(), reviewed);
    }
    assert!(!cli(&["check", root, "fr", "--release"]).status.success());
    // A wrong placeholder or malformed response never changes the old locale. Review requires matching current placeholders.
    assert!(!cli(&["review", root, "fr", "menu.b"]).status.success());
    assert_eq!(fs::read(&path).unwrap(), reviewed);
    let mut edited: Value = serde_json::from_slice(&reviewed).unwrap();
    edited["entries"][1]["text"] = json!("Vérifié {file}");
    write(&path, edited);
    ok(&["review", root, "fr", "menu.b"]);
    let updated: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(updated["entries"][1]["source_text"], "Save {file}");
    assert_eq!(updated["entries"][1]["reviewed"], true);
    source(&t.0, "Oops {name", "Title", "Save");
    let before = server.count();
    assert!(!generate(root, &server).status.success());
    assert_eq!(server.count(), before);
}
#[test]
fn deterministic_exports_reviewed_only_with_parent_and_source_fallback() {
    let t = Temp::new();
    let root = t.0.to_str().unwrap();
    source(&t.0, "Hello {name}", "Title", "Save");
    let server = Server::new();
    assert!(generate(root, &server).status.success());
    let discovered = ok(&["models", "--endpoint", &server.base]);
    assert_eq!(
        String::from_utf8(discovered.stdout).unwrap().trim(),
        "{\"model\":\"fixture\",\"profile\":\"local\"}"
    );
    ok(&["check", root, "fr", "--release", "--drafts"]);
    assert!(!cli(&["check", root, "fr", "--release"]).status.success());
    assert!(!cli(&["check", root, "fr-ca", "--release", "--drafts"])
        .status
        .success());
    ok(&["review", root, "fr", "menu.a"]);
    let output = t.0.join("out");
    let out = output.to_str().unwrap();
    ok(&["export", root, out, "fr-ca", "fr"]);
    let files = [
        "messages.rs",
        "messages.mjs",
        "messages.json",
        "messages.csv",
    ];
    let original: Vec<_> = files
        .iter()
        .map(|f| fs::read(output.join(f)).unwrap())
        .collect();
    ok(&["export", root, out, "fr", "fr-ca"]);
    for (i, f) in files.iter().enumerate() {
        assert_eq!(fs::read(output.join(f)).unwrap(), original[i]);
    }
    let maps: Value = serde_json::from_slice(&original[2]).unwrap();
    assert_eq!(maps["fr-ca"]["menu.a"], "FR Hello {name}");
    assert_eq!(maps["fr"]["menu.b"], "Save");
    assert!(!cli(&["export", root, out, "fr", "--release"])
        .status
        .success());
    let old = fs::read(output.join("messages.json")).unwrap();
    assert_eq!(old, original[2]);
    ok(&["export", root, out, "fr", "--release", "--drafts"]);
    let ai: Value =
        serde_json::from_slice(&fs::read(output.join("messages.json")).unwrap()).unwrap();
    assert_eq!(ai["fr"]["menu.b"], "FR Save");
    assert!(
        !cli(&["export", root, out, "fr-ca", "--release", "--drafts"])
            .status
            .success()
    );
    ok(&["review", root, "fr", "menu.b"]);
    ok(&["check", root, "fr", "--release"]);
    ok(&["export", root, out, "fr", "--release"]);
    let r = fs::read_to_string(output.join("messages.rs")).unwrap();
    assert!(r.contains("FR Save"));
    let script = t.0.join("runtime.rs");
    fs::write(&script,format!("include!({:?}); fn main() {{ assert_eq!(lookup(\"fr-CA\",\"menu.a\"),Some(\"FR Hello {{name}}\")); assert_eq!(lookup(\"de\",\"menu.b\"),Some(\"Save\")); assert_eq!(lookup(\"fr\",\"missing\"),None); }}",output.join("messages.rs"))).unwrap();
    let binary = t.0.join(if cfg!(windows) {
        "runtime.exe"
    } else {
        "runtime"
    });
    let compile = Command::new("rustc")
        .arg(&script)
        .arg("-o")
        .arg(&binary)
        .output()
        .unwrap();
    assert!(
        compile.status.success(),
        "{}",
        String::from_utf8_lossy(&compile.stderr)
    );
    assert!(Command::new(binary).status().unwrap().success());
    assert!(!cli(&[
        "generate",
        root,
        "fr",
        "--endpoint",
        "http://example.org:80",
        "--model",
        "fixture",
        "--profile",
        "local"
    ])
    .status
    .success());
}
