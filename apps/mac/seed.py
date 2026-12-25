#!/usr/bin/env python3
"""A transcript with its recording, for the smoke test:  seed.py FOLDER"""
import json, struct, sys, wave
from pathlib import Path

folder = Path(sys.argv[1])
folder.mkdir(parents=True, exist_ok=True)
said = [(0, "Thank you for coming, Ola. Shall we start with the winter in Tromso?"), (1, "Yes, it was dark, and nobody had told me how long it would last."),
        (1, "I came in November, with Isaksen."), (0, "What did you do in the evenings?"), (1, "We skied, mostly, Isachsen and I. The neighbours had lights along the whole track.")]
turns, t = [], 0.5
for who, text in said:
    words, at = [], 0
    for w in text.split(" "):
        words.append([at, len(w), round(t, 2), round(t + 0.35, 2), 0.3 if w.startswith("Tromso") or w == "skied," else 0.95])
        at += len(w) + 1
        t += 0.4
    turns.append({"speaker": who, "text": text, "words": words, "start": words[0][2], "end": words[-1][3], "lang": "en"})
    t += 0.6
with wave.open(str(folder / "interview.wav"), "wb") as f:
    f.setparams((1, 2, 16000, 0, "NONE", ""))
    f.writeframes(b"".join(struct.pack("<h", (i * 40 % 1600) - 800 if i // 4000 % 2 else 0) for i in range(int((t + 1) * 16000))))
(folder / "interview.ravn").write_text(json.dumps({"ravn": 1, "media": "interview.wav", "duration": t + 1, "heard": t + 1, "finished": True, "checked": turns[0]["end"],
    "speakers": [{"name": "Kari"}, {"name": "Speaker 2"}], "turns": turns}))
