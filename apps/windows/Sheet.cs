// What the text box shows, and what the core holds.
//
// The box holds only a part of the text: the lines in sight, and some screens of lines to both sides (Around).
// What a text box does with its text takes longer the more there is of it, and ten hours of speech is 750 000 letters.
// Places are counted in the whole text wherever nothing else is said; `From` is where the part begins.
//
// Typing never waits: the box takes the letters itself, and what changed is sent afterwards.  Four
// things keep the two texts the same:
//
// 1. An edit within a line is exact: the core does just that, so many may be on their way at once.
// 2. An edit that makes or takes away a line break may come out a little different (a space goes or
//    comes where two turns meet), and undo, redo and replace can change any part of the text.  While
//    one of these is on its way nothing more is sent, since places would be counted in a text the core
//    no longer has.  Typing goes on in the box; when the answer comes, what was typed meanwhile is taken
//    off, the answer put in, and the typing put back where the cursor now belongs, and only then sent.
// 3. What the engine hears comes unasked, but only at the end of the text.  Every edit under way is
//    before it, so its place is counted from the end, and theirs still hold.
// 4. The box is given another part only when nothing is on its way.
//
// Lines end in "\n" here, as in the core; in the box it is "\r", which is as long.
using System.Text.Json.Nodes;

namespace Ravn;

/// At a place, take so many characters away and put this there.
public sealed record Edit(int At, int Removed, string Text, int? Cursor = null)
{
    /// As the core says it.
    public static Edit Of(JsonNode said) => new(said["at"]!.GetValue<int>(), said["removed"]!.GetValue<int>(), said["text"]!.GetValue<string>(), said["cursor"]?.GetValue<int>());
    public string On(string text) => string.Concat(text.AsSpan(0, At), Text, text.AsSpan(At + Removed));
    /// Where a place in the text is afterwards.
    public int Moved(int place) => place <= At ? place : place >= At + Removed ? place + Text.Length - Removed : At + Text.Length;
    /// Where something selected is afterwards: the same letters, and nothing that was put in beside them.
    public (int From, int To) Kept(int from, int to)
    {
        if (from >= to) return (Moved(from), Moved(from));
        var after = Text.Length - Removed;
        // The first letter that is left, and the last.
        var a = from < At ? from : Math.Max(from + after, At + Text.Length);
        var z = to < At + Removed ? Math.Min(to, At) : to + after;
        if (to <= At) z = to;
        return (a, Math.Max(a, z));
    }
    /// The same for a selection that may have been made backwards.
    public (int Anchor, int Active) Kept((int Anchor, int Active) ends)
    {
        if (ends.Anchor <= ends.Active) return Kept(ends.Anchor, ends.Active);
        var (a, z) = Kept(ends.Active, ends.Anchor);
        return (z, a);
    }
}

public sealed class Sheet
{
    /// The whole text, as the core had it when it last said something.
    public Book Whole { get; private set; } = new("");
    /// Where in it the part in the box begins: the place, and the line.
    public int From { get; private set; }
    public int First { get; private set; }
    /// What the box showed when it was last looked at.
    public string Shown { get; private set; } = "";
    /// How many times the part has been chosen: another number, another part.
    public int Choice { get; private set; }
    /// The core has added so much at the end that the part should be chosen anew.
    public bool TooLong => theirs.Length > Most && Lines(theirs) > 121;
    private const int Most = 60000;
    private static int Lines(string text) => text.AsSpan().Count('\n') + 1;
    /// Whether there is more of the text after the part.
    public bool MoreAfter => From + theirs.Length < Whole.Length;
    /// An answer has to come before anything else can be sent.
    public bool Waiting { get; private set; }
    private string theirs = "";      // the part, as the core has it
    private int under, cursorThen;   // edits on their way; the cursor when the waiting began
    private bool astray;             // the core changed the text across the edge of the part

    /// How much longer the text is on screen than the core has said: what is on its way.
    public int Ahead => Shown.Length - theirs.Length;

    public void Open(string text, int at) { Whole = new(text); (under, Waiting) = (0, false); Choose(Whole.Line(at)); }

    /// The core has been started again, and has the file as it was last saved.  `now` is in the box: what the core has to be told
    /// to have all that was on screen, or null when it has it.
    public Edit? Regained(string saved, string now, int cursor)
    {
        var (mine, at) = (Whole.Text(0, From) + now + Whole.Text(From + theirs.Length, Whole.Length), From + cursor);
        Open(saved, Math.Min(at, saved.Length));
        if (Difference(saved, mine, at) is not { } edit) return null;
        Shown = now;
        Wait(cursor);
        return edit;
    }

    /// Everything sent has been answered: lines here are the lines the core has said something about.
    public bool Settled => under == 0 && !Waiting;
    /// Then the two texts are the same.  If they ever are not, the core's is the one that is saved: `Wait`, and
    /// `Answered` with nothing, put it on screen.
    public bool Agrees => !Settled || (!astray && Shown == theirs);

    /// Which lines the box is to hold around one: at least 60 to each side, which are more than a screen of the shortest, and
    /// more of them when they are short.
    private (int First, int Last) Part(int line)
    {
        int Reach(int by)
        {
            var (i, letters) = (line, 0);
            for (var n = 0; n < 150 && (n < 60 || letters < 6000) && i + by >= 0 && i + by < Whole.Lines; n++) { i += by; letters += Whole.End(i) - Whole.Start(i); }
            return i;
        }
        return (Reach(-1), Reach(1));
    }
    private void Choose(int line)
    {
        var (first, last) = Part(Math.Clamp(line, 0, Whole.Lines - 1));
        (First, From, astray) = (first, Whole.Start(first), false);
        Choice++;
        Shown = theirs = Whole.Text(From, Whole.End(last));
    }

    /// Have the part around a line.  False: it is so already, or something is on its way.
    public bool Around(int line)
    {
        if (!Settled) return false;
        var (first, last) = Part(line);
        if (Whole.Start(first) == From && Whole.End(last) == From + theirs.Length) return false;
        Choose(line);
        return true;
    }

    /// The one place where two texts differ.  With "aa" where there was "a", which of them is new?  The one
    /// before the cursor: a line break belongs to the turn it was typed in, not to the next.
    public static Edit? Difference(string was, string now, int cursor)
    {
        if (was == now) return null;
        var most = Math.Min(was.Length, now.Length);
        var tail = 0;
        for (var end = Math.Min(most, now.Length - Math.Clamp(cursor, 0, now.Length)); tail < end && was[^(tail + 1)] == now[^(tail + 1)];) tail++;
        var head = was.AsSpan(0, most - tail).CommonPrefixLength(now.AsSpan(0, most - tail));
        // Never between the two halves of one character.
        if (tail > 0 && char.IsLowSurrogate(now[^tail])) tail--;
        if (head > 0 && char.IsHighSurrogate(now[head - 1])) head--;
        return new Edit(head, was.Length - head - tail, now[head..^tail]);
    }

    /// The same where nobody's cursor tells: no more than what is another.
    public static Edit? Difference(string was, string now) => Difference(was, now, was.AsSpan().CommonPrefixLength(now));

    /// What was typed.  With the cursor right behind it that says which of two alike is new; when it has been put somewhere else, it
    /// would only have what lies between counted in.
    private static Edit? Least(string was, string now, int cursor) =>
        Difference(was, now, cursor) is not { } by || Difference(was, now) is not { } least ? null : by.Text.Length > least.Text.Length ? least : by;

    /// The box shows this now, with its cursor there: what to send, if anything can be.  `selected` is what was selected
    /// when it was typed, if that went on outside the part: then all of it is what was typed over.
    public Edit? Typed(string now, int cursor, (int From, int To)? selected = null)
    {
        if (Waiting || Least(Shown, now, cursor) is not { } edit) return null;
        if (selected is { } all)
        {
            var (a, rest) = (Math.Clamp(all.From - From, 0, Shown.Length), Shown.Length - Math.Clamp(all.To - From, 0, Shown.Length));
            if (now.Length >= a + rest && now.AsSpan(0, a).SequenceEqual(Shown.AsSpan(0, a)) && now.AsSpan(now.Length - rest).SequenceEqual(Shown.AsSpan(Shown.Length - rest)))
            {
                Wait(cursor);
                Shown = now;
                return new Edit(all.From, all.To - all.From, now[a..^rest]);
            }
        }
        if (edit.Text.Contains('\n') || Shown.AsSpan(edit.At, edit.Removed).Contains('\n')) Wait(cursor); else under++;
        Shown = now;
        return edit with { At = From + edit.At };
    }

    /// Something is asked that may change the text anywhere.  `cursor` is the box's.
    public void Wait(int cursor) => (Waiting, cursorThen) = (true, cursor);

    /// The answer to an edit within a line, which is on screen already.
    public void Done(Edit? change) { under--; if (!Take(change)) astray = true; }

    /// Where what is selected on screen will be when the answer has been put in; to be asked before `Take`.  What was sent is on
    /// screen already, so if the answer is to that, only what the core did otherwise moves anything.
    private (int Anchor, int Active) Kept(Edit? change, (int Anchor, int Active) ends)
    {
        change = Whole.Least(change ?? new Edit(From, 0, ""));
        if (Shown == theirs) return change.Kept(ends);
        var (at, was, will) = (From, Shown, "");
        if (Inside(change)) will = (change with { At = change.At - From }).On(theirs);
        // Typed over what goes on outside the part.
        else (at, was, will) = (0, string.Concat(Whole.Text(0, From), Shown, Whole.Text(From + theirs.Length, Whole.Length)), change.On(Whole.Text(0, Whole.Length)));
        return Difference(was, will) is { } otherwise ? (otherwise with { At = at + otherwise.At }).Kept(ends) : ends;
    }

    /// The answer waited for.  `now` is in the box, and `ends` is what is selected on screen, in the whole text; `then` is what was
    /// selected when the waiting began.  What the box is to show comes back, what is to be selected, and whether that is where the core
    /// puts the cursor.  When the user has selected something else meanwhile, those letters stay selected.
    public (string Text, (int Anchor, int Active) Ends, bool Goes) Answered(Edit? change, string now, (int Anchor, int Active) ends, (int, int) then)
    {
        var cursor = Math.Clamp(Math.Max(ends.Anchor, ends.Active) - From, 0, now.Length);
        var (typed, was) = (Least(Shown, now, cursor), From);
        var here = From + (typed?.At + typed?.Text.Length ?? 0);
        var stays = typed is null ? ends == then : ends == (here, here);
        if (typed is not null)
        {
            cursor = typed.At + typed.Text.Length;
            // As if it had not been typed yet.
            ends = new Edit(From + typed.At, typed.Text.Length, Shown.Substring(typed.At, typed.Removed)).Kept(ends);
        }
        ends = Kept(change, ends);
        change = change is null ? null : Whole.Least(change);
        var whole = Take(change) && !astray;
        // Within the part, by what is on screen; anywhere else by what the core says it did.
        var moves = whole ? Difference(Shown, theirs) : null;
        int Moved(int at) => whole ? From + (moves?.Moved(at) ?? at) : change?.Moved(was + at) ?? was + at;
        Waiting = false;

        int? to = null;
        if (typed is not null) to = change?.Cursor + cursor - cursorThen;
        else if (stays) to = change?.Cursor;
        var (at, end) = (0, 0);
        if (typed is not null)
        {
            if (change?.Cursor is { } place && typed.At <= cursorThen && cursorThen <= typed.At + typed.Removed) (at, end) = (place + typed.At - cursorThen, place + typed.At - cursorThen + typed.Removed);
            else { (at, end) = (Moved(typed.At), Moved(typed.At + typed.Removed)); to = at; }
        }
        var goes = to ?? Moved(cursor);
        if (!whole || goes < From || goes > From + theirs.Length || at < From && typed is not null || TooLong) Choose(Whole.Line(Math.Clamp(goes, 0, Whole.Length)));
        Shown = theirs;
        if (typed is null) return (theirs, to is { } there ? (there, there) : ends, to is not null);
        (at, end) = (OfWhole(at - From), OfWhole(end - From));
        var again = new Edit(at, Math.Max(0, end - at), typed.Text);
        here = From + at + typed.Text.Length;
        return (again.On(theirs), stays ? (here, here) : (again with { At = From + at }).Kept(ends), stays);
    }

    /// Something unasked, at the end or changing no letter: what the box is to show, and what was done, with the place
    /// counted in the text on screen.
    public (string Text, Edit Change) Heard(Edit change, string now)
    {
        change = Whole.Least(change);
        // In the text as it was looked at last, and as it is now.
        int Seen(string text) => change.At + text.Length - theirs.Length;
        var (length, from, inside) = (theirs.Length, From, Inside(change));
        var seen = change with { At = change.At >= From ? Seen(now) : change.At };
        string In(string text) { var at = Math.Clamp(text.Length - length + change.At - from, 0, text.Length); return new Edit(at, Math.Min(change.Removed, text.Length - at), change.Text).On(text); }
        var (shown, will) = inside ? (In(Shown), In(now)) : (Shown, now);
        if (!Take(change)) astray = true;
        Shown = shown;
        return (will, seen);
    }

    private bool Inside(Edit change) => change.At >= From && change.At + change.Removed <= From + theirs.Length;

    /// The core has done this.  False: across the edge of the part, which has to be chosen anew.
    private bool Take(Edit? change)
    {
        if (change is null || (change.Removed == 0 && change.Text.Length == 0)) return true;
        change = Whole.Least(change);
        var (inside, after, before) = (Inside(change), change.At > From + theirs.Length, change.At + change.Removed < From);
        var lines = Whole.Lines;
        Whole.Do(change);
        if (inside) theirs = (change with { At = change.At - From }).On(theirs);
        else if (before) (From, First) = (From + change.Text.Length - change.Removed, First + Whole.Lines - lines);
        return inside || after || before;
    }
    private int OfWhole(int place) { place = Math.Clamp(place, 0, theirs.Length); return place > 0 && place < theirs.Length && char.IsLowSurrogate(theirs[place]) ? place - 1 : place; }
}

/// What is selected, in the whole text.  The box can select only in the part it holds, so what goes on outside is kept here.
public sealed class Selected
{
    private (int Anchor, int Active)? all;   // null: it is all in the box
    private (int, int, bool) put;            // what the box was told to select of it

    /// Select from `anchor` to `active`, the end that moves with Shift.  Back comes what the box is to select, in its own places.
    public (int A, int Z, bool StartActive) Set(int anchor, int active, int from, int length)
    {
        int In(int at) => Math.Clamp(at - from, 0, length);
        put = (In(Math.Min(anchor, active)), In(Math.Max(anchor, active)), active < anchor);
        all = In(anchor) + from == anchor && In(active) + from == active ? null : (anchor, active);
        return put;
    }

    /// What is selected when the box says so.  An end that was cut off at the edge of the part, and is there still, is where it was.
    public (int Anchor, int Active) Read(int a, int z, bool startActive, int from, int length)
    {
        if (all is { } far)
        {
            // A selection that is nothing has no active end.
            if ((a, z) == (put.Item1, put.Item2)) return far;
            if (a < z && a == 0 && far.Anchor < from) return (far.Anchor, from + z);
            if (a < z && z == length && far.Anchor > from + length) return (far.Anchor, from + a);
            all = null;
        }
        return startActive ? (from + z, from + a) : (from + a, from + z);
    }
}
