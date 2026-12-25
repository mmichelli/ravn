#!/usr/bin/env python3
"""Every text the app shows has a Norwegian translation, with the same {holes}, and none is left over."""
import json, re, sys
from pathlib import Path

root = Path(__file__).resolve().parent.parent
texts = set()
for file in ["crates/gtk/src/window.rs", "crates/gtk/src/main.rs", "crates/core/src/export.rs", "crates/core/src/saver.rs", "crates/core/src/voices.rs", "crates/core/src/import.rs", "crates/core/src/project.rs", "crates/core/src/keys.rs", "crates/gtk/src/commands.rs", "crates/service/src/main.rs"]:
    source = (root / file).read_text().split("#[cfg(test)]")[0]
    source = re.sub(r"^\s*//.*$", "", source, flags=re.M)
    for text in re.findall(r'"((?:[^"\\]|\\.)*)"', source):
        text = text.replace('\\"', '"')
        # What is shown starts with a capital or a number to be filled in; names of actions, icons and styles do not.
        if re.search(r"[A-Za-z]{2}", re.sub(r"\{\w*\}", "", text)) and re.match(r"\"?[A-Z{]", text) and re.search(r"[a-z]{2}", text) and not re.search(r"[<>]|\{\}|\{:", text): texts.add(text)
same = {line for line in (root / "crates/core/src/words/same.txt").read_text().splitlines() if line}
# The other two apps ask for their texts by name.
for file in [*(root / "apps/mac/Sources").rglob("*.swift"), *(root / "apps/windows").glob("*.cs")]:
    source = re.sub(r"^\s*//.*$", "", file.read_text(), flags=re.M)
    others = {t for t in re.findall(r'"((?:[^"\\]|\\.)*)"', source)}
    elsewhere = globals().setdefault("elsewhere", set()); elsewhere |= others
words = json.loads((root / "crates/core/src/words/nb.json").read_text())
wrong = [f"no translation: {t}" for t in sorted(texts - words.keys() - same)]
wrong += [f"not used: {t}" for t in sorted(words.keys() - texts - elsewhere - {"_language", "Stop"} - {f"{by} s" for by in ("−1", "−0.1", "+0.1", "+1")})]
hole = lambda s: set(re.findall(r"\{(\w+)\}", s))
wrong += [f"other holes: {k}" for k, v in words.items() if hole(k) != hole(v)]
print("\n".join(wrong) or f"{len(words)} texts, all of them in Norwegian")
sys.exit(bool(wrong))
