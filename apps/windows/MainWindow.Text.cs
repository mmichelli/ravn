// Between the text on screen and the core: how the two are kept the same is told in Sheet.cs.
using System.Text.Json.Nodes;

namespace Ravn;

public sealed partial class MainWindow
{
    private Service? service;
    private readonly Sheet sheet = new();
    private JsonNode? state;
    private readonly HashSet<int> edits = new();     // edits within a line, on their way
    private int waited;                              // the request the sheet waits for
    private readonly Queue<Action> next = new();     // what is to be asked when that has been answered
    private (int, int) selected;                     // what was selected when the waiting began
    /// An input method is in the middle of a word: nothing is read from the box, and nothing put in it, until the word is there.
    private bool composing;
    private readonly List<JsonNode> held = new();
    private bool IsOpen => state is not null;

    private static string Exe => Environment.GetEnvironmentVariable("RAVN_SERVICE") ?? Path.Combine(AppContext.BaseDirectory, "ravn-service.exe");

    /// Start a core, and say who asks.
    private bool Start(Action<JsonNode> hello)
    {
        try
        {
            Service? mine = null;
            // What one that has stopped still says is not for the one after it.
            void Mine(Action what) => DispatcherQueue.TryEnqueue(() => { if (mine is null || mine == service) try { what(); } catch (Exception e) { App.Note(e); } });
            service = mine = new Service(Exe, Mine, Take, Gone);
        }
        catch (Exception e) { App.Note(e); service = null; return false; }
        var with = new JsonObject { ["data_dir"] = App.Data, ["system"] = System.Globalization.CultureInfo.CurrentUICulture.Name };
        foreach (var (name, variable) in new[] { ("engine", "RAVN_ENGINE"), ("models", "RAVN_MODELS") }) if (Environment.GetEnvironmentVariable(variable) is { } set) with[name] = set;
        service.Ask("hello", with, hello);
        return true;
    }

    /// Something the core says.  Everything is done in the order it is said.
    private void Take(JsonNode said)
    {
        if (composing) { held.Add(said); return; }
        if (said["event"]?.GetValue<string>() == "waves") { HearWaves(said); return; }
        var id = said["id"]?.GetValue<int>() ?? 0;
        var change = said["change"] is { } c ? Edit.Of(c) : null;
        if (said["rows"] is { } r)
        {
            pane.Rows.RemoveRange(r["from"]!.GetValue<int>(), r["removed"]!.GetValue<int>());
            pane.Rows.InsertRange(r["from"]!.GetValue<int>(), r["rows"]!.AsArray().Select(ARow));
            // What is said, and where, may be another now.
            showSaid = cueStale = true;
        }
        if (said["opened"] is { } opened) Begin(opened["text"]!.GetValue<string>(), opened["cursor"]!.GetValue<int>());
        if (edits.Remove(id))
        {
            sheet.Done(change);
        }
        else if (id != 0 && id == waited) { waited = 0; Answered(change); }
        else if (change is not null)
        {
            var (now, ends) = (ReadBox(), pane.Ends);
            var (text, did) = sheet.Heard(change, now);
            pane.Show(now, text, did.Kept(ends));
            pane.Moved(did);
        }
        if (!sheet.Agrees) { sheet.Wait(-1); Answered(null); }
        if (said["rows"] is not null || change is not null) pane.Draw();
        if (said["state"] is { } s) { state = s.DeepClone(); ShowState(); }
        if (said["toast"]?.GetValue<string>() is { } toast) Toast(toast);
        if (said["ok"]?.GetValue<bool>() == false && said["error"]?.GetValue<string>() is { } why && id != closingId) Toast(why);
        service?.Answered(said);
        if (said["download"]?["size"]?.GetValue<string>() is { } size) _ = AskDownload(size);
        Look();
        while (next.Count > 0 && !sheet.Waiting) next.Dequeue()();
        if (sheet.Settled) pane.Settled();
    }

    private void Begin(string text, int cursor)
    {
        if (pane.IsEmpty) { sheet.Open(text, cursor); return; }
        // A core that was started again has the file as it was last saved: tell it what it has not, as if that had just been typed.
        var (now, ends) = (ReadBox(), pane.Ends);
        if (sheet.Regained(text, now, pane.Caret) is { } edit) (selected, waited) = (pane.Ends, Ask("edit", new JsonObject { ["at"] = edit.At, ["removed"] = edit.Removed, ["text"] = edit.Text }));
        else pane.Show(now, sheet.Shown, ends);
    }

    private static Row ARow(JsonNode? r) => new(r!["name"]!.GetValue<string>(), r["who"]?.GetValue<int>(), r["time"]!.GetValue<string>(), r["start"]!.GetValue<double>(), r["checked"]!.GetValue<bool>(),
        r["doubts"]!.AsArray().Select(d => (d![0]!.GetValue<int>(), d[1]!.GetValue<int>())).ToArray(),
        r["looks"]!.AsArray().Select(l => new Look(l![0]!.GetValue<int>(), l[1]!.GetValue<int>(), l[2]!.GetValue<string>())).ToArray(), r["spot"]!.GetValue<int>());

    /// What is in the box now, also what has not been sent yet.
    private string ReadBox()
    {
        var now = pane.Read();
        pane.Has(now);
        return now;
    }

    private void Answered(Edit? change)
    {
        var (now, was) = (ReadBox(), pane.Ends);
        var (text, ends, goes) = sheet.Answered(change, now, was, selected);
        var stands = was == ends && now == text;
        pane.Show(now, text, ends);
        if (goes && !stands) pane.Reveal(ends.Active);
    }

    /// Send what has been typed since the box was last looked at.
    private void Look()
    {
        if (!IsOpen || composing) return;
        var now = ReadBox();
        if (sheet.Typed(now, pane.Caret, pane.Over) is not { } edit) return;
        pane.Over = null;
        pane.Moved(edit);
        StopFollowing();
        // The places of the words are others now.
        pane.Say(null, false);
        showSaid = cueStale = true;
        pane.KeepClear();
        var id = Ask("edit", new JsonObject { ["at"] = edit.At, ["removed"] = edit.Removed, ["text"] = edit.Text });
        if (sheet.Waiting) (selected, waited) = (pane.Ends, id); else edits.Add(id);
        if (finding.Visibility == Microsoft.UI.Xaml.Visibility.Visible) FindSoon();
    }

    private int Ask(string cmd, JsonObject? with = null, Action<JsonNode>? then = null) => service?.Ask(cmd, with, then) ?? 0;

    /// Ask about places in the text, once the core has the text they are in.  `with` is called then.
    private void At(string cmd, Func<JsonObject> with, Action<JsonNode>? then = null)
    {
        Look();
        if (sheet.Waiting) next.Enqueue(() => At(cmd, with, then)); else Ask(cmd, with(), then);
    }

    /// Ask for something that may change any part of the text.
    private void Change(string cmd, Func<JsonObject>? with = null, Action<JsonNode>? then = null)
    {
        Look();
        if (sheet.Waiting) { next.Enqueue(() => Change(cmd, with, then)); return; }
        sheet.Wait(pane.Caret);
        selected = pane.Ends;
        waited = Ask(cmd, with?.Invoke(), then);
    }

    /// What was selected before an input method began, and that when letters are commands.
    private (int Anchor, int Active)? before, refused;
    private void Composing(bool now)
    {
        composing = now;
        if (now) { refused = hands.Block ? before ?? pane.Ends : null; return; }
        if (refused is { } ends)
        {
            // An input method knows nothing of Vim.  Nothing it wrote stays, and nothing it wrote over is gone.
            pane.Show(ReadBox(), sheet.Shown, ends);
            refused = null;
        }
        before = null;
        Look();
        while (held.Count > 0 && !composing) { var first = held[0]; held.RemoveAt(0); Take(first); }
    }

    private DateTime stopped;
    /// The core has stopped by itself.  What it had not saved is still on screen: a new one opens the file, and is
    /// told of the difference as if it had just been typed.
    private void Gone()
    {
        service?.Close();
        var path = state?["path"]?.GetValue<string>();
        var again = DateTime.UtcNow - stopped > TimeSpan.FromSeconds(20);
        stopped = DateTime.UtcNow;
        void Lost() { service = null; Banner(T("Part of Ravn has stopped, so nothing more is saved. Copy what you typed last to another program, then open Ravn again."), null); }
        if (!again) { Lost(); return; }
        hands.Reset();
        if (!Start(_ => { ReadKeys(); if (path is not null) Ask("open", new JsonObject { ["path"] = path }, said => { if (said["opened"] is null) Lost(); }); })) { Lost(); return; }
        edits.Clear(); held.Clear(); pane.Rows.Clear();
        (waited, closingId, asked, lookingFor) = (0, 0, false, false);
        if (!waves.Done) outlined = null;
        // Until the file is open again nothing is sent, and what is asked for waits.
        sheet.Wait(-1);
    }
}
