"""Qualify actual Godot native CSV import and GDScript/C#; developer/CI only."""
import hashlib
from pathlib import Path
import platform
import subprocess
import tempfile
import urllib.request
import zipfile

VERSION = "4.6.3"
RELEASE = f"https://github.com/godotengine/godot-builds/releases/download/{VERSION}-stable/"
# Official https://github.com/godotengine/godot-builds/releases/expanded_assets/4.6.3-stable
ASSETS = {
    "Linux": ("linux_x86_64.zip", "702a8a6785060203fd46373adf864586ecf0c377ac685d7107dde66b1eba0a9e"),
    "Darwin": ("macos.universal.zip", "380bf3cd0c9a8a9a7c7fd907a70c0372857445f04fee3509dbfa79846c314573"),
    "Windows": ("win64.zip", "0015a6f2fab16e255919380864e8b5320017b1258c01121d5521b133dbe705f6"),
}
ROOT = Path(__file__).resolve().parents[2]
PROJECT = ROOT / "examples/godot/project"

def run(command, *, cwd=ROOT, marker=None):
    print("+", " ".join(map(str, command)), flush=True)
    result = subprocess.run(command, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                            encoding="utf-8", errors="replace", timeout=300, check=False)
    print(result.stdout, flush=True)
    if result.returncode or (marker and marker not in result.stdout):
        raise RuntimeError(f"Command failed ({result.returncode}), expected marker {marker!r}")

def download_engine(directory):
    system = platform.system()
    suffix, expected = ASSETS[system]
    filename = f"Godot_v{VERSION}-stable_mono_{suffix}"
    archive = directory / filename
    with urllib.request.urlopen(RELEASE + filename, timeout=120) as response, archive.open("wb") as output:
        digest = hashlib.sha256()
        while chunk := response.read(1024 * 1024):
            output.write(chunk)
            digest.update(chunk)
    if digest.hexdigest() != expected:
        raise ValueError("Official Godot archive SHA-256 mismatch")
    print(f"Verified {filename}: {expected}", flush=True)
    target = directory / "engine"
    if system == "Darwin":
        subprocess.run(["ditto", "-x", "-k", archive, target], check=True)
        engines = list(target.glob("**/*.app/Contents/MacOS/Godot"))
        if not engines:
            engines = list(target.glob("**/*.app/Contents/MacOS/Godot_mono"))
    else:
        with zipfile.ZipFile(archive) as contents:
            contents.extractall(target)
        if system == "Linux":
            engines = [p for p in target.glob("**/Godot_v*linux*x86_64") if p.is_file()]
            for executable in engines:
                executable.chmod(0o755)
        else:
            engines = list(target.glob("**/*_console.exe"))
    if len(engines) != 1:
        raise RuntimeError(f"Expected one Godot executable, got {engines!r}")
    return engines[0]

def main():
    with tempfile.TemporaryDirectory(prefix="anagoge-godot-") as temp:
        directory = Path(temp)
        godot = download_engine(directory)
        run([godot, "--version"], marker=f"{VERSION}.stable.mono")
        run(["dotnet", "--version"], cwd=PROJECT, marker="8.0.")
        generated = directory / "generated"
        run(["cargo", "run", "--locked", "--", "export", "examples/godot/catalog",
             generated, "fr", "fr-ca", "zh-hant-tw", "--drafts"])
        (PROJECT / "messages.csv").write_bytes((generated / "messages.csv").read_bytes())
        run([godot, "--headless", "--path", PROJECT, "--editor", "--import"])
        for locale in ("en", "fr", "fr_CA", "zh_Hant_TW"):
            path = PROJECT / f"messages.{locale}.translation"
            if not path.is_file() or path.stat().st_size == 0:
                raise RuntimeError(f"Native CSV importer did not create {path}")
        run(["dotnet", "build", "AnagogeGodotSmoke.csproj", "--configuration", "Debug"], cwd=PROJECT)
        run([godot, "--headless", "--path", PROJECT, "res://smoke_gd.tscn"], marker="ANAGOGE_GDSCRIPT_PASS 12")
        run([godot, "--headless", "--path", PROJECT, "res://smoke_cs.tscn"], marker="ANAGOGE_CSHARP_PASS 12")
        print(f"Anagoge Godot GDScript and C# headless qualification passed on {platform.system()} {platform.machine()}", flush=True)

if __name__ == "__main__":
    main()
