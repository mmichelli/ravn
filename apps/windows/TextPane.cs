// The transcript: one rich edit box for all of it, a line for each turn.
//
// One box, and not a list with a box for each turn: a selection can go over many turns (to give them to
// somebody, to quote or delete them), the arrow keys and Narrator read on from turn to turn, and Enter and
// Backspace at the edge of a turn are nothing special.  Rich edit is made for long texts: a letter typed in
// ten hours of speech (3600 lines, 400 000 characters) lays out its own line and no other.
//
// The box holds plain text and nothing else.  Who speaks, the time, the words the model was unsure of,
// what was found and the word being said are drawn on a canvas behind it, and only for the lines on screen.
// So nothing that is shown can get in the way of typing, or of an input method in the middle of a word.
using System.Globalization;
using System.Text;
using Microsoft.UI.Input;
using Microsoft.UI.Text;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Documents;
using Microsoft.UI.Xaml.Input;
using Microsoft.UI.Xaml.Media;
using Microsoft.UI.Xaml.Shapes;
using Windows.Foundation;

namespace Ravn;

/// What stands beside a line, as the core says it.
public sealed record Row(string Name, int? Who, string Time, double Start, bool Checked, (int At, int Length)[] Doubts);

/// The box itself, for what only a box's own class may ask it.
public sealed partial class TextBoxOfAll : RichEditBox
{
    public ScrollViewer? Scroll { get; private set; }
    public event Action? Ready;
    protected override void OnApplyTemplate()
    {
        base.OnApplyTemplate();
        Scroll = GetTemplateChild("ContentElement") as ScrollViewer;
        Ready?.Invoke();
    }
}

public sealed partial class TextPane : Grid
{
    /// The place beside the text that is clicked to say who speaks.
    private sealed partial class Edge : Grid { public Edge() => ProtectedCursor = InputSystemCursor.Create(InputSystemCursorShape.Hand); }

    public const double Margins = 176;
    private const double Letters = 17;
    private static readonly Windows.UI.ViewManagement.UISettings Windows11 = new();
    public static bool Moves => Windows11.AnimationsEnabled;

    public readonly TextBoxOfAll Box = new()
    {
        TextWrapping = TextWrapping.Wrap, AcceptsReturn = true, BorderThickness = new Thickness(0), Padding = new Thickness(8, 12, 24, 12), FontSize = Letters,
        VerticalAlignment = VerticalAlignment.Stretch, IsSpellCheckEnabled = false, IsTextPredictionEnabled = false, AllowDrop = false,
        DisabledFormattingAccelerators = DisabledFormattingAccelerators.All, ClipboardCopyFormat = RichEditClipboardFormat.PlainText,
    };
    private readonly Edge edge = new() { Background = new SolidColorBrush(Microsoft.UI.Colors.Transparent) };
    private readonly Canvas under = new() { IsHitTestVisible = false }, words = new(), lines = new();
    private readonly Border said = new() { CornerRadius = new CornerRadius(3), BorderThickness = new Thickness(2), Visibility = Visibility.Collapsed };
    private readonly TranslateTransform shift = new();

    /// The words were changed by the user, as far as the box knows; and the user clicked in the margin beside a line.
    public event Action? Edited;
    public event Action<int, Point>? WhoAsked;
    /// The text has been scrolled.
    public event Action? Scrolls;

    public List<Row> Rows { get; } = new();
    public IReadOnlyList<(int At, int Length)> Found { get; set; } = Array.Empty<(int, int)>();
    /// Where the one is that the user has gone to.
    public int Gone { get; set; } = -1;
    private (int At, int Length)? saying;
    private string text = "";
    private int[] starts = { 0 };
    private double from, to;   // what is drawn: from here to there, counted from the top of the text
    private bool changed, drawing;

    public TextPane()
    {
        MaxWidth = Margins + Box.Padding.Left + 740 + Box.Padding.Right;
        ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(Margins) });
        ColumnDefinitions.Add(new ColumnDefinition());
        // It is the page, not a field on it: nothing changes under the mouse, or when it is written on.
        foreach (var state in new[] { "", "PointerOver", "Focused", "Disabled" }) Box.Resources["TextControlBackground" + state] = new SolidColorBrush(Microsoft.UI.Colors.Transparent);
        Box.Resources["TextControlBorderThemeThicknessFocused"] = new Thickness(0);
        // Undo is the core's.
        Box.Document.UndoLimit = 0;

        under.RenderTransform = shift;
        words.Children.Add(said);
        foreach (var layer in new[] { lines, words }) under.Children.Add(layer);
        var behind = new Grid();
        behind.Children.Add(under);
        behind.SizeChanged += (_, e) => behind.Clip = new RectangleGeometry { Rect = new Rect(0, 0, e.NewSize.Width, e.NewSize.Height) };
        SetColumnSpan(behind, 2);
        SetColumn(Box, 1);
        foreach (var part in new UIElement[] { behind, edge, Box }) Children.Add(part);

        Box.TextChanging += (_, e) => { if (e.IsContentChanging) changed = true; };
        Box.TextChanged += (_, _) => { if (!changed) return; changed = false; Edited?.Invoke(); };
        Box.Ready += () => { if (Box.Scroll is { } s) s.ViewChanged += (_, _) => { Follow(); Scrolls?.Invoke(); }; Later(Dress); };
        Box.SizeChanged += (_, _) => Draw();
        Box.ActualThemeChanged += (_, _) => Dress();
        // A contrast theme, or a larger text, chosen while the window is open.
        Windows11.ColorValuesChanged += (_, _) => DispatcherQueue.TryEnqueue(Dress);
        Windows11.TextScaleFactorChanged += (_, _) => DispatcherQueue.TryEnqueue(Dress);

        edge.Tapped += (_, e) => { var at = e.GetPosition(edge); if (LineAt(at.Y) is { } line) WhoAsked?.Invoke(line, at); };
        edge.PointerWheelChanged += (_, e) => { Box.Scroll?.ChangeView(null, Scrolled - e.GetCurrentPoint(edge).Properties.MouseWheelDelta, null); e.Handled = true; };
    }
    public FrameworkElement Beside => edge;

    private void Later(Action what) => DispatcherQueue.TryEnqueue(Microsoft.UI.Dispatching.DispatcherQueuePriority.Low, () => what());

    // ---- the text ----

    /// The text as it is now, with "\n" between the lines.  The box ends it with a mark of its own.
    public string Read()
    {
        Box.Document.GetText(TextGetOptions.None, out var s);
        s ??= "";
        if (s.EndsWith('\r')) s = s[..^1];
        return s.Replace('\r', '\n').Replace('\v', '\n');
    }

    /// The box has this text now, line for line what `Rows` tells of.
    public void Has(string now)
    {
        if (ReferenceEquals(now, text)) return;
        text = now;
        var at = new List<int>(Rows.Count + 1) { 0 };
        for (var i = now.IndexOf('\n'); i >= 0; i = now.IndexOf('\n', i + 1)) at.Add(i + 1);
        starts = at.ToArray();
    }

    public void Open(string whole)
    {
        Box.Document.SetText(TextSetOptions.None, whole.Replace('\n', '\r'));
        changed = false;
        Has(whole);
        Dress();
    }

    /// Change a part of it.  The selection stays by its words, and what is on screen stays where it is.
    public void Put(Edit edit)
    {
        var (a, z) = Selected;
        var was = Scrolled;
        Box.Document.BatchDisplayUpdates();
        try
        {
            Box.Document.GetRange(edit.At, edit.At + edit.Removed).SetText(TextSetOptions.None, edit.Text.Replace('\n', '\r'));
            if (Selected != (edit.Moved(a), edit.Moved(z))) Box.Document.Selection.SetRange(edit.Moved(a), edit.Moved(z));
        }
        finally { Box.Document.ApplyDisplayUpdates(); }
        if (Scrolled != was) Box.Scroll?.ChangeView(null, was, null, true);
    }

    public (int From, int To) Selected
    {
        get { var s = Box.Document.Selection; return (Math.Min(s.StartPosition, s.EndPosition), Math.Max(s.StartPosition, s.EndPosition)); }
    }
    /// The end of the selection: where the cursor is after typing.
    public int Cursor => Selected.To;

    public void Select(int at, int length = 0, bool show = true)
    {
        Box.Document.Selection.SetRange(at, at + length);
        if (show) Reveal(at);
    }

    public int Line(int at) { var i = Array.BinarySearch(starts, at); return i >= 0 ? i : ~i - 1; }
    public int Start(int line) => starts[Math.Clamp(line, 0, starts.Length - 1)];
    public int Lines => starts.Length;

    // ---- where things are ----

    /// How far the text is scrolled.  It tells its places as if it never was.
    public double Scrolled => Box.Scroll?.VerticalOffset ?? 0;
    private double Seen => Box.Scroll?.ViewportHeight ?? Box.ActualHeight;
    private static double Larger => Windows11.TextScaleFactor;
    /// From the line the letters stand on up to the top of its row, and the height of what is marked.
    private static double Rise => 18 * Larger;
    private static double Tall => 23 * Larger;

    /// The foot of a character, from the top left of the text.
    private Point Foot(int at)
    {
        Box.Document.GetRange(at, at).GetPoint(HorizontalCharacterAlignment.Left, VerticalCharacterAlignment.Baseline, PointOptions.ClientCoordinates | PointOptions.AllowOffClient, out var place);
        return new Point(place.X + Margins + Box.Padding.Left, place.Y + Box.Padding.Top);
    }

    /// The last of `count` things of which `before` is true; it is for the first ones, and then never again.
    private static int Last(int count, Func<int, bool> before)
    {
        var (low, high) = (0, count);
        while (low < high) { var mid = (low + high) / 2; if (before(mid)) low = mid + 1; else high = mid; }
        return low - 1;
    }

    /// The line at a height in the pane.
    private int? LineAt(double y)
    {
        if (Rows.Count == 0) return null;
        y += Scrolled;
        return Math.Clamp(Last(starts.Length, i => Foot(starts[i]).Y - Rise <= y), 0, Rows.Count - 1);
    }

    /// The height in the pane of the foot of a character.
    public double HeightOf(int at) => Math.Clamp(Foot(at).Y - Scrolled, 0, ActualHeight);

    /// The character at a point in the box.
    public int CharacterAt(Point p)
    {
        var (x, y) = (p.X + Margins, p.Y + Scrolled);
        var row = Math.Max(0, Last(text.Length + 1, i => Foot(i).Y - Rise <= y));
        var foot = Foot(row).Y;
        return Math.Max(0, Last(row + 1, i => { var at = Foot(i); return at.Y < foot - 2 || at.X <= x; }));
    }

    /// See that a place is on screen, with some of what comes after it.  It glides only when the text follows the sound.
    public void Reveal(int at, bool always = false, bool glide = false)
    {
        if (Box.Scroll is not { } scroll) return;
        var y = Foot(Math.Min(at, text.Length)).Y;
        if (always || y - Rise < Scrolled + 10 || y > Scrolled + Seen * 0.75) scroll.ChangeView(null, Math.Max(0, y - Rise - Seen * 0.25), null, !(glide && Moves));
    }

    /// Mark the word being said, or nothing.
    public void Say((int At, int Length)? word, bool follow, bool always = false)
    {
        if (word == saying && !always) return;
        saying = word;
        PlaceSaid();
        if (follow && word is { } w) Reveal(w.At, always, glide: true);
    }

    /// Whether the word being said is out of sight.  Null when none is marked.
    public bool? Away => saying is { } word && word.At <= text.Length ? Foot(word.At).Y is var foot && (foot < Scrolled || foot - Rise > Scrolled + Seen) : null;

    // ---- what is drawn ----

    private void Dress()
    {
        var all = Box.Document.GetRange(0, text.Length + 1);
        // The box draws only in whole colours, and forgets that they follow the theme.
        all.CharacterFormat.ForegroundColor = ((SolidColorBrush)Theme.Of("RavnInkBrush")).Color;
        // Segoe UI is 1.33 high by itself, and this makes it 1.45.  Then 14 pixels between the turns, in points.
        all.ParagraphFormat.SetLineSpacing(LineSpacingRule.Multiple, 1.09f);
        all.ParagraphFormat.SpaceAfter = 10.5f;
        changed = false;
        Draw();
    }

    /// Draw it once more, when the text has found its place.
    public void Draw()
    {
        if (drawing) return;
        drawing = true;
        Later(() => { drawing = false; Fill(); });
    }

    /// What is drawn moves with the text, and is drawn further on when the text comes near the end of it.
    private void Follow()
    {
        shift.Y = -Scrolled;
        if (Scrolled < from || Scrolled + Seen > to) Fill();
    }

    private void Fill()
    {
        shift.Y = -Scrolled;
        (from, to) = (Scrolled - Seen / 2, Scrolled + Seen * 1.5);
        lines.Children.Clear();
        PlaceSaid();
        if (Box.Scroll is null || Rows.Count == 0) return;
        // The core may not have said yet how a line that was just made is.
        var count = Math.Min(starts.Length, Rows.Count);
        var line = Math.Max(0, Last(count, i => Foot(starts[i]).Y <= from));
        var waves = new StringBuilder();   // under the words the model was unsure of, all of them in one
        var found = Last(Found.Count, i => Found[i].At < starts[line]) + 1;
        for (; line < count; line++)
        {
            var (row, start) = (Rows[line], starts[line]);
            var end = line + 1 < starts.Length ? starts[line + 1] - 1 : text.Length;
            var foot = Foot(start).Y;
            if (foot - Rise > to) break;
            Write(row.Time, 16, foot, 54, 14, Theme.Of("RavnMutedBrush"), false);
            if (row.Name.Length > 0) Write(row.Name, 72, foot, Margins - 82, 14, Theme.Person(row.Who ?? 0), true);
            if (row.Checked) Lay(new Rectangle { Width = 3, Height = Math.Max(Tall, Foot(end).Y - foot + Tall), Fill = Theme.Of("RavnStillBrush") }, 4, foot - Rise);
            foreach (var (at, length) in row.Doubts) if (at + length <= end - start) foreach (var part in Parts(start + at, length))
            {
                waves.Append(CultureInfo.InvariantCulture, $"M{part.X:0.#} {part.Bottom - 1 - from:0.#}q1 -2.5 2 0");
                for (var x = 4.0; x <= part.Width; x += 2) waves.Append("t2 0");
            }
            for (; found < Found.Count && Found[found].At <= end; found++)
            {
                var now = Found[found].At == Gone;
                foreach (var part in Parts(Found[found].At, Found[found].Length))
                    Lay(new Border { Width = part.Width, Height = part.Height, CornerRadius = new CornerRadius(3), Background = Theme.Of(now ? "RavnNowBrush" : "RavnMatchBrush"), BorderBrush = Theme.Of("RavnMatchEdgeBrush"), BorderThickness = new Thickness(now ? 3 : 1) }, part.X, part.Y);
            }
        }
        if (waves.Length > 0) Lay(Strip.Drawn(waves.ToString(), "RavnDoubtBrush", 1.5), 0, from);
    }

    private void PlaceSaid()
    {
        said.Visibility = Visibility.Collapsed;
        if (saying is not { } word || word.At + word.Length > text.Length || Box.Scroll is null) return;
        var part = Parts(word.At, word.Length).First();
        (said.Width, said.Height, said.Background, said.BorderBrush, said.Visibility) = (part.Width + 4, part.Height, Theme.Of("RavnSaidBrush"), Theme.Of("RavnSaidEdgeBrush"), Visibility.Visible);
        Canvas.SetLeft(said, part.X - 2);
        Canvas.SetTop(said, part.Y);
    }

    /// Where some words are: one place, or one for each row when they do not end on the row they begin on.
    private IEnumerable<Rect> Parts(int at, int length)
    {
        var (a, z) = (Foot(at), Foot(at + length));
        Rect On(double foot, double x, double end) => new(x, foot - Rise, Math.Max(2, end - x), Tall);
        if (z.Y <= a.Y + 2) { yield return On(a.Y, a.X, z.X); yield break; }
        var edgeOfText = Margins + Box.ActualWidth - Box.Padding.Right;
        yield return On(a.Y, a.X, edgeOfText);
        yield return On(z.Y, Margins + Box.Padding.Left, z.X);
    }

    private void Lay(FrameworkElement what, double x, double y) { Canvas.SetLeft(what, x); Canvas.SetTop(what, y); lines.Children.Add(what); }

    private void Write(string what, double x, double foot, double width, double size, Brush colour, bool bold)
    {
        var t = new TextBlock { Text = what, Width = width, FontSize = size, Foreground = colour, TextTrimming = TextTrimming.CharacterEllipsis, TextWrapping = TextWrapping.NoWrap,
            FontWeight = bold ? FontWeights.SemiBold : FontWeights.Normal };
        Typography.SetNumeralAlignment(t, FontNumeralAlignment.Tabular);
        // On the line the words stand on.
        t.Measure(new Size(width, double.PositiveInfinity));
        Lay(t, x, foot - t.BaselineOffset);
    }
}
