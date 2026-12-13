"""Check installed content, binary type, metadata and all file hashes."""
import hashlib
import json
from pathlib import Path
import sys
import tomllib
import zipfile

root = Path(__file__).resolve().parents[1]
spec = tomllib.loads((root / "gizlet.toml").read_text())
archives = [Path(p) for p in sys.argv[1:]] or sorted((root / "dist").glob("*.gzl"))
if not archives:
    raise SystemExit("No packages found")
for archive in archives:
    with zipfile.ZipFile(archive) as z:
        names = z.namelist()
        assert len(set(names)) == len(names)
        assert all(not Path(n).is_absolute() and ".." not in Path(n).parts for n in names)
        manifest = json.loads(z.read("manifest.json"))
        target = manifest["target"]
        profile, = [p for p in spec["packages"] if p["target"] == target]
        for k in ("id", "version", "name", "names", "description", "descriptions",
                  "runtime", "kind", "platform", "color"):
            assert manifest[k] == spec[k], (archive, k)
        for k in ("target", "tier", "entry"):
            assert manifest[k] == profile[k], (archive, k)
        assert manifest["schema"] == 3
        assert archive.name == "{id}-{version}-{target}-{tier}.gzl".format(**manifest)
        checks = dict(line.split("  ", 1)[::-1] for line in z.read("CHECKSUMS").decode().splitlines())
        assert set(checks) == set(names) - {"CHECKSUMS"}
        for path, expected in checks.items():
            assert hashlib.sha256(z.read(path)).hexdigest() == expected, path
        assert z.read("icon.png") == (root / spec["icon"]).read_bytes()
        exe = z.read(profile["entry"])
        if target.startswith("aarch64"):
            assert exe[:6] == b"\x7fELF\x02\x01" and int.from_bytes(exe[18:20], "little") == 183
            assert z.getinfo(profile["entry"]).external_attr >> 16 & 0o111
            assert b"libraylib.so.600" in exe
            for path in (root / "assets").rglob("*"):
                if path.is_file() and path.suffix in (".ogg", ".json", ".ttf", ".pcm"):
                    assert z.read(str(path.relative_to(root))) == path.read_bytes(), path
        else:
            assert b"/sdk/input/1.js" in exe
            assert z.read("pulse_parade.wasm")[:4] == b"\0asm"
            data = z.read("pulse_parade.data")
            for path in (root / "assets").rglob("*"):
                if not path.is_file() or path.suffix not in (".ogg",".pcm"): continue
                assert path.read_bytes() in data, path
        print(f"{archive.name}: verified {len(checks)} hashes and bundled music")
