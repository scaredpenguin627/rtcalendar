"""Subset the two bundled CJK fonts to the glyphs the app can actually show.

Bold is only used for app-provided strings (titles, numbers, lunar/festival
names), so it gets the exact data/source character set. Regular also gets
GB2312 so user-typed event titles stay complete.
"""
import io
import os
import pathlib
import subprocess
import sys

ROOT = pathlib.Path("D:/rtcalendar")
ASSETS = ROOT / "rtapp" / "assets"

def gb2312_chars():
    out = set()
    for hi in range(0xA1, 0xF8):
        for lo in range(0xA1, 0xFF):
            try:
                out.add(bytes([hi, lo]).decode("gb2312"))
            except UnicodeDecodeError:
                pass
    return out

def file_chars(paths):
    out = set()
    for path in paths:
        try:
            out.update(io.open(path, encoding="utf-8").read())
        except UnicodeDecodeError:
            out.update(io.open(path, encoding="utf-8", errors="ignore").read())
    return out

app_chars = file_chars(
    [str(ROOT / "data" / "holidays.json")]
    + [str(p) for p in (ROOT / "core" / "src").rglob("*.rs")]
    + [str(p) for p in (ROOT / "rtapp" / "src").rglob("*.rs")]
)
print("app/data glyphs:", len(app_chars))

common = gb2312_chars()
print("gb2312 glyphs:", len(common))

ascii_chars = set(chr(c) for c in range(0x20, 0x7F))
extra = set("·×÷℃「」『』…—～＋＝≪≫›①②③④⑤⑥⑦⑧⑨⑩")

regular_set = app_chars | common | ascii_chars | extra
# no whitespace/newline noise in the text file
regular_set = {c for c in regular_set if c.isprintable() or c == " "}
bold_set = (app_chars | ascii_chars | extra) - {"\n", "\r", "\t", "\u3000"}
bold_set = {c for c in bold_set if c.isprintable() or c == " "}

(ASSETS / "chars-regular.txt").write_text("".join(sorted(regular_set)), encoding="utf-8")
(ASSETS / "chars-bold.txt").write_text("".join(sorted(bold_set)), encoding="utf-8")
print("regular set:", len(regular_set), " bold set:", len(bold_set))

def subset(src, textfile, dst):
    cmd = [
        sys.executable, "-m", "fontTools.subset",
        str(src),
        f"--text-file={textfile}",
        f"--output-file={dst}",
        "--layout-features=*",
        "--no-hinting",
        "--desubroutinize",
        "--drop-tables+=DSIG",
        "--name-IDs=*",
        "--recalc-bounds",
    ]
    subprocess.run(cmd, check=True)
    before = src.stat().st_size
    after = pathlib.Path(dst).stat().st_size
    print(f"{src.name}: {before/1e6:.2f} MB -> {after/1e6:.2f} MB")

subset(ASSETS / "NotoSansSC-Regular.otf", ASSETS / "chars-regular.txt",
       ASSETS / "NotoSansSC-Regular-subset.otf")
subset(ASSETS / "NotoSansSC-Bold.otf", ASSETS / "chars-bold.txt",
       ASSETS / "NotoSansSC-Bold-subset.otf")
