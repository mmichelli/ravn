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
def wide(s):
    b = s.encode("utf-16-le")
    return [b[i:i + 2] for i in range(0, len(b), 2)]
plain = lambda units: b"".join(units).decode("utf-16-le")
NL = wide("\n")[0]
low = lambda u: 0xDC <= u[1] < 0xE0


class Window:
    def __init__(self, data, engine, models, seed):
        self.p = subprocess.Popen([service], stdin=subprocess.PIPE, stdout=subprocess.PIPE)
        self.come, self.id, self.dice = queue.Queue(), 0, random.Random(seed)
        self.text, self.rows, self.state, self.sent, self.awaited, self.before = [], [], None, [], None, None
        self.held, self.cursor, self.kept = [], (0, 0), 0
        # How each letter looks on screen, and the lines that have to be made to look as the core says.
        self.merged, self.worn, self.bare = False, [], None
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
        if self.before and self.before[1] <= at: at = max(self.before[1], at + len(self.text) - self.before[2])
        return at

    def put(self, at, n, new):
        assert 0 <= at and at + n <= len(self.text), (at, n, len(self.text))
        old, chosen = self.text, self.cursor
        self.text = old[:at] + new + old[at + n:]
        self.worn[at:at + n] = [()] * len(new)
        self.cursor = self.stays(chosen, at, n, len(new))
        self.right_cursor(old, chosen, at, n, len(new))

    @staticmethod
    def stays(chosen, at, n, added):
        (a, z), after = chosen, at + n
        if a == z: return (a if a <= at else a + added - n if a >= after else at + added,) * 2
        a = a if a < at else a + added - n if a >= after else at + added
        return a, max(a, z if z <= at else z + added - n if z > after else at)

    def right_cursor(self, old, chosen, at, n, added):
        """Told in another way than it is reckoned: letters that are numbered keep their numbers."""
        a, z = self.cursor
        assert 0 <= a <= z <= len(self.text)
        left = [i for i in range(*chosen) if not at <= i < at + n]
        numbers = lambda i: i if i < at else None if i < at + added else i - added + n
        now = [numbers(i) for i in range(a, z)]
        if chosen[0] == chosen[1]: assert a == z
        # What is new is selected only where it stands between two letters that are.
        if left: assert now[0] == left[0] and now[-1] == left[-1] and [i for i in now if i is not None] == left, (chosen, at, n, added, self.cursor)
        else: assert a == z
        self.kept += chosen[0] < chosen[1]

    def take(self, r):
        if self.before: self.held.append(r); return
        if "opened" in r: self.text, self.rows = wide(r["opened"]["text"]), []
        if "opened" in r: self.worn = [()] * len(self.text)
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
            # Also when the core sees no change, as with a letter typed over the same letter.
            self.undress(self.past(at), max(len(new), n))
        elif c:
            self.crossed += bool(self.sent)
            self.put(self.past(c["at"]), c["removed"], wide(c["text"]))
            if c["cursor"] is not None: self.cursor = (min(c["cursor"], len(self.text)),) * 2
        for what, *with_ in r.get("do") or []:
            if what == "select": self.cursor = tuple(min(max(self.past(x), 0), len(self.text)) for x in with_)
            if what != "change": continue
            c = with_[0]
            a, new = self.past(c["at"]), wide(c["text"])
            # Which end moves is of no use to what counts the letters.
            self.cursor = tuple(sorted(self.cursor))
            self.put(a, c["removed"], new)
            self.undress(a, len(new))
            if c["cursor"] is not None: self.cursor = (min(c["cursor"], len(self.text)),) * 2
            c = None
        if c: self.undress(self.past(c["at"]), len(wide(c["text"])))
        # Paper.swift leaves rows that do not fit alone, so there may be none.
        if "rows" in r: assert r["rows"]["from"] + r["rows"]["removed"] <= len(self.rows), r["rows"]
        if "rows" in r: self.rows[r["rows"]["from"]:r["rows"]["from"] + r["rows"]["removed"]] = r["rows"]["rows"]
        if "rows" in r:
            first, gone, new = r["rows"]["from"], r["rows"]["removed"], len(r["rows"]["rows"])
            if self.bare: self.bare = self.bare[0], self.bare[1] + max(0, new - gone)
            self.strip(first, first + new)
        self.clothe()
        self.state = r.get("state", self.state)
        self.merged |= bool(self.state) and None in self.state["speakers"]
        if r.get("id") == self.awaited: self.awaited = None

    def number(self, at): return self.text[:at].count(NL)
    def strip(self, a, z): self.bare = (min(a, self.bare[0]), max(z, self.bare[1])) if self.bare else (a, z)
    def undress(self, at, n): self.strip(self.number(at), self.number(at + n) + 1)
    def clothe(self):
        if self.sent or not self.bare: return
        (first, end), self.bare, at = self.bare, None, 0
        for i, line in enumerate(plain(self.text).split("\n")):
            n = len(wide(line))
            if first <= i < min(end, len(self.rows)): self.worn[at:at + n] = self.looks(self.rows[i], n)
            at += n + 1
    @staticmethod
    def looks(row, n): return [tuple(sorted(name for at, long, name in row["looks"] if at <= i < at + long)) for i in range(n)]

    def agrees(self, new, was, c):
        if c is None: return new == was
        t = wide(c["text"])
        if len(t) - c["removed"] != len(new) - len(was): return False
        return bool(self.sent) or self.text[c["at"]:c["at"] + len(t)] == t

    def tell(self, at, n, new, was):
        self.sent.append((at, n, new, was, self.ask("edit", at=at, removed=n, text=plain(new))))
        # The marks of the line go along until the answer has them, and never beyond it.
        i, (a, z) = self.number(at), self.line(at)
        if i >= len(self.rows): return
        at, after, by, slid = at - a, at - a + n, len(new) - n, []
        for from_, long, name in self.rows[i]["looks"]:
            end = from_ + long
            from_, end = from_ if from_ <= at else max(from_, after) + by, end if end <= at else max(end, after) + by
            # With more on its way the row can be of a longer line; Page.swift leaves out what does not fit.
            assert end <= z - a or len(self.sent) > 1, (from_, end, z - a)
            if end > from_: slid.append([from_, end - from_, name])
        self.rows[i]["looks"] = slid

    def line(self, at):
        """Where the line of a place starts, and where the next one does."""
        a = at
        while a and self.text[a - 1] != NL: a -= 1
        while at < len(self.text) and self.text[at] != NL: at += 1
        return a, min(at + 1, len(self.text))

    def settle(self, old, at, was):
        now = self.text[at:at + len(old) + len(self.text) - was]
        head = 0
        while head < min(len(old), len(now)) and old[head] == now[head]: head += 1
        if head and 0xD8 <= old[head - 1][1] < 0xDC: head -= 1
        tail = 0
        while tail < min(len(old), len(now)) - head and old[-1 - tail] == now[-1 - tail]: tail += 1
        if tail and low(old[-tail]): tail -= 1
        gone, new = old[head:len(old) - tail], now[head:len(now) - tail]
        self.undress(at, len(now))
        if not gone and not new: self.clothe(); return
        if NL in gone:
            self.put(at + head, len(new), gone); self.awaited = self.ask("edit", at=at + head, removed=len(gone), text=plain(new))
        else: self.tell(at + head, len(gone), new, gone)

    def user(self):
        d = self.dice
        def place():
            p = len(self.text) if d.random() < 0.25 else d.randint(0, len(self.text))
            return p + (p < len(self.text) and low(self.text[p]))
        if self.before:
            if d.random() < 0.5:  # another letter being composed
                at, n = self.mark
                new = wide(d.choice(["´", "か", "かな", "e"]))
                self.put(at, n, new); self.mark = at, len(new); return
            at, n = self.mark
            new = wide(d.choice(["é", "仮名", "", "ê🐦"]))
            self.put(at, n, new)
            (old, at, was), self.before = self.before, None
            self.settle(old, at, was)
            left, self.held = self.held, []
            for r in left: self.take(r)
            return
        what = d.random()
        a, z = sorted((place(), place()))
        z = min(z, a + d.choice([0, 0, 0, 1, 2, 8]))
        z += z < len(self.text) and low(self.text[z])
        if what < 0.08: self.awaited = self.ask(d.choice(["undo", "redo"])); return
        if what < 0.10: self.awaited = self.ask("replace", text="e", whole=False, also=["hei"], **{"with": "🐦!"}); return
        if what < 0.13: self.ask("speaker", **{"from": a, "to": z, "who": d.randint(0, 2)}); return
        if what < 0.15: self.ask("rename", who=d.randint(0, 2), text=d.choice(["Kari", "Ola", "Speaker 1"])); return
        if what < 0.16: self.ask("put", spot=d.randint(0, 9), **{"from": a, "to": z}); return
        if what < 0.19: self.ask("style", text=d.choice(["bold", "italic", "underline", "yellow", ""]), **{"from": a, "to": min(len(self.text), z + d.randint(0, 40))}); return
        if what < 0.24:
            first, end = self.line(a)[0], self.line(z)[1]
            self.before = self.text[first:end], first, len(self.text)
            new = wide("´")
            self.put(a, z - a, new); self.mark = a, len(new); return
        # Something is selected, to its end more often than not, and stays so while the engine writes.
        if what < 0.40: self.cursor = a, len(self.text) if d.random() < 0.6 else z; return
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
        at = 0
        for row, line in zip(self.rows, lines):
            n = len(wide(line))
            assert self.worn[at:at + n] == self.looks(row, n), (row, line)
            at += n + 1


class Typist:
    """Session.swift, "editing with the keys": who has a window, a clipboard, and somebody's keys."""
    def __init__(self, window, set_):
        self.w, self.clipboard, self.ran, self.rows = window, "", [], []
        assert window.wait(window.ask("settings", keys=set_))["ok"]
        self.map = window.wait(window.ask("keymap", mac=True))
        assert self.map["sets"] == [["vscode", "VS Code"], ["vim", "Vim"], ["emacs", "Emacs"]] and self.map["chosen"] == set_, self.map
        self.block, self.halfway, self.mark, self.ours = self.map["block"], False, False, False

    def ask(self, cmd, **with_):
        r = self.w.wait(self.w.ask(cmd, **({"from": self.w.cursor[0], "to": self.w.cursor[1]} | with_)))
        assert r["ok"], r
        self.block, self.halfway, self.mark = r["block"], r["waits"], r["mark"]
        return r

    def does(self, r):
        for what, *with_ in r.get("do") or []:
            assert what in ["select", "change", "copy", "paste", "run", "rows", "halves", "find", "middle"], r
            if what == "copy": self.clipboard, self.ours = with_[0], True
            if what == "run": self.ran.append(with_[0])
            if what in ["rows", "halves", "find"]: self.rows.append([what, *with_])
            if what == "paste": return self.does(self.ask("paste", text="" if self.ours else self.clipboard, kept=self.ours, on=with_[0], count=with_[1]))
        to = self.ask("rest")["cursor"]
        if to is not None: self.w.cursor = to, to

    def press(self, key, typed=""):
        """False: it is not Vim's, nor for Emacs' mark."""
        always = self.map["chosen"] == "vim" and (key.startswith("ctrl+") or key == "escape")
        if not (self.block or self.halfway or self.mark or always): return False
        r = self.ask("press", key=key, typed=typed, mac=True)
        if r["taken"]: self.does(r)
        return r["taken"]

    def keys(self, text):
        for c in text:
            if self.press("shift+" + c.lower() if c.isupper() else c, c): continue
            assert not self.block, c
            self.w.cursor = (self.w.wait(self.w.ask("edit", at=self.w.cursor[1], removed=0, text=c))["change"]["cursor"],) * 2
        self.w.right()

    def chord(self, *keys):
        """What the keymap has for a key, or for two in a row."""
        ids = [id for k, id in self.map["keys"] if k == " ".join(keys)]
        assert ids, keys
        self.does(self.ask("run", text=ids[0]))
        self.w.right()

    @property
    def text(self): return plain(self.w.text)


def pretend_models(folder):
    """Files as long as the real ones, with nothing in them."""
    for name, size in re.findall(r'file\("([^"]+)", "[^"]+", (\d+)', (root / "crates/core/src/models.rs").read_text()):
        f = folder / name
        f.parent.mkdir(parents=True, exist_ok=True)
        with f.open("wb") as x: x.truncate(int(size))


total, merged, kept, styled = [0, 0, 0], 0, 0, 0
for seed in range(rounds):
    with tempfile.TemporaryDirectory() as t:
        t = Path(t).resolve()  # a Mac has two names for this folder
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
            # Not only in the end: what is drawn again later hides what was wrong.
            if step % 5 == 0 and not (w.sent or w.bare or w.before or w.awaited): w.right()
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
        kept += w.kept
        styled += any(x["looks"] for x in w.rows)
        total = [a + b for a, b in zip(total, [w.rebased, w.crossed, w.events])]
# The file the smoke test opens, looked through as the find bar does it: a name in two spellings, both replaced.
with tempfile.TemporaryDirectory() as t:
    t = Path(t).resolve()  # a Mac has two names for this folder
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
    # What is selected stays so when it is styled: one may want it bold and marked.
    w.cursor = 7, 16
    for name in ["bold", "yellow"]:
        r = w.wait(w.ask("style", text=name, **{"from": 7, "to": 16}))
        assert r["change"]["cursor"] is None and not r["change"]["text"] and w.cursor == (7, 16), r
    assert w.rows[0]["looks"] == [[7, 9, "bold"], [7, 9, "yellow"]], w.rows[0]
    w.right()
    w.wait(w.ask("style", text="", **{"from": 7, "to": 16}))
    w.wait(w.ask("style", text="italic", **{"from": 9, "to": 9}))
    assert w.rows[0]["looks"] == [[7, 5, "italic"]], w.rows[0]
    # The subtitle: dragged for its own turn, or for all that are selected.
    a = w.line(w.now(w.wait(w.ask("said", time=7.0))["place"][0]))[0]
    w.wait(w.ask("put", spot=7, **{"from": a, "to": a}))
    on = w.wait(w.ask("subtitle", time=7.0))["subtitle"]
    assert on["spot"] == 7 and on["until"] > 7 and [r["spot"] for r in w.rows] == [0, 7, 0, 0, 0], on
    assert w.wait(w.ask("subtitle", time=1.0))["subtitle"]["lines"].startswith("Hello! <i>Thank</i> you")
    w.wait(w.ask("put", spot=2, **{"from": 0, "to": len(w.text)}))
    assert not any(r["spot"] for r in w.rows)
    # A click goes to where its sentence begins, and Command with a click to its word.
    at = plain(w.text).index("winter")
    assert w.wait(w.ask("time", at=at, sentence=True))["time"] < w.wait(w.ask("time", at=at))["time"]
    # The times: tied to a moment, tied to another, and moved.  Undo takes the last back.
    starts = lambda: [r["start"] for r in w.rows]
    was = starts()
    w.wait(w.ask("tie", at=0, time=was[0] + 1))
    assert len(w.state["pins"]) == 1 and starts() != was, w.state
    was = starts()
    w.wait(w.ask("shift", time=0.1))
    assert all(abs(b - a - 0.1) < 0.001 for a, b in zip(was, starts())), starts()
    w.wait(w.ask("undo"))
    assert starts() == was
    assert w.wait(w.ask("dress", dress={"font": "serif", "size": 18, "apart": 175}))["ok"] and w.state["dress"] == {"font": "serif", "size": 18, "apart": 175}
    # A turn that is taken out and put back is the same turn.  After a copy of the same words it is not; after a cut it is.
    first, end = w.line(w.text.index(NL) + 1)
    turn, before = plain(w.text[first:end]), starts()
    person = [r["who"] for r in w.rows]
    out = lambda: w.wait(w.ask("edit", at=first, removed=end - first, text=""))
    back = lambda: w.wait(w.ask("edit", at=first, removed=0, text=turn))
    out(), back()
    assert starts() == before and [r["who"] for r in w.rows] == person, w.rows
    out()
    assert w.wait(w.ask("copied"))["ok"]
    back()
    assert starts() != before, starts()
    for _ in range(2): w.wait(w.ask("undo"))
    assert starts() == before
    assert w.wait(w.ask("copied"))["ok"]
    out(), back()
    assert starts() == before and [r["who"] for r in w.rows] == person, w.rows
    for _ in range(4): w.wait(w.ask("undo"))
    # The commands are the core's, by the same names and with the same texts.
    ours = dict(re.findall(r'\("([a-z0-9-]+)", "([^"]+)"\)', (root / "apps/mac/Sources/Ravn/Commands.swift").read_text().split("static let titles")[1].split("\n    ]\n")[0]))
    core = dict(re.findall(r'(?:text|app)\("([^"]+)", "([^"]+)"', (root / "crates/core/src/keys.rs").read_text()))
    assert ours == core, set(ours.items()) ^ set(core.items())
    names = {f"speaker-{n}": None for n in range(1, 10)} | {"speaker-1": "Change speaker to Kari", "undo": None}
    all_ = w.wait(w.ask("actions", text="", mac=True, names=names))["actions"]
    assert {a["id"] for a in all_} == set(core) - {"palette", "undo"} - {f"speaker-{n}" for n in range(2, 10)}, all_
    assert w.wait(w.ask("actions", text="kari", mac=True, names=names))["actions"][0] == {"id": "speaker-1", "name": "Change speaker to Kari", "key": "⌘1"}
    keys = w.wait(w.ask("keymap", mac=True))
    assert keys["shown"]["timing"] == "⌘T" and ["cmd+t", "timing"] in keys["keys"] and not Path(keys["path"]).exists()
    # Of two keys for the same the one that is shown comes last: the menus take that one.
    assert [k for k, id in keys["keys"] if id == "redo"][-1] == "shift+cmd+z" and keys["shown"]["redo"] == "⇧⌘Z"
    assert Path(w.wait(w.ask("keymap", mac=True, on=True))["path"]).exists()
    Path(keys["path"]).write_text('[{ "key": "mod+k mod+t", "command": "timing" }, { "key": "mod+t", "command": "-timing" }, { "key": "mod+h", "command": "-replace" }, { "key": "mod+j", "command": "no-such-thing" }]')
    keys = w.wait(w.ask("keymap", mac=True))
    assert ["cmd+k cmd+t", "timing"] in keys["keys"] and not {"cmd+t", "cmd+h"} & {k for k, _ in keys["keys"]} and "no-such-thing" in keys["toast"], keys
    assert w.wait(w.ask("settings", click_goes=False, video=False, subtitles=False))["ok"]
    other = Window(t / "data", t / "none", t / "models", 0)
    assert not any(other.hello["settings"][k] for k in ["click_goes", "video", "subtitles"])
    other.p.stdin.close()
    assert w.wait(w.ask("close"))["ok"] and "Hello! Thank you" in (t / "interview.ravn").read_text()
    w.p.stdin.close()
# The keys of Vim and Emacs.
with tempfile.TemporaryDirectory() as t:
    t = Path(t).resolve()  # a Mac has two names for this folder
    whole = "\U0001f600 one two\nthree four\nfive six\nseven eight"
    (t / "talk.txt").write_text(whole.replace("\n", "\n\n") + "\n")
    w = Window(t / "data", t / "none", t / "models", 0)
    v = Typist(w, "vim")
    assert v.block and w.wait(w.ask("open", path=str(t / "talk.txt")))["opened"]["text"] == whole
    v.keys("wx")
    assert (v.text.split("\n")[0], w.cursor, v.clipboard) == ("\U0001f600 ne two", (3, 3), "o"), (v.text, w.cursor, v.clipboard)
    v.keys("ujddp")
    assert v.text == "\U0001f600 one two\nfive six\nthree four\nseven eight"
    v.keys("uu")
    assert v.text == whole
    # What another program put on the clipboard since is what is pasted.
    v.clipboard, v.ours = "\u00e5\U0001f426", False
    v.keys("gg0P")
    assert v.text == "\u00e5\U0001f426" + whole, v.text
    v.keys("u")
    v.keys("ggwcw")
    assert v.halfway is False and not v.block
    v.keys("ONE")
    assert v.press("escape") and v.block
    # Nothing left to leave: the find bar may have it.
    assert not v.press("escape")
    v.keys("w.")
    assert v.text.split("\n")[0] == "\U0001f600 ONE ONE"
    # At the edges of a turn and of the text one stays, and nothing is done.
    was = v.text, w.state["undo"]
    for keys in ["ggh", "gg0X", "G$l", "gg0k", "Gj"]:
        v.keys(keys)
        a, z = w.line(w.cursor[1])
        assert (v.text, w.state["undo"]) == was and w.cursor[1] == ((0 if "G" not in keys else w.cursor[1])), (keys, w.cursor)
    v.keys("ggJ")
    assert v.text.startswith("\U0001f600 ONE ONE three four\n"), v.text
    v.keys("u")
    # The arrows go by the rows on the screen, which only the app knows.  With Shift, Command or Option they are not Vim's.
    assert v.press("down") and v.press("up") and v.rows == [["rows", 1, False], ["rows", -1, False]], v.rows
    assert v.press("ctrl+d") and v.rows[-1] == ["halves", 1, False]
    assert not any(v.press(k) for k in ["shift+down", "shift+home", "cmd+c", "alt+left", "tab", "f3", "ctrl+k"])
    # Signs are themselves, wherever the keyboard has them.
    v.keys("gg0")
    v.keys("$")
    assert w.cursor[0] == len(wide(v.text.split("\n")[0])) - 1, w.cursor
    for sign in "[]+-^~`{}":
        v.press(sign, sign)
        if v.halfway: assert v.press("escape") and not v.halfway
    v.keys("gg:n")
    assert v.ran[-2:] == ["palette", "find-next"], v.ran
    # What is looked for with * is a whole word.
    v.keys("gg0w*")
    assert v.rows[-1] == ["find", "ONE", True], v.rows
    assert len(w.wait(w.ask("find", text="ONE", whole=True))["places"]) == 2
    # Pasting over what is selected: it is still so when "paste" is asked, and all of it is one step.
    was = v.text
    v.keys("gg0wviw")
    a, z = w.cursor
    assert plain(w.text[a:z]) == "ONE", w.cursor
    v.clipboard, v.ours = "two \U0001f426", False
    r = v.ask("press", key="p", typed="p", mac=True)
    assert r["taken"] and [d[0] for d in r["do"]] == ["paste"] and w.cursor == (a, z), r
    v.does(r)
    assert v.text.split("\n")[0] == "\U0001f600 two \U0001f426 ONE", v.text
    v.keys("u")
    assert v.text == was, v.text
    # In an empty turn there is no letter to be on.
    v.keys("Go")
    assert v.press("escape") and v.text.endswith("\n") and w.cursor == (len(w.text),) * 2 and v.block
    v.keys("u")
    # Back from a jump, and on again.
    v.keys("ggG")
    at = w.cursor[1]
    back = v.ask("go", to=at, on=False)["cursor"]
    assert back == 0 and v.ask("go", to=back, on=True)["cursor"] == at, (back, at)
    assert v.ask("go", to=at, on=True)["cursor"] is None
    e = Typist(w, "emacs")
    assert not e.block and not e.press("x", "x")
    keys = {k for k, _ in e.map["keys"]}
    assert {"ctrl+k", "ctrl+space", "ctrl+x ctrl+f", "ctrl+g"} <= keys, keys
    w.cursor = 3, 3
    e.chord("ctrl+k")
    assert (e.text.split("\n")[0], e.clipboard) == ("\U0001f600 ", "ONE ONE")
    e.chord("ctrl+y")
    assert e.text.split("\n")[0] == "\U0001f600 ONE ONE"
    # Cut from the mark, and paste it at the end.
    e.chord("ctrl+a")
    e.chord("ctrl+space")
    e.chord("ctrl+f")
    assert w.cursor == (0, 2), w.cursor
    e.chord("ctrl+g")
    assert w.cursor[0] == w.cursor[1]
    # Over the edge of a turn, and none over that of the text.
    w.cursor = (len(wide(e.text.split("\n")[0])),) * 2
    e.chord("ctrl+f")
    assert w.line(w.cursor[1])[0] == w.cursor[1]
    e.chord("ctrl+b")
    e.chord("ctrl+d")
    assert e.text.startswith("\U0001f600 ONE ONE three four\n"), e.text
    w.wait(w.ask("undo"))
    was = e.text, w.state["undo"]
    w.cursor = len(w.text), len(w.text)
    e.chord("ctrl+d")
    e.chord("ctrl+k")
    w.cursor = 0, 0
    e.chord("ctrl+b")
    assert (e.text, w.state["undo"]) == was and w.cursor == (0, 0)
    e.chord("ctrl+n")
    assert e.rows == [["rows", 1, False]], e.rows
    # With the mark set the arrows select, and a letter goes in at the cursor and takes the place of nothing.
    whole = e.text
    w.cursor = 0, 0
    assert not e.press("right")
    e.chord("ctrl+space")
    assert e.mark and e.press("right") and e.press("right") and w.cursor == (0, 3), w.cursor
    # The first of two keys is not the mark's, nor is one with Option that does something.
    assert not e.press("ctrl+x") and not e.press("alt+f") and not e.press("cmd+c") and not e.press("alt+e") and e.mark
    assert e.press("x", "x") and e.text == "\U0001f600 x" + whole[2:] and w.cursor == (4, 4) and not e.mark, (e.text, w.cursor)
    assert not e.press("y", "y")
    w.wait(w.ask("undo"))
    assert e.text == whole
    # Return with Shift too, and Command with an arrow goes to the turn's end.
    w.cursor = 0, 0
    e.chord("ctrl+space")
    assert e.press("cmd+right") and w.cursor == (0, whole.index("\n") + 1), w.cursor
    assert e.press("shift+enter") and e.text.count("\n") == whole.count("\n") + 1, e.text
    w.wait(w.ask("undo"))
    assert e.text == whole
    # A sign that Option writes is a key by itself.
    w.cursor = 0, 0
    e.chord("ctrl+space")
    assert e.press("right") and e.press("\u2013", "\u2013") and e.text == "\U0001f600\u2013" + whole[1:], e.text
    w.wait(w.ask("undo"))
    e.chord("ctrl+space")
    e.chord("ctrl+g")
    assert not e.mark
    # Typed over what was selected in another way: one edit, and one step to undo, also from one turn to the next.
    for a, z, new in [(3, 6, "x"), (3, 20, "\u00e5"), (3, 20, "\n"), (3, 20, "two\nturns")]:
        before = w.state["undo"]
        w.wait(w.ask("edit", at=a, removed=z - a, text=new))
        assert e.text != whole
        w.wait(w.ask("undo"))
        assert e.text == whole and w.state["undo"] == before, e.text
    # Every key there is for the text is one the core knows.
    for id in sorted({id for _, id in e.map["keys"]} - set(core)): e.does(e.ask("run", text=id))
    w.right()
    assert Typist(w, "vscode").map["shown"]["find-next"] == "F3"
    assert w.wait(w.ask("close"))["ok"]
    w.p.stdin.close()
# A text without times, imported beside its recording: the waves come, the times are found, and no letter is changed.
with tempfile.TemporaryDirectory() as t:
    t = Path(t).resolve()  # a Mac has two names for this folder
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
if sys.argv[1] == "--voice": say(kind="like", voices=[[0, [0.6, 0.8]]]); sys.exit()
say(kind="opened", duration=9.0); say(kind="turn", heard=9.0, turn={turn!r}); say(kind="done")
""")
    engine.chmod(0o755)
    (t / "talk.wav").write_bytes(b"sound")
    text = "Thank you for coming, Ola!\nShall we start with the winter?"
    (t / "talk.txt").write_text(text)
    w = Window(t / "data", engine, t / "models", 0)
    assert "txt" in w.hello["imports"] and set(w.hello["folders"]) == {"models", "versions"}
    assert w.wait(w.ask("open", path=str(t / "talk.txt")))["opened"]["text"] == text
    # Times that are guesses are not told.
    assert [r["time"] for r in w.rows] == ["", ""] and w.wait(w.ask("said", time=2.1))["times"] is None
    assert {e["to"] for e in w.hello["exports"] if not e["needs_times"]} >= {"word", "text"}, w.hello["exports"]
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
    # The word being said, and when.
    now = w.wait(w.ask("said", time=2.1))
    a, n = now["place"]
    assert plain(w.text[a:a + n]) == "for" and now["times"] == [2.0, 2.4], now
    assert w.rows[0]["time"] == "0:01" and w.rows[1]["time"] == "0:03"
    # A voice: offered once somebody has a name, learned, seen in the settings of another core, and forgotten there.
    w.wait(w.ask("somebody", **{"from": 0, "to": len(w.text), "text": "Speaker 1"}))
    assert w.state["speakers"] == ["Speaker 1"] and w.state["known"] == [None], w.state
    w.wait(w.ask("rename", who=0, text="Kari"))
    assert w.state["speakers"] == ["Kari"] and w.state["known"] == [False]
    assert w.wait(w.ask("know", who=0, on=True))["ok"]
    while w.state["known"] != [True]: w.take(w.come.get(timeout=20))
    keeper = Window(t / "data", engine, t / "models", 0)
    assert keeper.wait(keeper.ask("voices"))["voices"] == ["Kari"]
    assert keeper.wait(keeper.ask("voices", forget="Kari"))["voices"] == []
    keeper.p.stdin.close()
    assert w.wait(w.ask("voices"))["voices"] == [] and w.state["known"] == [False]
    w.wait(w.ask("know", who=0, on=True))
    while w.state["known"] != [True]: w.take(w.come.get(timeout=20))
    w.wait(w.ask("know", who=0, on=False))
    assert w.state["known"] == [False]
    assert w.wait(w.ask("close"))["ok"] and (t / "talk.txt").read_text() == text
    w.p.stdin.close()
print(f"{rounds} rounds: the same on screen and on disk.  {total[2]} events, {total[1]} of them while something typed was not answered; {total[0]} guesses were wrong; speakers became one in {merged}; a selection stayed at its letters through {kept} changes; {styled} ended with styled text")
