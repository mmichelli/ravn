// Editing with the keys of VS Code, Vim or Emacs.  The core decides what a key means (crates/core/src/hands.rs), and the window does it.
//
// The answer comes a moment after the key, and what the next key means may depend on it: "d" and then "w", or "i" and then what is
// typed.  So the keys that come before the answer are held, and taken in order when all of it has been done.
using System.Text.Json.Nodes;

namespace Ravn;

/// A key that was pressed.  `Names` are for the keymap, `Vim` is what it is to Vim, `Word` is "enter", "left" and so on, or "" for one
/// that types, and `Typed` the letter it writes.  `Dead`: an accent, and the letter it goes on comes after it.
public sealed record Stroke(int Code, IReadOnlyList<string> Names, string Vim, string Word, string Typed, bool Ctrl = false, bool Shift = false, bool Alt = false, bool Dead = false)
{
    /// Neither the core nor the text has those with Alt or the F keys, and Windows is to get the ones it knows, as Alt+F4.
    public bool Theirs => !Alt && (Typed.Length > 0 || Ctrl || Word is "escape" or "enter" or "backspace" or "delete" or "left" or "right" or "up" or "down" or "home" or "end" or "pageup" or "pagedown");
}

/// What the window does.  A place is one in the whole text, and may be outside the part in the box.
public interface IHanded
{
    bool InText { get; }
    /// The first of two keys was pressed, and the next one is the keymap's.
    bool HalfPressed { get; }
    /// What is selected, from the end that stays to the cursor.  Setting it brings the cursor in sight.
    (int Anchor, int Active) Picked { get; set; }
    /// The keys have the cursor here instead.  That is no step, so up and down go on in the column they were in.
    void Stand(int at);
    /// The core has something on its way that may change what is around the cursor; `WhenTold` is called when it has come.
    bool Behind { get; }
    void WhenTold(Action then);
    /// The cursor is outside the part in the box, which cannot be given another before the core has answered.
    bool Away { get; }
    /// Ask when the core has all of the text; `with` is called then.  Nothing else is sent before the answer.
    void AskHands(string cmd, Func<JsonObject> with, Action<JsonNode> then);
    void Put(Edit change);
    void PutOnClipboard(string text);
    /// What is on the clipboard, or true when it is still what `PutOnClipboard` put there.
    void Clipboard(Action<string, bool> then);
    void GoRows(int rows, bool select, bool stay);
    void GoHalves(int halves, bool select, bool stay);
    void Middle();
    /// As a whole word.
    void Find(string text, bool on, Action done);
    /// One of the app's own actions.
    void Run(string id, Action done);
    /// The core leaves the key to the window.  `held`: the box did not get it, so all that it does has to be done here.  True: it was for the window.
    bool Key(Stroke key, bool held);
    void ShowBlock();
}

public sealed class Hands
{
    private readonly IHanded window;
    private readonly Queue<Stroke> held = new();
    private bool busy;
    private int round;    // answers from before a new beginning are not for this one
    private (int, int)? stood;
    private int? mark;    // where Emacs' mark is

    public Hands(IHanded window) => this.window = window;

    /// Whose keys: "vscode", "vim" or "emacs".
    public string Chosen { get; private set; } = "vscode";
    /// Letters are commands, which a block for a cursor shows.
    public bool Block { get; private set; }
    /// Half of a command of Vim's has been pressed; and Emacs' mark is set, and what moves the cursor selects from it.
    private bool waits, marked;
    public bool Idle => !busy && held.Count == 0;

    public void Choose(string keys, bool block) { (Chosen, Block, waits, marked) = (keys, block, false, false); window.ShowBlock(); }
    /// The core has stopped: what was asked for does not come.
    public void Reset() { round++; busy = false; held.Clear(); (waits, marked, stood, mark) = (false, false, null, null); }

    /// True: the box is not to have it.
    public bool Press(Stroke key)
    {
        if (Idle) return Do(key, false);
        held.Enqueue(key);
        Next();
        return true;
    }

    /// Something begins that writes a letter when it is done, as an accent does, or an input method.  The box writes it, so in Emacs with
    /// the mark set what is selected is let go of first: it is not to be replaced.
    public void Begins()
    {
        if (marked && window.Picked is var (anchor, active) && anchor == mark && anchor != active) window.Picked = (active, active);
        marked = false;
    }

    private bool Do(Stroke key, bool wasHeld)
    {
        if (key.Dead && window.InText && !window.HalfPressed)
        {
            // These are Vim's by themselves, and the others are nothing to it.
            if (Block && key.Typed is not ("^" or "~" or "`")) return true;
            if (!Block)
            {
                if (!wasHeld) Begins();
                return window.Key(key, wasHeld);
            }
        }
        // Letters go where the cursor will be (Sheet.cs), and need not wait.  Where Left or Backspace goes is not known yet, nor whether
        // what is selected still will be.
        if (key.Theirs && window.InText && (key.Typed.Length == 0 || window.Picked is var (a, z) && a != z) && window.Behind)
        {
            busy = true;
            var mine = round;
            window.WhenTold(() => { if (mine != round) return; busy = false; Do(key, true); Next(); });
            return true;
        }
        // The box would let it go.  This is answered after all that is on its way.
        if (key.Theirs && window.InText && window.Away)
        {
            Ask("rest", new JsonObject(), said => { Stand(said); busy = false; Do(key, true); Next(); });
            return true;
        }
        var asks = Chosen == "vim" ? Block || waits || key.Ctrl || key.Word == "escape" : marked;
        if (!asks || !key.Theirs || !window.InText || window.HalfPressed) return window.Key(key, wasHeld);
        Ask("press", new JsonObject { ["key"] = key.Vim, ["typed"] = key.Typed }, said =>
        {
            if (said["taken"]?.GetValue<bool>() == true) { Perform(said, Free); return; }
            busy = false;
            window.Key(key, true);
            Next();
        });
        return true;
    }

    /// A command that is only for the text.
    public void Run(string id) => Ask("run", new JsonObject { ["text"] = id }, said => Perform(said, Free));

    /// Something that takes a while, and changes who the next keys are for.
    public void Hold(Action<Action> what)
    {
        busy = true;
        var mine = round;
        what(() => { if (mine == round) Free(); });
    }

    /// Back to where one was before a jump, or forward again.
    public void Go(bool on, Action then) => Ask("go", new JsonObject { ["on"] = on }, said => { Stand(said); then(); }, holds: false);

    /// The pointer, or the box itself, has selected something else, and it has come to rest.
    public void Rested()
    {
        if (!Idle || stood == window.Picked) return;
        if (Block) Rest(Free); else Rest(() => { });
    }

    private void Free() { busy = false; Next(); }
    private void Next() { while (!busy && held.TryDequeue(out var key)) Do(key, true); }

    private void Ask(string cmd, JsonObject with, Action<JsonNode> then, bool holds = true)
    {
        busy |= holds;
        var mine = round;
        window.AskHands(cmd, () => { (with["from"], with["to"]) = window.Picked; return with; }, said =>
        {
            if (mine != round) return;
            // Whatever goes wrong, the keyboard is not to stay held.
            try { Hear(said); then(said); } catch (Exception) { Reset(); throw; }
        });
    }
    private void Hear(JsonNode said)
    {
        if (said["block"] is null) return;
        (Block, waits, marked) = (said["block"]!.GetValue<bool>(), said["waits"]!.GetValue<bool>(), said["mark"]!.GetValue<bool>());
        window.ShowBlock();
    }

    private void Perform(JsonNode said, Action done)
    {
        var all = said["do"] as JsonArray ?? new JsonArray();
        if (all.Count == 0) { done(); return; }
        Perform(all, 0, () => { mark = marked ? window.Picked.Anchor : null; Rest(done); });
    }
    private void Perform(JsonArray all, int from, Action done)
    {
        for (var i = from; i < all.Count; i++)
        {
            var (what, rest) = (all[i]!.AsArray(), i + 1);
            int Number(int n) => what[n]!.GetValue<int>();
            bool Yes(int n) => what[n]!.GetValue<bool>();
            string Text(int n) => what[n]!.GetValue<string>();
            // Those that take a while go on with the rest when they are done.
            void Then() { var mine = round; Perform(all, rest, () => { if (mine == round) done(); }); }
            switch (Text(0))
            {
                case "select": window.Picked = (Number(1), Number(2)); break;
                case "change": window.Put(Edit.Of(what[1]!)); break;
                case "copy": window.PutOnClipboard(Text(1)); break;
                case "rows": window.GoRows(Number(1), Yes(2), Block); break;
                case "halves": window.GoHalves(Number(1), Yes(2), Block); break;
                case "middle": window.Middle(); break;
                case "find": window.Find(Text(1), Yes(2), Then); return;
                case "run": window.Run(Text(1), Then); return;
                case "paste":
                    var (on, count) = (Yes(1), Number(2));
                    window.Clipboard((text, kept) => Ask("paste", new JsonObject { ["text"] = text, ["kept"] = kept, ["on"] = on, ["count"] = count }, said => Perform(said["do"] as JsonArray ?? new JsonArray(), 0, Then)));
                    return;
            }
        }
        done();
    }

    /// All of it is done: the cursor goes where these keys have it.  Only Vim moves it, and only where letters are commands; else what
    /// is typed next need not wait.
    private void Rest(Action done)
    {
        var holds = Block;
        stood = window.Picked;
        Ask("rest", new JsonObject(), said => { if (!holds) return; Stand(said); done(); }, holds);
        if (!holds) done();
    }
    private void Stand(JsonNode said)
    {
        if (said["cursor"]?.GetValue<int>() is { } at) window.Stand(at);
        stood = window.Picked;
    }
}

/// Up and down by the rows on the screen, also from one turn to the next.
public static class Steps
{
    /// Where one comes from a place when going so many rows down, or up, at a distance from the left.  `part` says which part of the text
    /// is in the box, and has it be one around a place if it can; `foot` is where a letter in it stands.  Beyond the first row and the
    /// last are the ends of the text, unless one is to stay.
    public static int Go(int at, int rows, double x, bool stay, int all, Func<int, (int From, int Length)> part, Func<int, (double X, double Y)> foot)
    {
        for (var n = Math.Abs(rows); n > 0; n--)
        {
            var (from, length) = part(at);
            var last = from + length;
            if (at < from || at > last) return at;
            var y = foot(at).Y;
            int start, end;
            if (rows > 0)
            {
                start = First(at, last, i => foot(i).Y > y + 2);
                if (start > last) return stay || last < all ? at : all;
                var row = foot(start).Y;
                end = First(start, last, i => foot(i).Y > row + 2) - 1;
            }
            else
            {
                end = First(from, at, i => foot(i).Y >= y - 2) - 1;
                if (end < from) return stay || from > 0 ? at : 0;
                var row = foot(end).Y;
                start = First(from, end, i => foot(i).Y >= row - 2);
            }
            at = First(start, end, i => foot(i).X >= x);
            if (at > end || (at > start && x - foot(at - 1).X < foot(at).X - x)) at--;
        }
        return at;
    }

    /// The first one from low to high of which it is true; it is for all after it.  One past the last when there is none.
    private static int First(int low, int high, Func<int, bool> so)
    {
        high++;
        while (low < high) { var middle = (low + high) / 2; if (so(middle)) high = middle; else low = middle + 1; }
        return low;
    }
}
