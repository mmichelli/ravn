#!/usr/bin/env python3
"""Does what Paper.swift does, step for step, against the real service: types faster than it answers,
while an engine writes turns at the end, and checks that the screen and the saved file are the same.

    apps/mac/try-service.py target/release/ravn-service [ROUNDS]
"""
import json, os, queue, random, re, subprocess, sys, tempfile, threading, time
from pathlib import Path

root = Path(__file__).resolve().parent.parent.parent
service, rounds = Path(sys.argv[1]).resolve(), int(sys.argv[2]) if len(sys.argv) > 2 else 12
BREAKS = "\n\r\u2028\u2029"
wide = lambda s: list(s.encode("utf-16-le")[i:i + 2] for i in range(0, 2 * len(s.encode("utf-16-le")) // 2, 2))
plain = lambda units: b"".join(units).decode("utf-16-le")
NL = wide("\n")[0]
low = lambda u: 0xDC <= u[1] < 0xE0


class Window:
    def __init__(self, data, engine, models, seed):
        self.p = subprocess.Popen([service], stdin=subprocess.PIPE, stdout=subprocess.PIPE)
        self.come, self.id, self.dice = queue.Queue(), 0, random.Random(seed)
        self.text, self.rows, self.state, self.sent, self.awaited, self.before = [], [], None, [], None, None
        self.merged = False
        self.rebased = self.crossed = self.events = 0
        threading.Thread(target=lambda: [self.come.put(json.loads(l)) for l in self.p.stdout], daemon=True).start()
        self.hello = self.wait(self.ask("hello", data_dir=str(data), engine=str(engine), models=str(models), system="en-GB"))

    def ask(self, cmd, **with_):
        self.id += 1
        self.p.stdin.write((json.dumps({"cmd": cmd, "id": self.id, **with_}) + "\n").encode())
        self.p.stdin.flush()
        return self.id

    def wait(self, id):
        while True:
            r = self.come.get(timeout=20)
            self.take(r)
            if r.get("id") == id: return r

    # Paper.swift, from here on.
    def past(self, at):
        for a, n, new, _, _ in self.sent:
            if at >= a: at = at + len(new) - n if at >= a + n else a + len(new)
        return at

    def now(self, at):
        at = self.past(at)
        if self.before and self.before[1] <= at: at = max(self.before[1], at + len(self.text) - len(self.before[0]))
        return at

    def put(self, at, n, new):
        assert 0 <= at and at + n <= len(self.text), (at, n, len(self.text))
        self.text[at:at + n] = new

    def take(self, r):
        if "opened" in r: self.text, self.rows = wide(r["opened"]["text"]), []
        self.events += "event" in r
        c = r.get("change")
        if self.sent and self.sent[0][4] == r.get("id"):
            at, n, new, was, _ = self.sent.pop(0)
            if not self.agrees(new, was, c):
                self.rebased += 1
                since = self.sent
                for e in reversed(since): self.put(e[0], len(e[2]), e[3])
                self.put(at, len(new), was)
                if c: self.put(c["at"], c["removed"], wide(c["text"]))
                for e in since: self.put(e[0], e[1], e[2])
        elif c:
            self.crossed += bool(self.sent or self.before)
            at = self.past(c["at"])
            if self.before and at >= self.before[1]: self.before[0][at:at + c["removed"]] = wide(c["text"])
            # The place first: `before` has just been changed, the screen not yet, just as in Swift.
            self.put(self.now(c["at"]) if not self.before else at + len(self.text) - (len(self.before[0]) - len(wide(c["text"])) + c["removed"]), c["removed"], wide(c["text"]))
        # Paper.swift leaves rows that do not fit alone, so there may be none.
        if "rows" in r: assert r["rows"]["from"] + r["rows"]["removed"] <= len(self.rows), r["rows"]
        if "rows" in r: self.rows[r["rows"]["from"]:r["rows"]["from"] + r["rows"]["removed"]] = r["rows"]["rows"]
        self.state = r.get("state", self.state)
        self.merged |= bool(self.state) and None in self.state["speakers"]
        if r.get("id") == self.awaited: self.awaited = None

    def agrees(self, new, was, c):
        if c is None: return new == was
        t = wide(c["text"])
        if len(t) - c["removed"] != len(new) - len(was): return False
        return bool(self.sent or self.before) or self.text[c["at"]:c["at"] + len(t)] == t

    def tell(self, at, n, new, was):
        self.sent.append((at, n, new, was, self.ask("edit", at=at, removed=n, text=plain(new))))

    def user(self):
        d = self.dice
        def place():
            p = len(self.text) if d.random() < 0.25 else d.randint(0, len(self.text))
            return p + (p < len(self.text) and low(self.text[p]))
        if self.before:
            if d.random() < 0.5:  # another letter being composed
                at, n = self.before[1], self.mark
                new = wide(d.choice(["´", "か", "かな", "e"]))
                self.put(at, n, new); self.mark = len(new); return
            at, n = self.before[1], self.mark
            new = wide(d.choice(["é", "仮名", "", "ê🐦"]))
            self.put(at, n, new)
            old, self.before = self.before[0], None
            head = 0
            while head < min(len(old), len(self.text)) and old[head] == self.text[head]: head += 1
            if head and 0xD8 <= old[head - 1][1] < 0xDC: head -= 1
            tail = 0
            while tail < min(len(old), len(self.text)) - head and old[-1 - tail] == self.text[-1 - tail]: tail += 1
            if tail and low(old[-tail]): tail -= 1
            gone, new = old[head:len(old) - tail], self.text[head:len(self.text) - tail]
            if not gone and not new: return
            if NL in gone:
                self.put(head, len(new), gone); self.awaited = self.ask("edit", at=head, removed=len(gone), text=plain(new))
            else: self.tell(head, len(gone), new, gone)
            return
        what = d.random()
        a, z = sorted((place(), place()))
        z = min(z, a + d.choice([0, 0, 0, 1, 2, 8]))
        z += z < len(self.text) and low(self.text[z])
        if what < 0.08: self.awaited = self.ask(d.choice(["undo", "redo"])); return
        if what < 0.10: self.awaited = self.ask("replace", text="e", whole=False, also=["hei"], **{"with": "🐦!"}); return
        if what < 0.13: self.ask("speaker", **{"from": a, "to": z, "who": d.randint(0, 2)}); return
        if what < 0.15: self.ask("rename", who=d.randint(0, 2), text=d.choice(["Kari", "Ola", "Speaker 1"])); return
        if what < 0.22:
            self.before = [list(self.text), a]
            new = wide("´")
            self.put(a, z - a, new); self.mark = len(new); return
        text = d.choice(["", "x", "x", "y", " ", "\n", "🐦", "to ord", "å\nø", " \n ", "a\r\nb", "\u2028"])
        new, was = wide(text), self.text[a:z]
        if a == z and not new: return
        if NL in was or any(b in text for b in BREAKS): self.awaited = self.ask("edit", at=a, removed=z - a, text=text)
        else: self.put(a, z - a, new); self.tell(a, z - a, new, was)

    def right(self):
        lines = plain(self.text).split("\n")
        assert len(self.rows) == len(lines) or not self.text, (len(self.rows), len(lines))
        for row, line in zip(self.rows, lines):
            for at, n in row["doubts"]: assert " " not in plain(wide(line)[at:at + n]) and at + n <= len(wide(line)), (row, line)


def pretend_models(folder):
    """Files as long as the real ones, with nothing in them."""
    for name, size in re.findall(r'file\("([^"]+)", "[^"]+", (\d+)', (root / "crates/core/src/models.rs").read_text()):
        f = folder / name
        f.parent.mkdir(parents=True, exist_ok=True)
        with f.open("wb") as x: x.truncate(int(size))


total, merged = [0, 0, 0], 0
for seed in range(rounds):
    with tempfile.TemporaryDirectory() as t:
        t = Path(t)
        pretend_models(t / "models")
        sound, engine = t / "talk.wav", t / "engine"
        sound.write_bytes(b"sound")
        engine.write_text("#!/usr/bin/env python3\nimport json, time\nsay = lambda **k: print(json.dumps(k), flush=True)\nsay(kind='opened', duration=400.0)\n"
            "for i in range(200):\n    time.sleep(0.002)\n    say(kind='turn', heard=i + 1.0, turn=dict(speaker=i % 3, text='hei du \U0001f389 der', words=[[0, 3, i, i + .2, .9], [4, 2, i + .2, i + .4, .2], [7, 1, i + .4, i + .5, .9], [9, 3, i + .5, i + .9, .3]], start=i, end=i + .9, lang='en'))\nsay(kind='done')\n")
        engine.chmod(0o755)
        w = Window(t / "data", engine, t / "models", seed)
        assert "ask" in w.wait(w.ask("open", path=str(sound)))
        assert "opened" in w.wait(w.ask("begin", path=str(sound), languages=["en"], people=0))
        for step in range(2500):
            if w.awaited is None and (w.dice.random() < 0.6 or w.come.empty()): w.user()
            else: w.take(w.come.get(timeout=20))
            if step % 40 == 0: time.sleep(0.004)
        while w.before: w.user()
        w.wait(w.ask("time", at=0))
        while w.state["progress"] is not None: w.take(w.come.get(timeout=20))
        w.right()
        # The other things the app asks: that they are answered as it reads them.
        said = w.wait(w.ask("said", time=3.0))
        assert said["place"] is None or len(said["place"]) == 2
        assert isinstance(w.wait(w.ask("find", text="der", whole=True))["places"], list)
        timed = w.wait(w.ask("find", text="1:09", whole=False, also=[]))
        assert timed["time"] == 69.0 and timed["also"] == [] and len(timed["places"][0]) == 2
        assert "place" in w.wait(w.ask("doubt", at=0, back=False)) and w.wait(w.ask("check", at=5, on=True))["ok"]
        assert w.wait(w.ask("settings", speed=1.2))["ok"] and w.wait(w.ask("export", to="srt", path=str(t / "a.srt")))["ok"]
        assert isinstance(w.wait(w.ask("versions"))["versions"], list) and w.wait(w.ask("quote", **{"from": 0, "to": 5}))["ok"]
        w.wait(w.ask("place", at=3, time=1.5))
        assert w.wait(w.ask("close"))["ok"]
        w.p.stdin.close()
        assert w.p.wait(timeout=5) == 0
        saved = "\n".join(x["text"] for x in json.loads((t / "talk.ravn").read_text())["turns"])
        assert saved == plain(w.text), f"round {seed}: the screen is not what was saved"
        merged += w.merged
        total = [a + b for a, b in zip(total, [w.rebased, w.crossed, w.events])]
# The file the smoke test opens, looked through as the find bar does it: a name in two spellings, both replaced.
with tempfile.TemporaryDirectory() as t:
    t = Path(t)
    subprocess.run([sys.executable, root / "apps/mac/seed.py", t], check=True)
    w = Window(t / "data", t / "none", t / "models", 0)
    assert w.wait(w.ask("open", path=str(t / "interview.ravn")))["opened"]["text"].startswith("Thank you") and w.state["recording"]
    assert w.rows[0]["checked"] and not w.rows[1]["checked"] and w.rows[0]["doubts"]
    found = w.wait(w.ask("find", text="Isaksen", whole=False, also=[]))
    assert ["Isachsen", 1] in found["also"] and len(found["places"]) == 1, found
    assert len(w.wait(w.ask("find", text="Isaksen", whole=False, also=["Isachsen"]))["places"]) == 2
    assert w.wait(w.ask("replace", text="Isaksen", whole=False, also=["Isachsen"], **{"with": "Isaksen"}))["count"] == 2
    assert w.wait(w.ask("find", text="Isaksen", whole=False, also=[]))["also"] == []
    w.wait(w.ask("edit", at=0, removed=0, text="Hello! "))
    assert w.wait(w.ask("close"))["ok"] and "Hello! Thank you" in (t / "interview.ravn").read_text()
    w.p.stdin.close()
# A text without times, imported beside its recording: the waves come, the times are found, and no letter is changed.
with tempfile.TemporaryDirectory() as t:
    t = Path(t)
    pretend_models(t / "models")
    engine, words = t / "engine", "Thank you for coming Ola shall we start with the winter".split()
    turn = {"speaker": 0, "text": " ".join(words), "words": [], "start": 1.0, "end": 1.0 + len(words) / 2 - 0.1, "lang": "en"}
    at = 0
    for i, word in enumerate(words):
        turn["words"].append([at, len(word), 1 + i / 2, 1.4 + i / 2, 0.9])
        at += len(word) + 1
    engine.write_text(f"""#!/usr/bin/env python3
import json, sys
say = lambda **k: print(json.dumps(k), flush=True)
if sys.argv[1] == "--waves":
    say(kind="waves", at=0, letters="0" * 50 + "@" * 100); say(kind="waves", at=150, letters="O" * 400); sys.exit()
say(kind="opened", duration=9.0); say(kind="turn", heard=9.0, turn={turn!r}); say(kind="done")
""")
    engine.chmod(0o755)
    (t / "talk.wav").write_bytes(b"sound")
    text = "Thank you for coming, Ola!\nShall we start with the winter?"
    (t / "talk.txt").write_text(text)
    w = Window(t / "data", engine, t / "models", 0)
    assert "txt" in w.hello["imports"] and set(w.hello["folders"]) == {"models", "versions"}
    assert w.wait(w.ask("open", path=str(t / "talk.txt")))["opened"]["text"] == text
    assert w.state["recording"] == str(t / "talk.wav") and w.state["banner"]["does"] == "fit", w.state
    steps, all_come = [], False
    w.ask("waves")
    while not all_come:
        r = w.come.get(timeout=20)
        w.take(r)
        if r.get("event") == "waves":
            assert r["from"] <= len(steps) and all("0" <= c <= "O" for c in r["heights"])
            steps[r["from"]:], all_come = [ord(c) - 48 for c in r["heights"]], r["done"]
    assert len(steps) == 550 and steps[0] == 0 < steps[60] < steps[200] == 31, steps
    assert w.wait(w.ask("fit"))["ask"]["name"] == "talk.wav"
    assert w.wait(w.ask("fit", languages=["en"]))["ok"]
    while w.state["progress"] is not None or w.state["banner"]: w.take(w.come.get(timeout=20))
    assert plain(w.text) == text and [r["start"] for r in w.rows] == [1.0, 3.5], w.rows
    # The word being said, and what the strip asks to know when it is said: its place, and the place after it.
    a, n = w.wait(w.ask("said", time=2.1))["place"]
    assert plain(w.text[a:a + n]) == "for" and [w.wait(w.ask("time", at=p))["time"] for p in (a, a + n)] == [2.0, 2.5]
    assert w.wait(w.ask("close"))["ok"] and (t / "talk.txt").read_text() == text
    w.p.stdin.close()
print(f"{rounds} rounds: the same on screen and on disk.  {total[2]} events, {total[1]} of them while something typed was not answered; {total[0]} guesses were wrong; speakers became one in {merged}")
