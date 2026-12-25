// How letters look, and where a subtitle stands on the picture: what the core says of it, made ready to be drawn.
using System.Text;

namespace Ravn;

/// Some letters of a line and their style: "bold", "italic", "underline", or a colour they are marked with.
public sealed record Look(int At, int Length, string Style)
{
    /// Whether it is behind the letters, and not the letters themselves.
    public bool IsMark => Style is not ("bold" or "italic" or "underline");

    /// A line of so many letters cut where its letters begin to look otherwise.  Marks do not count.
    public static List<(int At, int Length, bool Bold, bool Italic, bool Under)> Cut(IReadOnlyList<Look> looks, int length)
    {
        var letters = looks.Where(l => !l.IsMark && l.At < length).ToList();
        var cuts = letters.SelectMany(l => new[] { l.At, Math.Min(l.At + l.Length, length) }).Append(0).Append(length).Distinct().Order().ToList();
        bool Has(string style, int at) => letters.Any(l => l.Style == style && l.At <= at && at < l.At + l.Length);
        return cuts.Zip(cuts.Skip(1)).Select(c => (c.First, c.Second - c.First, Has("bold", c.First), Has("italic", c.First), Has("underline", c.First))).ToList();
    }
}

/// What is on the picture, until when, and where: as the numbers on a keypad, with 0 for the usual place below in the middle.
public sealed record Cue(string Lines, int Spot, double Until)
{
    /// Its text in pieces that look the same.
    public List<(string Text, bool Bold, bool Italic, bool Under)> Runs()
    {
        var (all, text, on) = (new List<(string, bool, bool, bool)>(), new StringBuilder(), new[] { 0, 0, 0 });
        void End() { if (text.Length > 0) all.Add((text.ToString(), on[0] > 0, on[1] > 0, on[2] > 0)); text.Clear(); }
        for (var i = 0; i < Lines.Length; i++)
        {
            var end = Lines[i] switch { '<' => Lines.IndexOf('>', i), '&' => Lines.IndexOf(';', i), _ => -1 };
            if (end < 0) { text.Append(Lines[i]); continue; }
            var said = Lines[(i + 1)..end];
            i = end;
            if (Lines[end] == ';') { text.Append(said switch { "lt" => "<", "gt" => ">", "amp" => "&", _ => $"&{said};" }); continue; }
            End();
            var which = "biu".IndexOf(said.TrimStart('/'), StringComparison.Ordinal);
            if (which >= 0) on[which] += said[0] == '/' ? -1 : 1;
        }
        End();
        return all;
    }

    /// Across and up from the lower left corner, each from 0 to 2.
    public static (int Across, int Up) Where(int spot) => spot == 0 ? (1, 0) : ((spot - 1) % 3, (spot - 1) / 3);
    private static int Place(int across, int up) => Math.Clamp(up, 0, 2) * 3 + Math.Clamp(across, 0, 2) + 1;
    /// The place nearest to a point of a picture this large.
    public static int At(double x, double y, double width, double height) => Place((int)Math.Floor(x * 3 / Math.Max(1, width)), 2 - (int)Math.Clamp(Math.Floor(y * 3 / Math.Max(1, height)), 0, 2));
    public static int Step(int spot, int across, int up) { var at = Where(spot); return Place(at.Across + across, at.Up + up); }
}

/// How the whole text is set.
public sealed record Dress(string Font, int Size, int Apart);
