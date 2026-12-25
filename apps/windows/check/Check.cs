// A window without a screen: it types faster than the core answers, while the engine adds lines at the
// end, and must end up with the text the core has.
using System.Collections.Concurrent;
using System.Globalization;
using System.Text.Json;
using System.Text.Json.Nodes;
using Ravn;

var (trail, runs) = (new string[251], 0);
var service = Path.GetFullPath(args.Length > 0 ? args[0] : "target/debug/ravn-service");
var dir = Directory.CreateTempSubdirectory("ravn-check-").FullName;
try
{
    ItKnowsWhatWasTyped();
    TheBookIsTheText();
    TheSameLettersStaySelected();
    ThePartStaysWhereItIs();
    WhatWasNotSavedIsToldAgain();
    WhatIsSelectedMeanwhileStaysSelected();
    TypedAndThenElsewhere();
    foreach (var seed in Enumerable.Range(1, 12)) FastTypingEndsRight(seed, engine: false);
    // Much more than the box holds.
    foreach (var seed in Enumerable.Range(101, 12)) FastTypingEndsRight(seed, engine: false, turns: 500);
    if (!OperatingSystem.IsWindows()) foreach (var seed in Enumerable.Range(1, 6)) FastTypingEndsRight(seed, engine: true);
    if (!OperatingSystem.IsWindows()) foreach (var seed in Enumerable.Range(11, 4)) FastTypingEndsRight(seed, engine: true, turns: 400);
    TenHours();
    TypingBehindAKeyLandsWhereItWould();
    WavesAreDrawnAsTheyAre();
    WhatMovesWithTheSoundIsSteady();
    KeysDoWhatTheListSays();
    UpAndDownGoByTheRows();
    VimsKeysAreTakenInOrder();
    TheEdgesOfTheText();
    EmacsMarkSelects();
    NoKeyIsLostFarAway();
    AnAccentDeletesNothing();
    ACopyIsNotWhatWasDeleted();
    VimPutsInPlaceOfWhatIsSelected();
    VimFindsWholeWords();
    TypedOverIsOneStep();
    foreach (var keys in new[] { "vscode", "vim", "emacs" })
        foreach (var seed in Enumerable.Range(1, 12)) KeysFasterThanTheAnswers(keys, seed, turns: seed % 3 == 0 ? 400 : 6);
    ASubtitleIsReadAndPlaced();
    TheWindowsNewQuestionsAreAnswered();
    if (!OperatingSystem.IsWindows()) ATextFromElsewhereGetsItsTimes();
    Console.WriteLine("all is well");
}
finally { Directory.Delete(dir, true); }

static void Must(bool so, string what) { if (!so) throw new Exception(what); }

void ItKnowsWhatWasTyped()
{
    Must(Sheet.Difference("ab\ncd", "ab\n\ncd", 3) is { At: 2, Removed: 0, Text: "\n" }, "a line break is in the line it was typed in");
    Must(Sheet.Difference("aaa", "aaaa", 1) is { At: 0, Text: "a" }, "the letter before the cursor is the new one");
    Must(Sheet.Difference("aaa", "aa", 1) is { At: 1, Removed: 1, Text: "" }, "Delete takes what is after the cursor");
    Must(Sheet.Difference("x🐦y", "x🎉y", 3) is { At: 1, Removed: 2, Text: "🎉" }, "never half a bird");
    Must(Sheet.Difference("🐦🐦", "🐦", 0) is { At: 0, Removed: 2 }, "nor half of two");
    Must(Sheet.Difference("same", "same", 2) is null, "nothing is nothing");
}

void TheBookIsTheText()
{
    var dice = new Random(3);
    var text = string.Join("\n", Enumerable.Range(0, 30).Select(i => new string((char)('a' + i % 26), dice.Next(6))));
    var book = new Book(text);
    for (var i = 0; i < 5000; i++)
    {
        var at = dice.Next(text.Length + 1);
        var edit = new Edit(at, Math.Min(dice.Next(9), text.Length - at), new[] { "", "x", "\n", "yy\nz", "\n\n", "abc" }[dice.Next(6)]);
        // The least of a change does the same as all of it.
        var least = book.Least(edit);
        Must(least.On(text) == edit.On(text), "the least of a change");
        book.Do(least);
        text = edit.On(text);
        var (a, z) = (dice.Next(text.Length + 1), dice.Next(text.Length + 1));
        Must(book.Length == text.Length && book.Lines == text.Count(c => c == '\n') + 1 && book.Text(Math.Min(a, z), Math.Max(a, z)) == text[Math.Min(a, z)..Math.Max(a, z)], "the book is the text");
        var line = book.Line(a);
        Must(line == text[..a].Count(c => c == '\n') && (line == 0 || text[book.Start(line) - 1] == '\n') && (book.End(line) == text.Length || text[book.End(line)] == '\n'), "and its lines are the text's");
    }
}

void TheSameLettersStaySelected()
{
    Must(new Edit(5, 0, "\nnew").Kept(2, 5) == (2, 5), "what comes at the end of a selection is not part of it");
    Must(new Edit(2, 0, "new").Kept(2, 5) == (5, 8), "nor what comes at its beginning");
    Must(new Edit(5, 0, "new").Kept(5, 5) == (5, 5), "a cursor stays before what comes there");
    Must(new Edit(0, 3, "x").Kept(1, 6) == (1, 4) && new Edit(3, 9, "x").Kept(1, 6) == (1, 3) && new Edit(3, 1, "xx").Kept(1, 6) == (1, 7), "what is left of it");
    var s = new Selected();
    // The box has 100 to 200 of a longer text.
    Must(s.Set(20, 150, 100, 100) == (0, 50, false) && s.Read(0, 50, false, 100, 100) == (20, 150), "what goes on before it is kept");
    Must(s.Read(0, 70, false, 100, 100) == (20, 170), "and is there when Shift moves the other end");
    Must(s.Read(30, 30, false, 100, 100) == (130, 130), "a click ends it");
    Must(s.Set(400, 120, 100, 100) == (20, 100, true) && s.Read(20, 100, true, 100, 100) == (400, 120) && s.Read(10, 100, true, 100, 100) == (400, 110), "the other way too");
    Must(s.Set(50, 50, 100, 100) == (0, 0, false) && s.Read(0, 0, false, 100, 100) == (50, 50), "a cursor that is somewhere else");
}

/// What the core does to lines the box does not have, and the box while something is on its way.
void ThePartStaysWhereItIs()
{
    var text = string.Join("\n", Enumerable.Range(0, 900).Select(i => $"turn {i}"));
    var sheet = new Sheet();
    sheet.Open(text, text.Length / 2);
    var part = sheet.Shown;
    foreach (var change in new[] { new Edit(3, 2, "\nlonger\n"), new Edit(20, 0, "x"), new Edit(text.Length, 0, "\nmore") })
    {
        text = change.On(text);
        Must(sheet.Heard(change, part).Text == part && sheet.Agrees && text[sheet.From..(sheet.From + part.Length)] == part && sheet.First == text[..sheet.From].Count(c => c == '\n'), "the same lines, counted anew");
    }
    sheet.Typed(part.Insert(3, "x"), 4);
    Must(!sheet.Around(0) && sheet.Shown == part.Insert(3, "x"), "no other part while a letter is on its way");
}

/// The core stops and is started again, with the file as it was last saved.
void WhatWasNotSavedIsToldAgain()
{
    var saved = string.Join("\n", Enumerable.Range(0, 500).Select(i => $"turn {i} is saved"));
    var sheet = new Sheet();
    sheet.Open(saved, saved.Length / 2);
    var now = sheet.Shown.Insert(7, " and more");
    var edit = sheet.Typed(now, 16)!;
    sheet.Done(edit);
    var mine = sheet.Whole.Text(0, sheet.Whole.Length).Insert(sheet.From, "and this: ");
    now = now.Insert(0, "and this: ");   // the box has it, and it was not looked at yet
    var told = sheet.Regained(saved, now, 10)!;
    Must(told.On(saved) == mine, "all that was on screen");
    sheet.Answered(told with { Cursor = told.At }, now, (sheet.From + 10, sheet.From + 10), (sheet.From + 10, sheet.From + 10));
    Must(sheet.Whole.Text(0, sheet.Whole.Length) == told.On(saved) && sheet.Agrees && sheet.Settled, "and the box has it");
    Must(sheet.Regained(told.On(saved), sheet.Shown, 0) is null, "nothing to tell");
}

string Seeded(string name, int turns)
{
    var file = Path.Combine(dir, name + ".srt");
    File.WriteAllText(file, string.Concat(Enumerable.Range(0, turns).Select(i => $"{i + 1}\n00:{i / 60:00}:{i % 60:00},000 --> 00:{i / 60:00}:{i % 60:00},900\n{(i % 2 == 0 ? "KARI" : "OLA")}: hei 🐦 på deg {i}\n\n")));
    return file;
}

/// A pretend engine, a script, and models that are only as long as the real ones.
void Pretend(JsonObject hello, string name, string script)
{
    if (OperatingSystem.IsWindows()) return;
    var exe = Path.Combine(dir, name);
    File.WriteAllText(exe, "#!/bin/sh\n" + script);
    File.SetUnixFileMode(exe, UnixFileMode.UserRead | UnixFileMode.UserExecute);
    (hello["engine"], hello["models"]) = (exe, Path.Combine(dir, "models"));
    foreach (var (path, size) in new[] { ("silero_vad.onnx", 643854), ("speaker.onnx", 29281675), ("sherpa-onnx-pyannote-segmentation-3-0/model.onnx", 5992913), ("sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8/encoder.int8.onnx", 653312901),
        ("sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8/decoder.int8.onnx", 11845274), ("sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8/joiner.int8.onnx", 6355277), ("sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8/tokens.txt", 93939) })
    {
        var model = Path.Combine(dir, "models", path);
        Directory.CreateDirectory(Path.GetDirectoryName(model)!);
        using var f = File.Create(model); f.SetLength(size);
    }
}

void FastTypingEndsRight(int seed, bool engine, int turns = 0)
{
    var dice = new Random(seed);
    var name = $"{(engine ? "heard" : "typed")}{seed}";
    var hello = new JsonObject { ["data_dir"] = Path.Combine(dir, "data"), ["system"] = "en" };
    if (turns == 0) turns = engine ? 60 : 8;
    var heard = turns;
    var w = new Box(service);
    if (engine && !OperatingSystem.IsWindows())
    {
        // One that goes on hearing while there is typing.
        var says = string.Concat(Enumerable.Range(1, heard).Select(i => $"echo '{{\"kind\":\"turn\",\"heard\":{i}.0,\"turn\":{{\"speaker\":{i % 3},\"text\":\"Hei 🐦 {i}\",\"words\":[[0,3,{i}.0,{i}.2,0.9],[4,1,{i}.2,{i}.4,0.2]],\"start\":{i}.0,\"end\":{i}.5,\"lang\":\"en\"}}}}'\nsleep 0.004\n"));
        Pretend(hello, name, "echo '{\"kind\":\"opened\",\"duration\":61.0}'\n" + says + "echo '{\"kind\":\"done\"}'\n");
    }
    w.Now("hello", hello);
    if (engine && !OperatingSystem.IsWindows())
    {
        var sound = Path.Combine(dir, name + ".mp3");
        File.WriteAllText(sound, "sound");
        Must(w.Now("open", new JsonObject { ["path"] = sound })["ask"]!["name"]!.GetValue<string>() == name + ".mp3", "a new recording is asked about");
        w.Now("begin", new JsonObject { ["path"] = sound, ["languages"] = new JsonArray("en"), ["people"] = 0 });
    }
    else w.Now("open", new JsonObject { ["path"] = Seeded(name, turns) });
    for (var i = 0; i < 600; i++)
    {
        int Place() { var p = dice.Next(w.Length + 1); return p < w.Length && char.IsLowSurrogate(w.Words(p, p + 1)[0]) ? p + 1 : p; }
        switch (dice.Next(12))
        {
            case 0: w.Change("undo"); break;
            case 1: w.Change("redo"); break;
            case 2: w.Change("replace", new JsonObject { ["text"] = "hei", ["with"] = "🐦!", ["whole"] = false }); break;
            case 3: w.Ends = (Place(), Place()) is var (p, q) && dice.Next(3) == 0 ? (p, q) : (p, p); break;
            // Most of what is deleted is short; now and then it goes on far outside the box.
            case 4: { var (a, z) = (Place(), Place()); if (Math.Abs(a - z) > 7 && dice.Next(12) > 0) z = a; w.Ends = (a, z); w.Type(""); break; }
            case 5: w.Type("\n"); break;
            case 6: w.Back(); break;
            // Scrolled somewhere else, with the cursor left behind.
            case 7: w.Slide(dice.Next(w.Lines)); break;
            default: if (dice.Next(3) > 0) w.Ends = (w.Ends.Active, w.Ends.Active); w.Type(new[] { "a", " ", "ø", "🎉", "to ord", "å\nb " }[dice.Next(6)]); break;
        }
        // The engine hears while there is typing, not after it.
        if (engine) Thread.Sleep(1);
        // Now and then the answers get through; mostly they come late.
        if (dice.Next(4) == 0) { if (dice.Next(3) == 0) Thread.Sleep(3); w.Listen(); }
    }
    w.Settle();
    if (engine) { var until = DateTime.UtcNow.AddSeconds(30); while (w.State?["progress"] is not null && DateTime.UtcNow < until) { Thread.Sleep(5); w.Settle(); } }
    var text = w.Words(0, w.Length);
    Must(w.Rows == text.Split('\n').Length, $"a row for each line: {w.Rows}, {text.Split('\n').Length}");
    Must(w.Now("close", null)["ok"]!.GetValue<bool>(), "closed when saved");
    w.End();
    var kept = JsonNode.Parse(File.ReadAllText(Path.Combine(dir, name + ".ravn")))!["turns"]!.AsArray().Select(t => t!["text"]!.GetValue<string>());
    Must(string.Join("\n", kept) == text, $"seed {seed}: what is on disk is not what is on screen");
    if (engine) Must(w.Heard == heard && w.Between > 0, $"the engine was heard, some of it with edits under way: {w.Heard}, {w.Between}");
}

/// 7000 turns and 750 000 letters: what the window itself does for each letter, and how much of the text the box has.
void TenHours()
{
    var file = Path.Combine(dir, "long.srt");
    string At(int s) => $"{s / 3600:00}:{s / 60 % 60:00}:{s % 60:00}";
    File.WriteAllText(file, string.Concat(Enumerable.Range(0, 7000).Select(i => $"{i + 1}\n{At(i * 5)},000 --> {At(i * 5 + 4)},900\n{(i % 2 == 0 ? "KARI" : "OLA")}: Turn {i}. We met in Tromsø last year, and it was colder than anybody there had thought it would be so early.\n\n")));
    var w = new Box(service);
    w.Now("hello", new JsonObject { ["data_dir"] = Path.Combine(dir, "data"), ["system"] = "en" });
    w.Now("open", new JsonObject { ["path"] = file });
    Must(w.Length > 650000, $"{w.Length} letters");
    var (all, most) = (new List<double>(), 0);
    foreach (var place in new[] { 0, w.Length / 2, w.Length })
    {
        w.Ends = (place, place);
        for (var i = 0; i < 100; i++) { w.Own.Restart(); w.Type("x"); w.Own.Stop(); w.Settle(); all.Add(w.Own.Elapsed.TotalMilliseconds); most = Math.Max(most, w.Text.Length); }
    }
    all.Sort();
    Must(most < 40000, $"the box has {most} letters");
    var places = w.Now("find", new JsonObject { ["text"] = "Tromsø", ["whole"] = false })["places"]!.GetValue<(int At, int Length)[]>();
    Must(places.Length == 7000 && places.All(p => w.Words(p.At, p.At + p.Length) == "Tromsø"), "found in all of it");
    // All of it is selected, and one letter typed.
    w.Ends = (0, w.Length); w.Type("y"); w.Settle();
    Must(w.Words(0, w.Length) == "y" && w.Rows == 1, $"typed over all of it: {w.Length} letters, {w.Rows} rows");
    w.Change("undo"); w.Settle();
    Must(w.Length > 650000 && w.Rows == 7000 && w.Text.Length < 40000, "and taken back");
    Console.WriteLine($"ten hours: the window's own part of a letter is {all[150]:0.00} ms in the middle, {all[285]:0.00} ms for 95 of 100; the box has at most {most} of {w.Length} letters");
    w.End();
}

/// Keys pressed before the answer to the one before them came do what they would have done after it.
void TypingBehindAKeyLandsWhereItWould()
{
    foreach (var late in new[] { false, true })
    {
        var w = new Box(service);
        w.Now("hello", new JsonObject { ["data_dir"] = Path.Combine(dir, "data") });
        w.Now("open", new JsonObject { ["path"] = Seeded("keys" + late, 2) });
        void Then() { if (!late) w.Settle(); }
        w.Ends = (7, 7); w.Type("\n"); Then(); w.Type("x"); Then(); w.Type("y"); w.Settle();
        Must(w.Text == "hei 🐦\nxypå deg 0\nhei 🐦 på deg 1", $"Enter and on: {w.Text}");
        w.Ends = (7, 7); w.Back(); Then(); w.Type("!"); w.Settle();
        Must(w.Text == "hei 🐦! xypå deg 0\nhei 🐦 på deg 1", $"joined and on: {w.Text}");
        w.Change("undo"); Then(); w.Change("undo"); Then(); w.Settle();
        Must(w.Text == "hei 🐦\nxypå deg 0\nhei 🐦 på deg 1", $"undone twice: {w.Text}");
        w.End();
    }
}

/// Something else is selected before the answer comes, as on a slow computer.  No answer is heard before it is asked for here, so
/// the order is always the same.
void WhatIsSelectedMeanwhileStaysSelected()
{
    foreach (var turns in new[] { 3, 500 })
        foreach (var typed in new[] { "\n", "å\nb ", " \n " })
        {
            var w = new Box(service);
            w.Now("hello", new JsonObject { ["data_dir"] = Path.Combine(dir, "data") });
            w.Now("open", new JsonObject { ["path"] = Seeded($"meanwhile{turns}{typed.Length}", turns) });
            w.Ends = (7, 7); w.Type(typed);
            w.Ends = (w.Length - 5, w.Length);
            var was = w.Words(w.Length - 5, w.Length);
            w.Settle();
            Must(w.Ends == (w.Length - 5, w.Length) && w.Words(w.Ends.Anchor, w.Ends.Active) == was, $"after {typed.Length} letters in {turns} turns, {w.Ends} of {w.Length} is selected");
            w.Ends = (w.Length, w.Length); w.Change("undo"); w.Settle();
            // The engine is heard while something is on its way.
            w.Ends = (7, 7); w.Type(typed); w.Ends = (w.Length, w.Length); w.Settle();
            w.Change("undo");
            w.Hear(w.Whole, "\nand more");
            w.End();
        }
    // A line break typed over what goes on far outside the box, and then a place after it.
    var far = new Box(service);
    far.Now("hello", new JsonObject { ["data_dir"] = Path.Combine(dir, "data") });
    far.Now("open", new JsonObject { ["path"] = Seeded("far", 500) });
    var end = far.Length;
    far.Ends = (end / 2, 7); far.Type("x\ny");
    far.Ends = (far.Length - 5, far.Length); far.Settle();
    Must(far.Ends == (far.Length - 5, far.Length), $"{far.Ends} of {far.Length} after typing over half of it");
    far.End();
}

/// Enter, more letters before its answer, and then a click somewhere else: the letters belong behind the line break, and the cursor
/// where the click was.
void TypedAndThenElsewhere()
{
    foreach (var turns in new[] { 3, 500 })
        foreach (var after in new[] { true, false })
        {
            var w = new Box(service);
            w.Now("hello", new JsonObject { ["data_dir"] = Path.Combine(dir, "data") });
            w.Now("open", new JsonObject { ["path"] = Seeded($"elsewhere{turns}{after}", turns) });
            // In the second turn, so that there is something before it too.
            w.Ends = (23, 23); w.Type("\n"); w.Type("x"); w.Type("y");
            var at = after ? w.Whole - 5 : 4;
            w.Ends = (at, at);
            var (before, behind) = (w.Words(at - 3, at), w.Words(at, at + 3));
            w.Settle();
            Must(w.Words(0, 34).StartsWith("hei 🐦 på deg 0\nhei 🐦\nxypå deg 1"), $"the letters are where they were typed: {w.Words(0, 34)}");
            var here = w.Ends.Active;
            Must(w.Ends.Anchor == here && w.Words(here - 3, here) == before && w.Words(here, here + 3) == behind, $"{w.Ends} after a click at {at}");
            w.End();
        }
}

void UpAndDownGoByTheRows()
{
    // Rows of ten letters: "0123456789" "01234", an empty turn, and a turn of two rows.
    var text = "012345678901234\n\n012345678901";
    (double, double) Foot(int at) { var line = text.LastIndexOf('\n', Math.Max(0, at - 1), Math.Max(0, at)) + 1; var rows = text[..line].Split('\n').SkipLast(1).Sum(l => Math.Max(0, l.Length - 1) / 10 + 1); var by = at - line; if (by == 10 && (at == text.Length || text[at] == '\n')) return (10, 20 * rows); return (by % 10, 20 * (rows + by / 10)); }
    int Go(int at, int rows, double x, bool stay = false) => Steps.Go(at, rows, x, stay, text.Length, _ => (0, text.Length), Foot);
    Must(Go(2, 1, 2) == 12 && Go(12, 1, 2) == 16 && Go(16, 1, 2) == 19 && Go(19, 1, 2) == 29, "down, through an empty turn");
    Must(Go(29, -1, 2) == 19 && Go(19, -1, 2) == 16 && Go(16, -1, 2) == 12 && Go(12, -1, 2) == 2, "and up");
    Must(Go(8, 1, 8) == 15 && Go(8, 3, 8) == 25, "stopped at the end of a shorter row, and in the column again");
    Must(Go(2, -1, 2) == 0 && Go(28, 1, 1) == text.Length && Go(2, -1, 2, true) == 2 && Go(28, 1, 1, true) == 28, "the ends of the text, or it stays");
}

/// A key as the window names it (MainWindow.Keys.cs).
static Stroke Key(string key)
{
    var (ctrl, alt, shift, name) = (false, false, false, key);
    for (; ; )
    {
        if (name.StartsWith("ctrl+") && name.Length > 5) (ctrl, name) = (true, name[5..]);
        else if (name.StartsWith("alt+") && name.Length > 4) (alt, name) = (true, name[4..]);
        else if (name.StartsWith("shift+") && name.Length > 6) (shift, name) = (true, name[6..]);
        else break;
    }
    if (new StringInfo(name).LengthInTextElements == 1 && char.IsUpper(name[0])) (shift, name) = (true, name.ToLowerInvariant());
    var word = new StringInfo(name).LengthInTextElements > 1 ? name : "";
    var typed = ctrl || alt ? "" : name == "space" ? " " : word != "" ? "" : shift ? name.ToUpperInvariant() : name;
    var names = Keymap.Names(ctrl, alt, shift, false, name, "");
    return new Stroke(0, names, names[0], word, typed, ctrl, shift, alt);
}

Box Handed(string keys, string name, int turns)
{
    var w = new Box(service);
    w.Now("hello", new JsonObject { ["data_dir"] = Path.Combine(dir, "data-" + keys), ["system"] = "en" });
    w.Now("open", new JsonObject { ["path"] = Seeded(name, turns) });
    w.Now("settings", new JsonObject { ["keys"] = keys });
    w.ReadKeys(w.Now("keymap", null));
    Must(w.Hands.Chosen == keys && w.Hands.Block == (keys == "vim"), $"the keys of {keys}");
    return w;
}

/// What each does by itself, pressed all at once and one at a time.
void VimsKeysAreTakenInOrder()
{
    foreach (var late in new[] { false, true })
    {
        var w = Handed("vim", "vim" + late, 3);
        void Press(string keys) { foreach (var k in keys.Split(' ')) { w.Press(Key(k)); if (!late) w.Settle(); } w.Settle(); }
        void Is(string text, int at, string what) => Must(w.Text == text && w.Ends == (at, at), $"{what}{(late ? ", at once" : "")}: {w.Ends} in {w.Text}");
        const string b = "hei 🐦 på deg 1", c = "hei 🐦 på deg 2";
        w.Press(Key("d")); w.Press(Key("w")); w.Settle();
        Is($"🐦 på deg 0\n{b}\n{c}", 0, "dw");
        Press("i x y escape");
        Is($"xy🐦 på deg 0\n{b}\n{c}", 1, "i, letters, Escape");
        Must(w.Hands.Block, "a block again");
        Press("u u");
        Is($"hei 🐦 på deg 0\n{b}\n{c}", 0, "undone");
        Press("ctrl+r");
        Is($"🐦 på deg 0\n{b}\n{c}", 0, "redone");
        Press("u d d p");
        Is($"{b}\nhei 🐦 på deg 0\n{c}", 16, "a turn moved down, with its own clipboard");
        Press("$");
        Is(w.Text, 30, "on the last letter");
        Press("A ! escape j 0 v e y");
        Is($"{b}\nhei 🐦 på deg 0!\n{c}", 33, "typed at the end, and copied in the next");
        Must(w.Clip == "hei", w.Clip);
        Press("G $ p");
        Must(w.Text.EndsWith("deg 2hei"), "put in at the end: " + w.Text);
        Press("g g ctrl+o ctrl+i");
        Must(w.Ends.Active < 16, $"back and forward: {w.Ends}");
        w.End();
    }
}

/// The table in the specification, "At the edges of the text".
void TheEdgesOfTheText()
{
    const string text = "hei 🐦 på deg 0\nhei 🐦 på deg 1\nhei 🐦 på deg 2";
    foreach (var keys in new[] { "vscode", "emacs", "vim" })
    {
        var (w, vim) = (Handed(keys, "edges" + keys, 3), keys == "vim");
        void Go(int from, string key, int to, string what)
        {
            w.Ends = (from, from); w.Hands.Rested(); w.Settle();
            foreach (var k in key.Split(' ')) w.Press(Key(k));
            w.Settle();
            Must(w.Ends == (to, to) && w.Text == text, $"{keys}, {key} from {from}, {what}: {w.Ends}, and not {to}, in {w.Text}");
        }
        // Rows of ten: "hei 🐦 på " and "deg 0".
        Go(2, "down", 12, "the row below");
        Go(12, "down", 18, "the first row of the next turn");
        Go(18, "up", 12, "the last row of the turn before");
        Go(8, "down", vim ? 14 : 15, "a shorter row");
        Go(8, "down down", 24, "the column again");
        Go(2, "up", vim ? 2 : 0, "the first row");
        Go(43, "down", vim ? 43 : 47, "the last row");
        Go(16, "left", vim ? 16 : 15, "a turn's start");
        Go(vim ? 14 : 15, "right", vim ? 14 : 16, "a turn's end");
        Go(0, "left", 0, "the start of the text");
        Go(0, "backspace", 0, "nothing before it");
        if (!vim) Go(47, "delete", 47, "nothing after it");
        Must(!w.State!["undo"]!.GetValue<bool>(), "and nothing to undo");
        if (vim) { Go(15, "l", 14, "never behind the last letter"); Go(16, "b", 14, "a word back, into the turn before"); w.End(); continue; }
        w.Ends = (16, 16); w.Press(Key("backspace")); w.Settle();
        Must(w.Text.StartsWith("hei 🐦 på deg 0 hei") && w.Ends.Active is 15 or 16, $"joined: {w.Ends} in {w.Text}");
        w.Change("undo"); w.Settle();
        w.Ends = (15, 15); w.Press(Key("delete")); w.Settle();
        Must(w.Text.StartsWith("hei 🐦 på deg 0 hei"), $"joined from the other side: {w.Text}");
        w.End();
    }
}

/// With the mark set the arrows select, and what is typed takes the place of nothing.
void EmacsMarkSelects()
{
    const string text = "hei 🐦 på deg 0\nhei 🐦 på deg 1\nhei 🐦 på deg 2";
    foreach (var late in new[] { false, true })
    {
        var w = Handed("emacs", "mark" + late, 3);
        void Is(int from, string keys, (int, int) ends, string now)
        {
            w.Ends = (from, from); w.Hands.Rested(); w.Settle();
            foreach (var k in keys.Split(' ')) { w.Press(Key(k)); if (!late) w.Settle(); }
            w.Settle();
            Must(w.Ends == ends && w.Text == now, $"{keys} from {from}{(late ? ", at once" : "")}: {w.Ends} in {w.Text}");
        }
        Is(0, "ctrl+space right right", (0, 2), text);
        Is(0, "ctrl+space ctrl+right", (0, 3), text);
        Is(2, "ctrl+space down down", (2, 18), text);
        Is(20, "ctrl+space home", (20, 16), text);
        Is(20, "ctrl+space end", (20, 31), text);
        Is(2, "ctrl+space ctrl+end", (2, 47), text);
        Is(0, "ctrl+space pagedown", (0, 47), text);
        // The first of two keys is the keymap's, and so is the one after it: they exchange the mark and the cursor.
        Is(0, "ctrl+space right right ctrl+x ctrl+x", (2, 0), text);
        Is(0, "ctrl+space right right ctrl+g right", (3, 3), text);
        Is(0, "ctrl+space right right x y", (4, 4), "hexyi" + text[3..]);
        w.Change("undo"); w.Settle();
        Must(w.Text == text, $"one word, one step: {w.Text}");
        Is(0, "ctrl+space right right right backspace", (0, 0), text[3..]);
        w.Change("undo"); w.Settle();
        // What Shift selected is typed over, as everywhere.
        Is(0, "shift+right shift+right x", (1, 1), "x" + text[2..]);
        w.End();
    }
}

/// The letter an accent goes on comes after it, and from the box itself.
void AnAccentDeletesNothing()
{
    static Stroke Accent(string sign) => new(0, new[] { sign }, sign, "", sign, Dead: true);
    const string line = "hei 🐦 på deg 0";
    var w = Handed("emacs", "accent-emacs", 1);
    foreach (var k in new[] { "ctrl+space", "right", "right" }) w.Press(Key(k));
    w.Settle();
    Must(w.Ends == (0, 2), "selected");
    w.Press(Accent("^")); w.Press(Key("e")); w.Settle();
    Must(w.Text == "heê" + line[2..] && w.Ends == (3, 3), $"with the mark set: {w.Text}");
    // A selection made with Shift is typed over, as everywhere.
    w.Ends = (0, 0); w.Hands.Rested(); w.Settle();
    w.Press(Key("shift+right")); w.Press(Accent("^")); w.Press(Key("e")); w.Settle();
    Must(w.Text == "êeê" + line[2..], $"after Shift: {w.Text}");
    w.End();

    w = Handed("vim", "accent-vim", 1);
    foreach (var visual in new[] { false, true })
    {
        w.Picked = (4, 4); w.Hands.Rested(); w.Settle();
        if (visual) { w.Press(Key("v")); w.Press(Key("l")); w.Settle(); }
        var ends = w.Ends;
        foreach (var sign in new[] { "¨", "´" }) w.Press(Accent(sign));
        w.Settle();
        Must(w.Text == line && w.Ends == ends && w.Hands.Block, $"nothing to Vim: {w.Ends} in {w.Text}");
        w.Press(Accent("^")); w.Settle();
        Must(w.Text == line && w.Ends.Active == 0, $"but this is: {w.Ends}");
    }
    w.End();
}

/// "copied" is said in time: the same words, copied from somebody else, are theirs.
void ACopyIsNotWhatWasDeleted()
{
    foreach (var said in new[] { true, false })
    {
        var file = Path.Combine(dir, $"same{said}.srt");
        File.WriteAllText(file, "1\n00:00:00,000 --> 00:00:01,000\nKARI: ja\n\n2\n00:00:01,000 --> 00:00:02,000\nOLA: to\n\n3\n00:00:02,000 --> 00:00:03,000\nKARI: ja\n\n");
        var w = new Box(service);
        w.Now("hello", new JsonObject { ["data_dir"] = Path.Combine(dir, "data") });
        w.Now("open", new JsonObject { ["path"] = file });
        w.Ends = (0, 3); w.Type("");
        if (said) w.Copied();
        w.Ends = (0, 0); w.Type("ja\n"); w.Settle();
        Must(w.Text == "ja\nto\nja", w.Text);
        Must((w.All[0]["who"]!.GetValue<int>() == w.All[1]["who"]!.GetValue<int>()) == said, $"said: {said}, and the first is said by {w.All[0]["who"]}");
        w.End();
    }
}

/// The cursor goes where the box has nothing, with a letter on its way: the box cannot show that place yet.
void NoKeyIsLostFarAway()
{
    foreach (var keys in new[] { "vscode", "emacs" })
    {
        var w = Handed(keys, "far-" + keys, 500);
        w.Picked = (w.Length / 2, w.Length / 2); w.Hands.Rested(); w.Settle();
        foreach (var k in new[] { "a", "ctrl+home", "x", "y", "down", "z" }) w.Press(Key(k));
        w.Settle();
        Must(w.Words(0, 18) == "xyhei 🐦 på zdeg 0\n"[..18], $"{keys}: {w.Words(0, 18)}");
        w.End();
    }
}

/// What is selected is there still when the core is asked what to put in its place.
void VimPutsInPlaceOfWhatIsSelected()
{
    foreach (var turns in new[] { 3, 500 })
        foreach (var late in new[] { false, true })
        {
            var w = Handed("vim", $"over{turns}{late}", turns);
            void Press(string keys) { foreach (var k in keys.Split(' ')) { w.Press(Key(k)); if (!late) w.Settle(); } w.Settle(); }
            var text = w.Words(0, w.Length);
            Press("v e y w w v e p");
            Must(w.Words(0, 16) == "hei 🐦 hei deg 0", $"in place of a word: {w.Words(0, 15)}");
            Press("u");
            Must(w.Words(0, w.Length) == text, "one step");
            // Backwards, and from another program.
            w.Clip = "ny"; Press("0 e v b p");
            Must(w.Words(0, 14) == "ny 🐦 på deg 0\n"[..14], $"what another program copied: {w.Words(0, 14)}");
            Press("u");
            // All of it, most of which is not in the box.
            w.Clip = "alt"; Press("g g V G p");
            Must(w.Words(0, w.Length) == "alt", $"in place of all: {w.Length} letters");
            Press("u");
            Must(w.Words(0, w.Length) == text, "and back");
            w.End();
        }
}

void VimFindsWholeWords()
{
    var w = Handed("vim", "whole", 12);
    // "1" is in 1, 10 and 11, and a word only once.
    w.Ends = (30, 30); w.Hands.Rested(); w.Settle();
    foreach (var k in new[] { "*", "n" }) { w.Press(Key(k)); w.Settle(); Must(w.Ends == (30, 30), $"{k}: {w.Ends}"); }
    w.End();
}

/// What is typed over something selected goes to the core as one change.
void TypedOverIsOneStep()
{
    foreach (var turns in new[] { 3, 500 })
        foreach (var keys in new[] { "vscode", "vim", "emacs" })
            foreach (var (from, to) in new[] { (0, 3), (20, 9), (4, -1) })
                foreach (var typed in new[] { "x", "h", "enter", "a\nb c" })
                {
                    var w = Handed(keys, $"typed-over-{keys}{turns}{from}{typed.Length}{typed[0]}", turns);
                    if (keys == "vim") { w.Press(Key("i")); w.Settle(); }
                    var text = w.Words(0, w.Length);
                    w.Ends = (from, to < 0 ? w.Length : to); w.Hands.Rested(); w.Settle();
                    w.Sent = 0; if (typed.Contains('\n')) w.Type(typed); else w.Press(Key(typed)); w.Settle();
                    Must(w.Sent == 1 && w.Words(0, w.Length) != text, $"{keys}, {typed} over {from} to {to}: {w.Sent} changes");
                    w.Change("undo"); w.Settle();
                    Must(w.Words(0, w.Length) == text, $"{keys}, {typed} over {from} to {to}: undone in one step");
                    w.End();
                }
}

/// The same keys twice: each when the one before it is done, and as fast as they come.  Both must end alike.
void KeysFasterThanTheAnswers(string keys, int seed, int turns)
{
    var dice = new Random(seed);
    var some = keys switch
    {
        "vim" => "h j k l w b e 0 $ x X p P u ctrl+r J D d d y y v V i i a o O A c r f ; . ~ 2 3 G g escape escape escape enter backspace up down left right shift+right delete ctrl+d ctrl+u * n N { } space a e i ø 🎉 z",
        "emacs" => "ctrl+f ctrl+b ctrl+n ctrl+p ctrl+a ctrl+e ctrl+d ctrl+k ctrl+w ctrl+y alt+y ctrl+space ctrl+space ctrl+space ctrl+g ctrl+t alt+f alt+b alt+d alt+u alt+l alt+c ctrl+x ctrl+u ctrl+/ ctrl+v enter backspace delete up down left right ctrl+left ctrl+right home end ctrl+home ctrl+end pageup pagedown shift+left a b space ø 🎉 i",
        _ => "ctrl+l ctrl+shift+k ctrl+z ctrl+y ctrl+c ctrl+x ctrl+v ctrl+left ctrl+right ctrl+backspace ctrl+delete enter backspace delete up down left right shift+left shift+up shift+down a b space ø 🎉 i a e o",
    };
    // Letters that come while something is on its way are sent together, and the core takes them back together: how much an undo takes
    // is not the same then, but in Vim, where all of an insert is one step.  With undo they need only end with the text the core has.
    var undoes = keys != "vim" && seed % 2 == 0;
    var undo = keys switch { "emacs" => new[] { "ctrl+/", "ctrl+u", "ctrl+x" }, _ => new[] { "ctrl+z", "ctrl+y" } };
    if (keys != "vim" && !undoes) some = string.Join(' ', some.Split(' ').Where(k => !undo.Contains(k)));
    var all = Enumerable.Range(0, 250).Select(_ => some.Split(' ') is var k ? k[dice.Next(k.Length)] : "").Append("escape").ToArray();
    (string Text, (int, int) Ends, bool Block, string Clip) Run(bool fast)
    {
        var name = $"{keys}{seed}-{++runs}";
        var w = Handed(keys, name, turns);
        // In the middle, so that there is something on both sides of the part in the box.
        w.Picked = (w.Length / 2, w.Length / 2); w.Hands.Rested(); w.Settle();
        var late = new Random(seed + 1000);
        for (var i = 0; i < all.Length; i++)
        {
            w.Press(Key(all[i]));
            if (!fast) w.Settle(); else if (late.Next(5) == 0) { if (late.Next(3) == 0) Thread.Sleep(1); w.Listen(); }
            if (!fast) trail[i] = $"{all[i]} {w.Ends}{(w.Hands.Block ? " block" : "")}";
        }
        w.Settle();
        var ended = (w.Words(0, w.Length), w.Ends, w.Hands.Block, w.Clip);
        Must(w.Rows == ended.Item1.Split('\n').Length, $"a row for each line, {name}");
        Must(w.Now("close", null)["ok"]!.GetValue<bool>(), "closed when saved");
        w.End();
        var kept = JsonNode.Parse(File.ReadAllText(Path.Combine(dir, name + ".ravn")))!["turns"]!.AsArray().Select(t => t!["text"]!.GetValue<string>());
        Must(string.Join("\n", kept) == ended.Item1, $"{name}: what is on disk is not what is on screen");
        return ended;
    }
    var (slow, quick) = (Run(false), Run(true));
    if (slow == quick || undoes) return;
    // The fewest of the keys that show it.
    var every = all;
    for (var n = 1; n < every.Length; n++)
    {
        all = every[..n];
        var (one, other) = (Run(false), Run(true));
        if (one != other) { (slow, quick) = (one, other); trail.AsSpan(n).Clear(); trail = trail[Math.Max(0, n - 12)..n].Concat(new string[251]).Take(251).ToArray(); break; }
    }
    var at = slow.Text.AsSpan().CommonPrefixLength(quick.Text);
    string Near(string t) => t[Math.Max(0, at - 30)..Math.Min(t.Length, at + 30)].Replace("\n", "|");
    throw new Exception($"{keys} {seed}: {slow.Ends} {slow.Block} and {quick.Ends} {quick.Block}, clipboard {slow.Clip == quick.Clip}, at {at}:\n{Near(slow.Text)}\n{Near(quick.Text)}\n{string.Join(", ", trail.Where(t => t is not null))}");
}

void WavesAreDrawnAsTheyAre()
{
    var w = new Waves();
    Must(w.Height(0, 1) == 0 && w.Bars(0.1, 0, 2, 32) == "M1 15V17M4 15V17", "silence is a line: " + w.Bars(0.1, 0, 2, 32));
    w.Add(0, new string('O', 50), false);
    w.Add(50, new string('0', 50), false);
    Must(w.Seconds == 2 && w.Height(0, 0.1) == 1 && w.Height(1.2, 1.3) == 0 && w.Height(5, 6) == 0 && w.Height(-3, -1) == 0, "loud, silent, and outside");
    Must(w.Bars(0.5, 0, 3, 32) == "M1 0V32M4 0V32M7 15V17", w.Bars(0.5, 0, 3, 32));
    // The same bar, wherever the drawing begins.
    Must(w.Bars(0.5, 1, 3, 32) == "M1 0V32M4 15V17", w.Bars(0.5, 1, 3, 32));
    w.Add(25, "00", true);
    Must(w.Seconds == 27 / 50.0 && w.Done && w.Height(0.5, 0.54) == 0, "what comes takes the place of what was there");
}

void WhatMovesWithTheSoundIsSteady()
{
    // Told four times a second, and up to 60 ms off: on screen it never goes back, and is never far away.
    var (steady, dice, off, last) = (new Steady(), new Random(1), 0.0, 10.0);
    steady.Is(10, 0);
    for (var i = 1; i < 600; i++)
    {
        var now = i / 60.0;
        if (i % 15 == 0) off = dice.NextDouble() * 0.12 - 0.06;
        var at = steady.At(10 + now + off, 1, now);
        Must(at > last && Math.Abs(at - 10 - now) < 0.1, $"{at} after {last}, at {10 + now}");
        last = at;
    }
    Must(steady.At(100, 1, 10) == 100, "a click elsewhere is gone to at once");
}

void KeysDoWhatTheListSays()
{
    var keys = new Keymap(new[] { ("ctrl+z", "undo"), ("ctrl+k ctrl+t", "timing"), ("ctrl++", "larger"), ("ctrl+shift+z", "redo") });
    List<string> Ctrl(string plain, string with = "", bool shift = false) => Keymap.Names(true, false, shift, false, plain, with);
    Must(keys.Press(Ctrl("z")) == (true, "undo") && keys.Press(Ctrl("z", "Z", true)) == (true, "redo"), "one key");
    Must(keys.Press(Ctrl("k")) == (true, null) && keys.Press(Ctrl("t")) == (true, "timing"), "two in a row");
    Must(keys.Press(Ctrl("k")) == (true, null) && keys.Press(Ctrl("z")) == (true, null) && keys.Press(Ctrl("z")) == (true, "undo"), "two that do nothing together, and then it is over");
    // "+" is on Shift on an American keyboard, and not on a Norwegian one.
    Must(keys.Press(Ctrl("=", "+", true)) == (true, "larger") && keys.Press(Ctrl("+")) == (true, "larger"), "a sign, wherever it is");
    Must(keys.Press(Ctrl("t")) == (false, null) && keys.Press(Keymap.Names(false, false, false, false, "z", "Z")) == (false, null), "the text's own");
    Must(Keymap.Names(true, true, true, true, "Up", "").Single() == "ctrl+alt+shift+cmd+up", "in the order the core has them");
}

void ASubtitleIsReadAndPlaced()
{
    var runs = new Cue("a &lt;<b>b<i>c</i></b>\n&amp; <u>d</u>", 0, 1).Runs();
    Must(runs.SequenceEqual(new[] { ("a <", false, false, false), ("b", true, false, false), ("c", true, true, false), ("\n& ", false, false, false), ("d", false, false, true) }), string.Join("|", runs));
    Must(Cue.Where(0) == (1, 0) && Cue.Where(7) == (0, 2) && Cue.Where(3) == (2, 0), "as on a keypad");
    Must(Cue.At(10, 10, 300, 300) == 7 && Cue.At(150, 299, 300, 300) == 2 && Cue.At(900, 150, 300, 300) == 6 && Cue.At(-5, 900, 300, 300) == 1, "where the pointer is");
    Must(Cue.Step(0, 0, 1) == 5 && Cue.Step(8, 0, 1) == 8 && Cue.Step(5, -1, 0) == 4 && Cue.Step(1, -1, -1) == 1, "a step, and no further than the edge");
    Must(Look.Cut(new[] { new Look(2, 3, "bold"), new Look(4, 9, "italic"), new Look(0, 3, "yellow") }, 8).SequenceEqual(new[] { (0, 2, false, false, false), (2, 2, true, false, false), (4, 1, true, true, false), (5, 3, false, true, false) }), "cut where it changes");
    Must(Look.Cut(Array.Empty<Look>(), 0).Count == 0 && Look.Cut(Array.Empty<Look>(), 4).Count == 1, "a line with nothing on it");
}

/// Styles, places, times, keys: what the window asks for, and that the answers are as it reads them.
void TheWindowsNewQuestionsAreAnswered()
{
    var w = new Box(service);
    var data = Path.Combine(dir, "data-new");
    w.Now("hello", new JsonObject { ["data_dir"] = data, ["system"] = "en" });
    w.Now("open", new JsonObject { ["path"] = Seeded("new", 6) });
    w.Now("style", new JsonObject { ["from"] = 1, ["to"] = 1, ["text"] = "bold" });
    Must(w.All[0]["looks"]!.ToJsonString() == "[[0,3,\"bold\"]]", $"the word there: {w.All[0].ToJsonString()}");
    w.Now("style", new JsonObject { ["from"] = 0, ["to"] = 6, ["text"] = "yellow" });
    Must(w.All[0]["looks"]!.AsArray().Any(l => l![2]!.GetValue<string>() == "yellow"), "marked");
    w.Now("put", new JsonObject { ["from"] = 0, ["to"] = 0, ["spot"] = 7 });
    Must(w.All[0]["spot"]!.GetValue<int>() == 7 && w.All[1]["spot"]!.GetValue<int>() == 0, "one turn's subtitles, and not the next one's");
    var cue = w.Now("subtitle", new JsonObject { ["time"] = 0.2 })["subtitle"]!;
    var runs = new Cue(cue["lines"]!.GetValue<string>(), cue["spot"]!.GetValue<int>(), cue["until"]!.GetValue<double>()).Runs();
    Must(cue["spot"]!.GetValue<int>() == 7 && runs[0] is ("hei", true, false, false), $"on the picture: {cue.ToJsonString()}");
    Must(w.Now("subtitle", new JsonObject { ["time"] = 500 })["subtitle"] is null, "and nothing after the end");
    w.Now("style", new JsonObject { ["from"] = 0, ["to"] = 6, ["text"] = "" });
    Must(w.All[0]["looks"]!.AsArray().Count == 0, "cleared");

    double? Time(int at) => w.Now("time", new JsonObject { ["at"] = at, ["sentence"] = true })["time"]?.GetValue<double>();
    var second = w.Text.IndexOf('\n') + 5;
    Must(Time(second) is >= 1 and < 1.1, $"a click goes to the beginning of the sentence: {Time(second)}");
    w.Now("shift", new JsonObject { ["time"] = 1.0 });
    Must(Time(second) is >= 2 and < 2.1, $"a second later: {Time(second)}");
    w.Now("tie", new JsonObject { ["at"] = second, ["time"] = 4.0 });
    Must(w.State!["pins"]!.AsArray().Select(p => p!.GetValue<double>()).Single() == 4.0, $"synced: {w.State["pins"]!.ToJsonString()}");
    Must(w.State.AsObject().ContainsKey("not_timed") && w.State["not_timed"] is null, "and can be moved");

    w.Now("dress", new JsonObject { ["dress"] = new JsonObject { ["font"] = "serif", ["size"] = 20, ["apart"] = 175 } });
    Must(w.State!["dress"]!["font"]!.GetValue<string>() == "serif" && w.State["dress"]!["size"]!.GetValue<int>() == 20 && w.State["dress"]!["apart"]!.GetValue<int>() == 175, "set otherwise");

    // The keys, before and after the user has changed them.
    (Keymap Keys, JsonNode Shown, string Path) Read(bool on) { var k = w.Now("keymap", new JsonObject { ["on"] = on }); return (new Keymap(k["keys"]!.AsArray().Select(p => (p![0]!.GetValue<string>(), p[1]!.GetValue<string>()))), k["shown"]!, k["path"]!.GetValue<string>()); }
    var (keys, shown, path) = Read(true);
    Must(File.Exists(path) && path.StartsWith(data), "a file of one's own");
    Must(keys.Press(Keymap.Names(true, false, false, false, "z", "Z")) == (true, "undo") && shown["undo"]!.GetValue<string>().Contains('Z'), "undo");
    Must(keys.Press(Keymap.Names(false, false, false, false, "f9", "")) == (true, "video") && keys.Press(Keymap.Names(false, false, true, false, "f9", "")) == (true, "subtitles"), "the picture's keys");
    Must(keys.Press(Keymap.Names(false, true, true, false, "up", "")) == (true, "subtitle-up"), "and the subtitle's");
    var names = new JsonObject { ["speaker-1"] = "Change speaker to Kari", ["speaker-2"] = null, ["undo"] = null };
    var found = w.Now("actions", new JsonObject { ["text"] = "", ["names"] = names.DeepClone() })["actions"]!.AsArray().ToDictionary(a => a!["id"]!.GetValue<string>(), a => a!["name"]!.GetValue<string>());
    Must(found["speaker-1"] == "Change speaker to Kari" && !found.ContainsKey("speaker-2") && !found.ContainsKey("undo") && found.ContainsKey("timing"), "what can be done now");
    // Each of them is something the window does (MainWindow.Keys.cs).
    var known = new HashSet<string>("open import export play play-here back on slower faster undo redo find find-next find-back place-back place-on keys-vscode keys-vim keys-emacs replace doubt doubt-back checked unchecked go-on quote bold italic underline mark-yellow mark-green mark-blue plain style larger smaller usual-size timing fit another video subtitles subtitle-up subtitle-down subtitle-left subtitle-right earlier settings keys keymap about close palette".Split(' '));
    var all = w.Now("actions", new JsonObject { ["text"] = "" })["actions"]!.AsArray().Select(a => a!["id"]!.GetValue<string>()).Concat(shown.AsObject().Select(k => k.Key));
    Must(all.Where(id => !known.Contains(id) && !id.StartsWith("speaker-")).ToList() is { Count: 0 }, "nothing the window does not know: " + string.Join(" ", all.Where(id => !known.Contains(id))));
    w.Now("close", null);
    w.End();
}

/// Import, the sound as waves, and the time of each word: as the window asks for them.
void ATextFromElsewhereGetsItsTimes()
{
    var hello = new JsonObject { ["data_dir"] = Path.Combine(dir, "data-fit"), ["system"] = "en" };
    Pretend(hello, "fits", "if [ \"$1\" = --waves ]; then echo '{\"kind\":\"waves\",\"at\":0,\"letters\":\"00OO\"}'; echo '{\"kind\":\"waves\",\"at\":4,\"letters\":\"OO00\"}'; exit; fi\n"
        + "if [ \"$1\" = --voice ]; then echo '{\"kind\":\"like\",\"voices\":[[0,[0.5,0.5]]]}'; exit; fi\n"
        + "echo '{\"kind\":\"opened\",\"duration\":9.0}'\necho '{\"kind\":\"turn\",\"heard\":2.0,\"turn\":{\"speaker\":0,\"text\":\"Hei du\",\"words\":[[0,3,0.5,1.0,0.9],[4,2,1.0,2.0,0.2]],\"start\":0.5,\"end\":2.0,\"lang\":\"en\"}}'\necho '{\"kind\":\"done\"}'\n");
    var file = Path.Combine(dir, "fit.txt");
    File.WriteAllText(file, "Hei, du!");
    File.WriteAllText(Path.Combine(dir, "fit.mp3"), "sound");
    var w = new Box(service);
    var said = w.Now("hello", hello);
    Must(said["imports"]!.AsArray().Any(k => k!.GetValue<string>() == "docx"), "the kinds to import");
    Must(said["folders"]!["models"]!.GetValue<string>() == Path.Combine(dir, "models") && said["folders"]!["versions"] is not null, "where things are kept");
    w.Now("open", new JsonObject { ["path"] = file });
    Must(w.Text == "Hei, du!" && File.ReadAllText(file) == "Hei, du!", "imported, and the file left as it was");
    Must(w.State!["path"]!.GetValue<string>().EndsWith("fit.ravn") && w.State["recording"] is not null, "saved beside it, with its recording");

    Must(w.FirstTime == "", "no guess at a time");
    w.Now("waves", null);
    w.Until(() => w.Waves.Done, "all the waves");
    Must(w.Waves.Seconds == 8 / 50.0 && w.Waves.Height(0.04, 0.12) == 1 && w.Waves.Height(0, 0.04) == 0, "the waves as the engine said them");

    Must(w.State!["banner"]!["does"]!.GetValue<string>() == "fit", "the banner offers to find the times");
    Must(w.Now("fit", null)["ask"]!["name"]!.GetValue<string>() == "fit.mp3", "asked for the language first");
    Must(w.Now("fit", new JsonObject { ["languages"] = new JsonArray("en") })["ask"] is null, "and not again");
    w.Until(() => w.State!["progress"] is null && w.State["banner"] is null, "the times");
    Must(w.Text == "Hei, du!", "no letter is changed");
    Must(w.FirstTime == "0:00", $"the time is known: {w.FirstTime}");

    // Somebody without a name gets one, and then the voice is learned and forgotten.
    w.Now("somebody", new JsonObject { ["from"] = 0, ["to"] = 0, ["text"] = "Speaker 1" });
    int Who(string name) => w.State!["speakers"]!.AsArray().Select(n => n?.GetValue<string>()).ToList().IndexOf(name);
    Must(w.State!["known"]![Who("Speaker 1")] is null, "nobody to know yet");
    w.Now("rename", new JsonObject { ["who"] = Who("Speaker 1"), ["text"] = "Kari" });
    Must(!w.State!["known"]![Who("Kari")]!.GetValue<bool>(), "a name, and not known");
    w.Now("know", new JsonObject { ["who"] = Who("Kari"), ["on"] = true });
    w.Said = "";
    w.Until(() => w.Said != "", "the voice");
    Must(w.State!["known"]![Who("Kari")]!.GetValue<bool>() && w.Now("voices", null)["voices"]!.ToJsonString() == "[\"Kari\"]", $"known now: {w.Said}");
    Must(w.Now("voices", new JsonObject { ["forget"] = "Kari" })["voices"]!.AsArray().Count == 0 && !w.State!["known"]![Who("Kari")]!.GetValue<bool>(), "and forgotten");
    var one = w.Now("said", new JsonObject { ["time"] = 0.7 });
    Must(one["place"]!.ToJsonString() == "[0,4]" && one["times"]!.ToJsonString() == "[0.5,1.0]" , $"the word being said, and when: {one.ToJsonString()}");
    Must(w.Now("close", null)["ok"]!.GetValue<bool>(), "closed");
    w.End();
}

/// The window's part in it (MainWindow.Text.cs, TextPane.cs), with a string for a text box.  It treats what is selected as rich
/// edit does at its worst: what is put in at the end of it becomes part of it.
sealed class Box : IHanded
{
    /// What the box holds, and what is selected in it.
    public string Text = "";
    private int a, z;
    private bool back;
    /// Lines from the engine, and how many of them came while an edit was on its way.
    public int Heard, Between, Rows;
    public readonly List<JsonNode> All = new();
    public readonly Waves Waves = new();
    public readonly System.Diagnostics.Stopwatch Own = new();
    public JsonNode? State;
    /// The time beside the first line, and what was said for a moment.
    public string? FirstTime, Said = "";
    private readonly BlockingCollection<Action> posted = new();
    private readonly Service service;
    private readonly Sheet sheet = new();
    private readonly Selected reach = new();
    private (int, int)? over;
    private readonly HashSet<int> edits = new();
    private readonly Queue<Action> next = new();
    private int waited;
    private (int, int) selected;

    public Box(string exe) { Hands = new Hands(this); service = new Service(exe, posted.Add, Take, () => throw new Exception("the core stopped")); }

    private int Ahead => Text.Length - sheet.Shown.Length + sheet.Ahead;
    public int Length => sheet.Whole.Length + Ahead;
    public int Lines => sheet.Whole.Lines;
    private bool Holds(int at) => at >= sheet.From && at <= sheet.From + Text.Length;
    public (int Anchor, int Active) Ends
    {
        get => reach.Read(a, z, back, sheet.From, Text.Length);
        set => (a, z, back) = reach.Set(value.Anchor, value.Active, sheet.From, Text.Length);
    }
    private (int From, int To) Selected => (Math.Min(Ends.Anchor, Ends.Active), Math.Max(Ends.Anchor, Ends.Active));
    /// Any part of the text as it is on screen.
    public string Words(int from, int to)
    {
        if (Holds(from) && Holds(to)) return Text[(from - sheet.From)..(to - sheet.From)];
        if (!sheet.Settled || Text != sheet.Shown) return string.Concat(sheet.Whole.Text(0, sheet.From), Text, sheet.Whole.Text(sheet.From + sheet.Shown.Length - sheet.Ahead, sheet.Whole.Length))[from..to];
        return sheet.Whole.Text(from, to);
    }

    public void Listen() { while (posted.TryTake(out var one)) one(); }
    public void Settle() { do if (posted.TryTake(out var one, 20)) one(); while (!sheet.Settled || next.Count > 0 || posted.Count > 0 || !Hands.Idle); }
    public void Until(Func<bool> so, string what) { while (!so()) if (posted.TryTake(out var one, 10000)) one(); else throw new Exception("never came: " + what); }
    public JsonNode Now(string cmd, JsonObject? with)
    {
        JsonNode? answer = null;
        service.Ask(cmd, with, a => answer = a);
        while (answer is null) if (posted.TryTake(out var one, 10000)) one(); else throw new Exception("no answer to " + cmd);
        return answer;
    }

    private bool Still() { Look(); return sheet.Settled; }
    /// The box is given the lines around another one, as when it is scrolled.
    public void Slide(int line)
    {
        if (!Still()) return;
        var (ends, was) = (Ends, Words(Selected.From, Selected.To));
        if (!sheet.Around(line)) return;
        Text = sheet.Shown;
        Ends = ends;
        if (Ends != ends || Words(Selected.From, Selected.To) != was) throw new Exception("another part, and something else is selected");
    }
    /// Before a key.  False: it is let go.
    private bool Home()
    {
        if (Still() && !Holds(Ends.Active)) Slide(sheet.Whole.Line(Ends.Active));
        over = sheet.Settled && Selected.From < Selected.To && (!Holds(Selected.From) || !Holds(Selected.To)) ? Selected : null;
        return Holds(Ends.Active);
    }
    /// Type over what is selected.
    public void Type(string text)
    {
        if (!Home()) return;
        Text = new Edit(a, z - a, text).On(Text);
        a = z = a + text.Length;
        Look();
    }
    public void Back()
    {
        if (!Home()) return;
        if (a == z && a > 0) a -= a > 1 && char.IsLowSurrogate(Text[a - 1]) ? 2 : 1;
        Type("");
    }
    public void Change(string cmd, JsonObject? with = null) => Change(cmd, () => with, null);
    private void Change(string cmd, Func<JsonObject?> with, Action<JsonNode>? then)
    {
        Look();
        if (sheet.Waiting) { next.Enqueue(() => Change(cmd, with, then)); return; }
        sheet.Wait(z);
        selected = Ends;
        waited = service.Ask(cmd, with(), then);
    }

    // ---- the keys, as in MainWindow.Keys.cs ----

    public readonly Hands Hands;
    private Keymap keymap = new(Array.Empty<(string, string)>());
    private HashSet<string> actions = new();
    public string Clip = "";
    private string ours = "", sought = "";
    /// How many changes have been sent.
    public int Sent;
    public void ReadKeys(JsonNode said)
    {
        keymap = new Keymap(said["keys"]!.AsArray().Select(k => (k![0]!.GetValue<string>(), k[1]!.GetValue<string>())));
        actions = said["shown"]!.AsObject().Select(k => k.Key).ToHashSet();
        Hands.Choose(said["chosen"]!.GetValue<string>(), said["block"]!.GetValue<bool>());
    }
    public void Press(Stroke key) => Hands.Press(key);

    public bool InText => true;
    public bool Behind { get { Look(); return sheet.Waiting; } }
    public bool Away { get { Look(); return !sheet.Settled && !Holds(Ends.Active); } }
    public void WhenTold(Action then) => next.Enqueue(then);
    public bool HalfPressed => keymap.Waits;
    public (int Anchor, int Active) Picked
    {
        get => Ends;
        set { if (!Holds(value.Active)) Slide(sheet.Whole.Line(Math.Clamp(value.Active, 0, sheet.Whole.Length))); Ends = value; }
    }
    public void Stand(int at) { var goesOn = went.At == Ends.Active; Picked = (at, at); if (goesOn) went.At = at; }
    public void AskHands(string cmd, Func<JsonObject> with, Action<JsonNode> then) => Change(cmd, with, then);
    public void Put(Edit change) { sheet.Wait(z); selected = Ends; Answered(change); Picked = Ends; }
    public void PutOnClipboard(string text) => Clip = ours = text;
    public void Clipboard(Action<string, bool> then) { if (Clip != "" && Clip == ours) then("", true); else then(Clip, false); }
    public void ShowBlock() { }
    public void Middle() { }
    public void Run(string id, Action done)
    {
        if (id is "undo" or "redo") Change(id);
        else if (id is "place-back" or "place-on") { Hands.Go(id == "place-on", done); return; }
        else if (id is "find-next" or "find-back") { Look(sought, id == "find-next", done); return; }
        done();
    }
    private bool wholeWord;
    public void Find(string text, bool on, Action done) { wholeWord = true; Look(text, on, done); }
    private void Look(string text, bool on, Action done)
    {
        sought = text;
        if (text == "") { done(); return; }
        Look();
        if (sheet.Waiting) { next.Enqueue(() => Look(text, on, done)); return; }
        service.Ask("find", new JsonObject { ["text"] = text, ["whole"] = wholeWord }, said =>
        {
            var all = said["places"]!.GetValue<(int At, int Length)[]>();
            var at = Selected.From;
            if (all.Length > 0) { var m = on ? all.FirstOrDefault(p => p.At > at, all[0]) : all.LastOrDefault(p => p.At < at, all[^1]); Picked = (m.At, m.At + (Hands.Block ? 0 : m.Length)); }
            done();
        });
    }
    private string dead = "";
    public void Copied() { Look(); service.Ask("copied"); }
    public bool Key(Stroke key, bool held)
    {
        var (taken, does) = keymap.Press(key.Names);
        if (does is not null) { if (actions.Contains(does)) Run(does, () => { }); else Hands.Run(does); return true; }
        if (taken) return true;
        // The system puts the two together, if both are the box's.
        var accent = held ? "" : dead;
        dead = key.Dead && !held ? key.Typed : "";
        if (key.Dead) return true;
        var (anchor, active) = Ends;
        switch (key.Word)
        {
            case "up" or "down": GoRows(key.Word == "up" ? -1 : 1, key.Shift, Hands.Block); break;
            case "left" or "right":
                if (anchor != active && !key.Shift) { Picked = key.Word == "left" ? (Selected.From, Selected.From) : (Selected.To, Selected.To); break; }
                if (!Home()) break;
                var i = z; if (back) i = a;
                i = key.Word == "left" ? i - (i > 1 && char.IsLowSurrogate(Text[i - 1]) ? 2 : Math.Min(1, i)) : i + (i < Text.Length && char.IsHighSurrogate(Text[i]) ? 2 : i < Text.Length ? 1 : 0);
                Picked = (key.Shift ? anchor : i + sheet.From, i + sheet.From);
                break;
            case "home" or "end":
                if (!Home()) break;
                var (row, to) = (Foot(active - sheet.From).Y, active - sheet.From);
                if (key.Ctrl) to = key.Word == "home" ? -sheet.From : Length - sheet.From;
                else if (key.Word == "home") while (to > 0 && Foot(to - 1).Y == row) to--;
                else while (to < Text.Length && Foot(to + 1).Y == row) to++;
                if (to > 0 && to < Text.Length && char.IsLowSurrogate(Text[to])) to--;
                Picked = (key.Shift ? anchor : to + sheet.From, to + sheet.From);
                break;
            case "pageup" or "pagedown": GoHalves(key.Word == "pageup" ? -2 : 2, key.Shift, Hands.Block); break;
            case "backspace": Back(); break;
            case "delete": if (a == z) { if (!Home() || z == Text.Length) break; Ends = (Ends.Active, Ends.Active + (char.IsHighSurrogate(Text[z]) ? 2 : 1)); } Type(""); break;
            case "enter": Type("\n"); break;
            default: if (key.Typed != "") Type(accent == "^" && key.Typed == "e" ? "ê" : key.Typed); break;
        }
        return true;
    }

    // Each row has ten letters.
    private string laid = "\0";
    private (int X, int Y)[] feet = Array.Empty<(int, int)>();
    private (double X, double Y) Foot(int at)
    {
        at = Math.Clamp(at, 0, Text.Length);
        if (!ReferenceEquals(laid, Text))
        {
            (laid, feet) = (Text, new (int, int)[Text.Length + 1]);
            var (x, y) = (0, 0);
            for (var i = 0; i <= Text.Length; i++)
            {
                // Never between the two halves of one character.
                if (i < Text.Length && (x == 10 && Text[i] != '\n' || x == 9 && char.IsHighSurrogate(Text[i]))) (x, y) = (0, y + 20);
                feet[i] = (x++, y);
                if (i < Text.Length && Text[i] == '\n') (x, y) = (0, y + 20);
            }
        }
        return feet[at];
    }
    private (int At, double X) went = (-1, 0);
    public void GoRows(int rows, bool select, bool stay)
    {
        var (anchor, at) = Ends;
        if (!Holds(at)) Picked = Ends;
        if (!Holds(at)) return;
        if (went.At != at) went = (at, Foot(at - sheet.From).X);
        var to = Steps.Go(at, rows, went.X, stay, Length, place =>
        {
            var line = sheet.Whole.Line(Math.Clamp(place, 0, sheet.Whole.Length));
            if (!Holds(place) || line < sheet.First + 5 || line > sheet.First + Text.Count(c => c == '\n') - 5) Slide(line);
            return (sheet.From, Text.Length);
        }, i => Foot(i - sheet.From));
        if (Holds(to) && to - sheet.From is var i && i > 0 && i < Text.Length && char.IsLowSurrogate(Text[i])) to--;
        Picked = (select ? anchor : to, to);
        went.At = to;
    }
    public void GoHalves(int halves, bool select, bool stay) => GoRows(halves * 10, select, stay);

    public void End() => service.Close();
    public int Whole => sheet.Whole.Length;
    /// Something from the engine, just now.
    public void Hear(int at, string text) => Take(new JsonObject { ["event"] = "heard", ["change"] = new JsonObject { ["at"] = at, ["removed"] = 0, ["text"] = text, ["cursor"] = null } });

    private void Look()
    {
        if (sheet.Typed(Text, z, over) is not { } e) return;
        over = null;
        Sent++;
        var id = service.Ask("edit", new JsonObject { ["at"] = e.At, ["removed"] = e.Removed, ["text"] = e.Text });
        if (sheet.Waiting) (selected, waited) = (Ends, id); else edits.Add(id);
    }
    private int choice;
    private void Show(string wanted, (int, int) ends)
    {
        if (sheet.Choice == choice && Sheet.Difference(Text, wanted, wanted.Length) is { } e)
        {
            // Rich edit at its worst.
            a = e.Moved(a);
            z = z == e.At ? z + e.Text.Length : e.Moved(z);
        }
        (choice, Text) = (sheet.Choice, wanted);
        (a, z) = (Math.Min(a, Text.Length), Math.Min(z, Text.Length));
        Ends = ends;
    }
    private void Answered(Edit? change)
    {
        var (text, ends, _) = sheet.Answered(change, Text, Ends, selected);
        Show(text, ends);
    }
    private void Take(JsonNode said)
    {
        if (said["ok"]?.GetValue<bool>() == false) throw new Exception(said.ToJsonString());
        if (said["event"]?.GetValue<string>() == "waves") { Waves.Add(said["from"]!.GetValue<int>(), said["heights"]!.GetValue<string>(), said["done"]!.GetValue<bool>()); return; }
        var c = said["change"] is { } n ? Edit.Of(n) : null;
        var id = said["id"]?.GetValue<int>() ?? 0;
        if (said["opened"] is { } o) { sheet.Open(o["text"]!.GetValue<string>(), 0); Text = sheet.Shown; choice = sheet.Choice; Ends = (0, 0); }
        if (edits.Remove(id)) sheet.Done(c);
        else if (id != 0 && id == waited) { waited = 0; Answered(c); }
        else if (c is not null)
        {
            Heard++;
            if (!sheet.Settled) Between++;
            var was = Words(Selected.From, Selected.To);
            var (text, did) = sheet.Heard(c, Text);
            Show(text, did.Kept(Ends));
            if (Words(Selected.From, Selected.To) != was) throw new Exception($"something else is selected after {said.ToJsonString()}");
        }
        if (Selected is var (from, to) && (from < 0 || to > Length)) throw new Exception($"{Selected} is selected of {Length} after {said.ToJsonString()}");
        if (!sheet.Agrees) throw new Exception($"the two texts part after {said.ToJsonString()}");
        if (said["rows"] is { } first && first["from"]!.GetValue<int>() == 0 && first["rows"]!.AsArray().Count > 0) FirstTime = first["rows"]![0]!["time"]!.GetValue<string>();
        if (said["toast"]?.GetValue<string>() is { } toast) Said = toast;
        if (said["rows"] is { } those)
        {
            All.RemoveRange(those["from"]!.GetValue<int>(), those["removed"]!.GetValue<int>());
            All.InsertRange(those["from"]!.GetValue<int>(), those["rows"]!.AsArray().Select(one => one!.DeepClone()));
            Rows = All.Count;
        }
        if (said["state"] is { } s) State = s.DeepClone();
        service.Answered(said);
        Look();
        while (next.Count > 0 && !sheet.Waiting) next.Dequeue()();
    }
}
