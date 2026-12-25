// The outline of the recording's sound, as the core sends it (crates/service/src/main.rs, "waves"), and what is worked
// out from it.  There is no window in here, so that check/Check.cs can try it on any system.
using System.Text;

namespace Ravn;

public sealed class Waves
{
    /// How many letters there are to a second.
    private const int ASecond = 50;
    /// A bar and the space after it, and how low a bar can be: silence is a line and not a hole.
    public const double Step = 3, Least = 2;

    private byte[] steps = Array.Empty<byte>();
    private int count;
    /// All of it has come.
    public bool Done { get; private set; }
    public double Seconds => (double)count / ASecond;

    /// What comes takes the place of what was there from a letter's number on.
    public void Add(int from, string heights, bool done)
    {
        if (from + heights.Length > steps.Length) Array.Resize(ref steps, Math.Max(steps.Length * 2, from + heights.Length));
        if (from > count) Array.Clear(steps, count, from - count);
        for (var i = 0; i < heights.Length; i++) steps[from + i] = (byte)Math.Clamp(heights[i] - '0', 0, 31);
        count = from + heights.Length;
        Done = done;
    }

    /// How high the wave is between two times in seconds, from 0 to 1: the loudest of it.  0 where nothing is known.
    public double Height(double from, double to)
    {
        int At(double time) => (int)Math.Min(Math.Max(0, time) * ASecond, count);
        var (a, z) = (At(from), to <= 0 ? 0 : Math.Min(Math.Max(At(to), At(from) + 1), count));
        var (loudest, sum) = (0, 0);
        for (var i = a; i < z; i++) { loudest = Math.Max(loudest, steps[i]); sum += steps[i]; }
        // Over many seconds the loudest point says nothing, as it is as loud everywhere: how loud it is on the whole does.
        return z - a > ASecond ? Math.Min(1, sum / 31.0 / (z - a) * 1.6) : loudest / 31.0;
    }

    /// The bars from one number up to another as lines to draw, the first of them at 0.  A bar is the same `each` seconds of
    /// the recording wherever it is drawn, or the bars would flicker as they pass.
    public string Bars(double each, int first, int end, double tall)
    {
        var path = new StringBuilder();
        for (var i = first; i < end; i++)
        {
            var high = Math.Max(Least, Height(i * each, (i + 1) * each) * tall);
            path.Append(System.Globalization.CultureInfo.InvariantCulture, $"M{(i - first) * Step + 1} {(tall - high) / 2:0.##}V{(tall + high) / 2:0.##}");
        }
        return path.ToString();
    }
}

/// The player's time is a little off each time Windows says where it is.  What moves with it on screen goes on at its own
/// speed, drawn a little towards that; when the two are far apart the user has gone somewhere else.
public sealed class Steady
{
    private double time, seen;
    public double At(double told, double speed, double now)
    {
        var passed = Math.Clamp(now - seen, 0, 0.1);
        seen = now;
        time += passed * speed;
        return time = Math.Abs(told - time) > 0.2 ? told : time + (told - time) * Math.Min(1, passed * 4);
    }
    public void Is(double told, double now) => (time, seen) = (told, now);
}
