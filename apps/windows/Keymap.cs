// Which key does what.  The core has the list, with the user's own keys in it (crates/core/src/keys.rs); here a key that is
// pressed is looked up in it, as no key can wait for an answer.
namespace Ravn;

public sealed class Keymap
{
    private readonly Dictionary<string, string> all = new();
    /// The first keys of those that are two in a row.
    private readonly HashSet<string> firsts = new();
    private string? first;

    public Keymap(IEnumerable<(string Keys, string Id)> keys)
    {
        foreach (var (key, id) in keys)
        {
            all.TryAdd(key, id);
            if (key.IndexOf(' ') is > 0 and var i) firsts.Add(key[..i]);
        }
    }

    /// The first of two keys was pressed.
    public bool Waits => first is not null;

    /// A key was pressed, by the names it may have.  Taken: it is not for the text.  Then what it does, unless it is only half of two
    /// keys, or the second of two that do nothing together.
    public (bool Taken, string? Run) Press(IReadOnlyList<string> names)
    {
        if (first is { } one)
        {
            first = null;
            return (true, names.Select(n => all.GetValueOrDefault($"{one} {n}")).FirstOrDefault(id => id is not null));
        }
        foreach (var name in names)
        {
            if (all.TryGetValue(name, out var id)) return (true, id);
            if (firsts.Contains(name)) { first = name; return (true, null); }
        }
        return (false, null);
    }

    /// The names of a key with what is held: by what it types without Shift, and by the sign it types with it, as "+" and "?" are on
    /// Shift on some keyboards and not on others.
    public static List<string> Names(bool ctrl, bool alt, bool shift, bool cmd, string plain, string shifted)
    {
        string Name(bool shift, string name) => (ctrl ? "ctrl+" : "") + (alt ? "alt+" : "") + (shift ? "shift+" : "") + (cmd ? "cmd+" : "") + name.ToLowerInvariant();
        var names = new List<string>();
        if (plain.Length > 0) names.Add(Name(shift, plain));
        if (shift && shifted.Length == 1 && !char.IsLetter(shifted[0]) && shifted != plain) names.Add(Name(false, shifted));
        return names;
    }
}
