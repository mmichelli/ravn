// A window without a screen: it types faster than the core answers, while the engine adds lines at the
// end, and must end up with the text the core has.
using System.Collections.Concurrent;
using System.Text.Json;
using System.Text.Json.Nodes;
using Ravn;

var service = Path.GetFullPath(args.Length > 0 ? args[0] : "target/debug/ravn-service");
var dir = Directory.CreateTempSubdirectory("ravn-check-").FullName;
try
{
    ItKnowsWhatWasTyped();
    foreach (var seed in Enumerable.Range(1, 12)) FastTypingEndsRight(seed, engine: false);
    if (!OperatingSystem.IsWindows()) foreach (var seed in Enumerable.Range(1, 6)) FastTypingEndsRight(seed, engine: true);
    TypingBehindAKeyLandsWhereItWould();
    WavesAreDrawnAsTheyAre();
    WhatMovesWithTheSoundIsSteady();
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

void FastTypingEndsRight(int seed, bool engine)
{
    var dice = new Random(seed);
    var name = $"{(engine ? "heard" : "typed")}{seed}";
    var hello = new JsonObject { ["data_dir"] = Path.Combine(dir, "data"), ["system"] = "en" };
    var w = new Box(service);
    if (engine && !OperatingSystem.IsWindows())
    {
        // One that goes on hearing while there is typing.
        var says = string.Concat(Enumerable.Range(1, 60).Select(i => $"echo '{{\"kind\":\"turn\",\"heard\":{i}.0,\"turn\":{{\"speaker\":{i % 3},\"text\":\"Hei 🐦 {i}\",\"words\":[[0,3,{i}.0,{i}.2,0.9],[4,1,{i}.2,{i}.4,0.2]],\"start\":{i}.0,\"end\":{i}.5,\"lang\":\"en\"}}}}'\nsleep 0.004\n"));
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
    else w.Now("open", new JsonObject { ["path"] = Seeded(name, 8) });
    for (var i = 0; i < 600; i++)
    {
        int Place() { var p = dice.Next(w.Text.Length + 1); return p < w.Text.Length && char.IsLowSurrogate(w.Text[p]) ? p + 1 : p; }
        switch (dice.Next(12))
        {
            case 0: w.Change("undo"); break;
            case 1: w.Change("redo"); break;
            case 2: w.Change("replace", new JsonObject { ["text"] = "hei", ["with"] = "🐦!", ["whole"] = false }); break;
            case 3: w.Cursor = Place(); break;
            case 4: { var (a, z) = (Place(), Place()); w.Type(Math.Min(a, z), Math.Min(Math.Abs(a - z), 7), ""); break; }
            case 5: w.Type(w.Cursor, 0, "\n"); break;
            case 6: w.Back(); break;
            default: w.Type(w.Cursor, 0, new[] { "a", " ", "ø", "🎉", "to ord", "å\nb " }[dice.Next(6)]); break;
        }
        // The engine hears while there is typing, not after it.
        if (engine) Thread.Sleep(1);
        // Now and then the answers get through; mostly they come late.
        if (dice.Next(4) == 0) { if (dice.Next(3) == 0) Thread.Sleep(3); w.Listen(); }
    }
    w.Settle();
    if (engine) { var until = DateTime.UtcNow.AddSeconds(20); while (w.State?["progress"] is not null && DateTime.UtcNow < until) { Thread.Sleep(5); w.Settle(); } }
    var text = w.Text;
    Must(w.Rows == text.Split('\n').Length, $"a row for each line: {w.Rows}, {text.Split('\n').Length}");
    Must(w.Now("close", null)["ok"]!.GetValue<bool>(), "closed when saved");
    w.End();
    var kept = JsonNode.Parse(File.ReadAllText(Path.Combine(dir, name + ".ravn")))!["turns"]!.AsArray().Select(t => t!["text"]!.GetValue<string>());
    Must(string.Join("\n", kept) == text, $"seed {seed}: what is on disk is not what is on screen");
    if (engine) Must(w.Heard == 60 && w.Between > 0, $"the engine was heard, some of it with edits under way: {w.Heard}, {w.Between}");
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
        w.Cursor = 7; w.Type(7, 0, "\n"); Then(); w.Type(w.Cursor, 0, "x"); Then(); w.Type(w.Cursor, 0, "y"); w.Settle();
        Must(w.Text == "hei 🐦\nxypå deg 0\nhei 🐦 på deg 1", $"Enter and on: {w.Text}");
        w.Cursor = 7; w.Back(); Then(); w.Type(w.Cursor, 0, "!"); w.Settle();
        Must(w.Text == "hei 🐦! xypå deg 0\nhei 🐦 på deg 1", $"joined and on: {w.Text}");
        w.Change("undo"); Then(); w.Change("undo"); Then(); w.Settle();
        Must(w.Text == "hei 🐦\nxypå deg 0\nhei 🐦 på deg 1", $"undone twice: {w.Text}");
        w.End();
    }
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
    Must(Math.Abs(w.End(0.2, 1.8) - 1) < 0.03, $"a pause is not part of the word: {w.End(0.2, 1.8)}");
    Must(w.End(0.2, 0.6) == 0.6 && w.End(1.9, 9) == 9, "nor is anything taken off that is heard, or not known yet");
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

/// Import, the sound as waves, and the time of each word: as the window asks for them.
void ATextFromElsewhereGetsItsTimes()
{
    var hello = new JsonObject { ["data_dir"] = Path.Combine(dir, "data-fit"), ["system"] = "en" };
    Pretend(hello, "fits", "if [ \"$1\" = --waves ]; then echo '{\"kind\":\"waves\",\"at\":0,\"letters\":\"00OO\"}'; echo '{\"kind\":\"waves\",\"at\":4,\"letters\":\"OO00\"}'; exit; fi\n"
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

    w.Now("waves", null);
    w.Until(() => w.Waves.Done, "all the waves");
    Must(w.Waves.Seconds == 8 / 50.0 && w.Waves.Height(0.04, 0.12) == 1 && w.Waves.Height(0, 0.04) == 0, "the waves as the engine said them");

    Must(w.State!["banner"]!["does"]!.GetValue<string>() == "fit", "the banner offers to find the times");
    Must(w.Now("fit", null)["ask"]!["name"]!.GetValue<string>() == "fit.mp3", "asked for the language first");
    Must(w.Now("fit", new JsonObject { ["languages"] = new JsonArray("en") })["ask"] is null, "and not again");
    w.Until(() => w.State!["progress"] is null && w.State["banner"] is null, "the times");
    Must(w.Text == "Hei, du!", "no letter is changed");
    // The word being said, and when it and the next one begin: what is lit in the strip.
    var place = w.Now("said", new JsonObject { ["time"] = 0.7 })["place"]!;
    var (at, length) = (place[0]!.GetValue<int>(), place[1]!.GetValue<int>());
    double Time(int p) => w.Now("time", new JsonObject { ["at"] = p })["time"]!.GetValue<double>();
    Must(at == 0 && Time(at) == 0.5 && Time(at + length) == 1.0, $"{place.ToJsonString()} {Time(at)} {Time(at + length)}");
    Must(w.Now("close", null)["ok"]!.GetValue<bool>(), "closed");
    w.End();
}

/// The window's part in it (MainWindow.Text.cs), with a string for a text box.
sealed class Box
{
    public string Text = "";
    /// Lines from the engine, and how many of them came while an edit was on its way.
    public int Heard, Between;
    public int Cursor, Rows;
    public readonly Waves Waves = new();
    public JsonNode? State;
    private readonly BlockingCollection<Action> posted = new();
    private readonly Service service;
    private readonly Sheet sheet = new();
    private readonly HashSet<int> edits = new();
    private readonly Queue<Action> next = new();
    private int waited;

    public Box(string exe) => service = new Service(exe, posted.Add, Take, () => throw new Exception("the core stopped"));

    public void Listen() { while (posted.TryTake(out var one)) one(); }
    public void Settle() { do if (posted.TryTake(out var one, 20)) one(); while (!sheet.Settled || next.Count > 0 || posted.Count > 0); }
    public void Until(Func<bool> so, string what) { while (!so()) if (posted.TryTake(out var one, 10000)) one(); else throw new Exception("never came: " + what); }
    public JsonNode Now(string cmd, JsonObject? with)
    {
        JsonNode? answer = null;
        service.Ask(cmd, with, a => answer = a);
        while (answer is null) if (posted.TryTake(out var one, 10000)) one(); else throw new Exception("no answer to " + cmd);
        return answer;
    }
    public void Type(int at, int removed, string text) { Text = new Edit(at, removed, text).On(Text); Cursor = at + text.Length; Look(); }
    public void Back() { if (Cursor == 0) return; var n = Cursor > 1 && char.IsLowSurrogate(Text[Cursor - 1]) ? 2 : 1; Type(Cursor - n, n, ""); }
    public void Change(string cmd, JsonObject? with = null)
    {
        Look();
        if (sheet.Waiting) { next.Enqueue(() => Change(cmd, with)); return; }
        sheet.Wait(Cursor);
        waited = service.Ask(cmd, with);
    }
    public void End() => service.Close();

    private void Look()
    {
        if (sheet.Typed(Text, Cursor) is not { } e) return;
        var id = service.Ask("edit", new JsonObject { ["at"] = e.At, ["removed"] = e.Removed, ["text"] = e.Text });
        if (sheet.Waiting) waited = id; else edits.Add(id);
    }
    private void Take(JsonNode said)
    {
        if (said["ok"]?.GetValue<bool>() == false) throw new Exception(said.ToJsonString());
        if (said["event"]?.GetValue<string>() == "waves") { Waves.Add(said["from"]!.GetValue<int>(), said["heights"]!.GetValue<string>(), said["done"]!.GetValue<bool>()); return; }
        var c = said["change"] is { } n ? new Edit(n["at"]!.GetValue<int>(), n["removed"]!.GetValue<int>(), n["text"]!.GetValue<string>(), n["cursor"]?.GetValue<int>()) : null;
        var id = said["id"]?.GetValue<int>() ?? 0;
        if (said["opened"] is { } o) { Text = o["text"]!.GetValue<string>(); sheet.Open(Text); }
        if (edits.Remove(id)) sheet.Done(c);
        else if (id != 0 && id == waited) { var (text, cursor) = sheet.Answered(c, Text, Cursor); Cursor = Math.Clamp(cursor ?? Sheet.Difference(Text, text, text.Length)?.Moved(Cursor) ?? Cursor, 0, text.Length); Text = text; }
        else if (c is not null) { Heard++; if (!sheet.Settled) Between++; Text = sheet.Heard(c, Text); }
        if (!sheet.Agrees) throw new Exception($"the two texts part after {said.ToJsonString()}");
        if (said["rows"] is { } r) Rows += r["rows"]!.AsArray().Count - r["removed"]!.GetValue<int>();
        if (said["state"] is { } s) State = s.DeepClone();
        service.Answered(said);
        Look();
        while (next.Count > 0 && !sheet.Waiting) next.Dequeue()();
    }
}
