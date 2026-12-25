// What the text box shows, and what the core holds.
//
// Typing never waits: the box takes the letters itself, and what changed is sent afterwards.  Three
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
//
// Lines end in "\n" here, as in the core; in the box it is "\r", which is as long.
namespace Ravn;

/// At a place, take so many characters away and put this there.
public sealed record Edit(int At, int Removed, string Text, int? Cursor = null)
{
    public string On(string text) => string.Concat(text.AsSpan(0, At), Text, text.AsSpan(At + Removed));
    /// Where a place in the text is afterwards.
    public int Moved(int place) => place <= At ? place : place >= At + Removed ? place + Text.Length - Removed : At + Text.Length;
}

public sealed class Sheet
{
    /// What the box showed when it was last looked at.
    public string Shown { get; private set; } = "";
    /// An answer has to come before anything else can be sent.
    public bool Waiting { get; private set; }
    private string theirs = "";
    private int under, cursorThen;   // edits on their way; the cursor when the waiting began

    public void Open(string text) { Shown = theirs = text; under = 0; Waiting = false; }

    /// Everything sent has been answered: lines here are the lines the core has said something about.
    public bool Settled => under == 0 && !Waiting;
    /// Then the two texts are the same.  If they ever are not, the core's is the one that is saved: `Wait`, and
    /// `Answered` with nothing, put it on screen.
    public bool Agrees => !Settled || Shown == theirs;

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

    /// The box shows this now: what to send, if anything can be.
    public Edit? Typed(string now, int cursor)
    {
        if (Waiting || Difference(Shown, now, cursor) is not { } edit) return null;
        if (edit.Text.Contains('\n') || Shown.AsSpan(edit.At, edit.Removed).Contains('\n')) Wait(cursor); else under++;
        Shown = now;
        return edit;
    }

    /// Something is asked that may change the text anywhere.
    public void Wait(int cursor) => (Waiting, cursorThen) = (true, cursor);

    /// The answer to an edit within a line, which is on screen already.
    public void Done(Edit? change) { under--; Take(change); }

    /// The answer waited for.  `now` and `cursor` are the box's; what it is to show comes back, and where
    /// the cursor belongs, or null when it is to stay by the words it is at.
    public (string Text, int? Cursor) Answered(Edit? change, string now, int cursor)
    {
        var typed = Difference(Shown, now, cursor);
        Take(change);
        var moves = Difference(Shown, theirs, theirs.Length) ?? new Edit(0, 0, "");
        (Shown, Waiting) = (theirs, false);
        if (typed is null) return (theirs, cursor == cursorThen ? change?.Cursor : null);
        int at, end;
        if (change?.Cursor is { } place && typed.At <= cursorThen && cursorThen <= typed.At + typed.Removed)
            (at, end) = (place + typed.At - cursorThen, place + typed.At - cursorThen + typed.Removed);
        else (at, end) = (moves.Moved(typed.At), moves.Moved(typed.At + typed.Removed));
        (at, end) = (Whole(at), Whole(end));
        return (new Edit(at, Math.Max(0, end - at), typed.Text).On(theirs), at + Math.Clamp(cursor - typed.At, 0, typed.Text.Length));
    }

    /// Something unasked, at the end: what the box is to show.
    public string Heard(Edit change, string now)
    {
        var tail = theirs.Length - change.At - change.Removed;
        string In(string text) => new Edit(Math.Max(0, text.Length - tail - change.Removed), Math.Min(change.Removed, text.Length), change.Text).On(text);
        Take(change);
        Shown = In(Shown);
        return In(now);
    }

    private void Take(Edit? change) { if (change is not null) theirs = change.On(theirs); }
    private int Whole(int place) { place = Math.Clamp(place, 0, theirs.Length); return place > 0 && place < theirs.Length && char.IsLowSurrogate(theirs[place]) ? place - 1 : place; }
}
