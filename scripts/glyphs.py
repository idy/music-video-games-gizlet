"""Collect the CJK glyphs used in the game for small handheld atlases."""
from pathlib import Path
src = Path(__file__).resolve().parent.parent / "src"
chars = {c for f in src.rglob("*.rs") for c in f.read_text(encoding="utf-8") if ord(c) >= 0x2E80}
chars.update(c for c in (src.parent/"assets/library.json").read_text() if ord(c)>=0x2E80)
(src / "glyphs.txt").write_text("".join(sorted(chars)) + "\n", encoding="utf-8")
