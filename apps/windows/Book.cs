// The whole transcript as the core has it, line by line.  Ten hours are 7000 lines and 750 000 letters: a change makes
// anew the lines it touches, and counts on where the others begin.  Only a part of it is in the text box (Sheet.cs).
namespace Ravn;

public sealed class Book
{
    private readonly List<string> lines = new() { "" };
    private readonly List<int> starts = new() { 0 };

    public Book(string text) { lines.Clear(); lines.AddRange(text.Split('\n')); Count(0); }

    public int Lines => lines.Count;
    public int Length => starts[^1] + lines[^1].Length;
    public int Start(int line) => starts[Math.Clamp(line, 0, lines.Count - 1)];
    /// Where a line ends: before its line break.
    public int End(int line) { line = Math.Clamp(line, 0, lines.Count - 1); return starts[line] + lines[line].Length; }
    public int Line(int at) { var i = starts.BinarySearch(at); return i >= 0 ? i : Math.Max(0, ~i - 1); }

    public string Text(int from, int to)
    {
        (from, to) = (Math.Clamp(from, 0, Length), Math.Clamp(to, 0, Length));
        if (to <= from) return "";
        var (a, z) = (Line(from), Line(to));
        if (a == z) return lines[a][(from - starts[a])..(to - starts[a])];
        var all = new System.Text.StringBuilder(to - from).Append(lines[a], from - starts[a], lines[a].Length - from + starts[a]);
        for (var i = a + 1; i < z; i++) all.Append('\n').Append(lines[i]);
        return all.Append('\n').Append(lines[z], 0, to - starts[z]).ToString();
    }

    /// A change without what it puts back as it was: giving turns to somebody else comes as all their text, taken away and put in again.
    public Edit Least(Edit change)
    {
        if (change.Removed == 0) return change;
        var was = Text(change.At, change.At + change.Removed);
        return Sheet.Difference(was, change.Text, change.Text.Length) is { } d ? d with { At = change.At + d.At, Cursor = change.Cursor } : new Edit(change.At, 0, "", change.Cursor);
    }

    public void Do(Edit change)
    {
        var (a, z) = (Line(change.At), Line(change.At + change.Removed));
        var made = string.Concat(lines[a].AsSpan(0, change.At - starts[a]), change.Text, lines[z].AsSpan(change.At + change.Removed - starts[z])).Split('\n');
        if (a == z && made.Length == 1) lines[a] = made[0];
        else { lines.RemoveRange(a, z - a + 1); lines.InsertRange(a, made); }
        Count(a);
    }

    private void Count(int from)
    {
        if (starts.Count > lines.Count) starts.RemoveRange(lines.Count, starts.Count - lines.Count);
        while (starts.Count < lines.Count) starts.Add(0);
        starts[0] = 0;
        for (var i = Math.Max(1, from); i < lines.Count; i++) starts[i] = starts[i - 1] + lines[i - 1].Length + 1;
    }
}
