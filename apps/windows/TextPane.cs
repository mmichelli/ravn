// The transcript: one rich edit box for all of it, a line for each turn.
//
// One box, and not a list with a box for each turn: a selection can go over many turns (to give them to
// somebody, to quote or delete them), the arrow keys and Narrator read on from turn to turn, and Enter and
// Backspace at the edge of a turn are nothing special.  A letter typed in
// a long text lays out its own line and no other.
//
// But opening ten hours of speech (7000 lines, 750 000 letters), making the window wider, or asking where something is
// takes all of the text, and so the box holds only the lines in sight and some screens to both sides (Sheet.cs).  It is
// given others as they are scrolled to, and the scroll bar is one of our own, for all of it.  Outside this file, and in what is
// public here, places are counted in the whole text; `In` makes them the box's.
//
// The box holds the letters, bold, italic or underlined as the core says.  Who speaks, the time, the words the model was unsure
// of, what is marked or was found and the word being said are drawn on a canvas behind it, and only for the lines on screen.
// So nothing of that can get in the way of typing, or of an input method in the middle of a word.
using System.Globalization;
using System.Text;
using Microsoft.UI.Input;
using Microsoft.UI.Text;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Controls.Primitives;
using Microsoft.UI.Xaml.Documents;
using Microsoft.UI.Xaml.Input;
using Microsoft.UI.Xaml.Media;
using Microsoft.UI.Xaml.Shapes;
using Windows.Foundation;

namespace Ravn;

/// What stands beside a line, as the core says it.
public sealed record Row(string Name, int? Who, string Time, double Start, bool Checked, (int At, int Length)[] Doubts, Look[] Looks, int Spot);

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
    private const double Letters = 17;   // what the box itself is set to; `Worn` says how the text is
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
    private readonly Border block = new() { BorderThickness = new Thickness(1), Visibility = Visibility.Collapsed };
    private readonly TranslateTransform shift = new();

    /// The words were changed by the user, as far as the box knows; and the user clicked in the margin beside a line.
    public event Action? Edited;
    public event Action<int, Point>? WhoAsked;
    /// The text has been scrolled.
    public event Action? Scrolls, UserScrolls;

    public List<Row> Rows { get; } = new();
    public IReadOnlyList<(int At, int Length)> Found { get => found; set { found = value; since.Clear(); } }
    private IReadOnlyList<(int At, int Length)> found = Array.Empty<(int, int)>();
    /// What has been typed since it was looked for.  There may be a match for every tenth letter, and only those in sight are moved.
    private readonly List<Edit> since = new();
    public void Moved(Edit edit) { if (found.Count > 0) since.Add(edit); }
    private (int From, int To) Match(int i)
    {
        var (a, z) = (found[i].At, found[i].At + found[i].Length);
        foreach (var edit in since) (a, z) = edit.Kept(a, z);
        return (a, z);
    }
    /// Where the one is that the user has gone to.
    public int Gone { get; set; } = -1;
    private (int At, int Length)? saying;
    private readonly Sheet sheet;
    private readonly Selected reach = new();
    private int choice = -1;      // the part that is in the box
    private string text = "";     // what is in the box, and where its lines begin
    private int[] starts = { 0 };
    private double from, to;   // what is drawn: from here to there, counted from the top of the text
    private bool changed, drawing, loading, dragging;
    private readonly ScrollBar bar = new() { Orientation = Orientation.Vertical, IndicatorMode = ScrollingIndicatorMode.MouseIndicator, HorizontalAlignment = HorizontalAlignment.Right, SmallChange = 200, IsTabStop = false };
    /// Everything typed has been sent and answered, and the box may be given another part.  The window says so.
    public Func<bool> Still = () => true;
    /// The same, for each time something is drawn: the box is not looked at.
    public Func<bool> Calm = () => true;

    public TextPane(Sheet sheet)
    {
        this.sheet = sheet;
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
        words.Children.Add(block);
        foreach (var layer in new[] { lines, words }) under.Children.Add(layer);
        var behind = new Grid();
        behind.Children.Add(under);
        behind.SizeChanged += (_, e) => behind.Clip = new RectangleGeometry { Rect = new Rect(0, 0, e.NewSize.Width, e.NewSize.Height) };
        SetColumnSpan(behind, 2);
        SetColumn(Box, 1);
        SetColumn(bar, 1);
        foreach (var part in new UIElement[] { behind, edge, Box, bar }) Children.Add(part);
        ScrollViewer.SetVerticalScrollBarVisibility(Box, ScrollBarVisibility.Hidden);
        bar.Scroll += (_, e) =>
        {
            dragging = e.ScrollEventType == ScrollEventType.ThumbTrack;
            UserScrolls?.Invoke();
            if (!going) Later(() => { going = false; GoTo(goal); });
            (going, goal) = (true, e.NewValue);
        };

        Box.SelectionChanged += (_, _) => PlaceBlock();
        Box.TextChanging += (_, e) => { if (e.IsContentChanging) changed = true; };
        Box.TextChanged += (_, _) => { if (!changed) return; changed = false; Edited?.Invoke(); };
        Box.Ready += () => { if (Box.Scroll is { } s) s.ViewChanged += (_, e) => { Slide(resting: !e.IsIntermediate); Follow(); Scrolls?.Invoke(); }; Later(Dress); };
        SizeChanged += (_, e) =>
        {
            Draw();
            // The picture has come above it, or the find bar: what is worked on stays in sight.
            if (Box.FocusState == FocusState.Unfocused || Box.Scroll is null || !Holds(Ends.Active) || e.NewSize.Height >= e.PreviousSize.Height) return;
            if (Foot(In(Ends.Active)).Y - Rise - Scrolled is var y && y > -Tall && y < e.PreviousSize.Height) Later(InSight);
        };
        Box.SizeChanged += (_, _) => Draw();
        Box.ActualThemeChanged += (_, _) => Dress();
        // A contrast theme, or a larger text, chosen while the window is open.
        Windows11.ColorValuesChanged += (_, _) => DispatcherQueue.TryEnqueue(Dress);
        Windows11.TextScaleFactorChanged += (_, _) => DispatcherQueue.TryEnqueue(Dress);

        edge.Tapped += (_, e) => { var at = e.GetPosition(edge); if (LineAt(at.Y) is { } line) WhoAsked?.Invoke(line, at); };
        // What is selected may go on outside the box.
        Box.CopyingToClipboard += (_, e) => { e.Handled = Crossing; if (e.Handled) Copy(); else Copied?.Invoke(); };
        Box.CuttingToClipboard += (_, e) => { e.Handled = Crossing; if (e.Handled) Cut(); else Copied?.Invoke(); };
        edge.PointerWheelChanged += (_, e) => { ScrollTo(Scrolled - e.GetCurrentPoint(edge).Properties.MouseWheelDelta, still: false); e.Handled = true; };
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

    /// The box has this text now.
    public void Has(string now)
    {
        if (now == text) return;
        text = now;
        var at = new List<int> { 0 };
        for (var i = now.IndexOf('\n'); i >= 0; i = now.IndexOf('\n', i + 1)) at.Add(i + 1);
        starts = at.ToArray();
    }

    /// Have the box show what the sheet says, and select from one place to another.  What is on screen stays where it is.
    public void Show(string now, string wanted, (int Anchor, int Active) ends)
    {
        if (sheet.Choice != choice) Load(wanted);
        else if (Sheet.Difference(now, wanted, wanted.Length) is { } edit)
        {
            var was = Scrolled;
            Box.Document.BatchDisplayUpdates();
            try { Box.Document.GetRange(edit.At, edit.At + edit.Removed).SetText(TextSetOptions.None, edit.Text.Replace('\n', '\r')); }
            finally { Box.Document.ApplyDisplayUpdates(); }
            if (Scrolled != was) Box.Scroll?.ChangeView(null, was, null, true);
        }
        Has(wanted);
        // The box lets what is put in at the end of a selection be part of it.
        if (Ends != ends || Crossing) Ends = ends;
    }

    public bool IsEmpty => choice < 0;
    public void Open() => Load(sheet.Shown);

    /// Give the box another part.
    private void Load(string part)
    {
        choice = sheet.Choice;
        Box.Document.BatchDisplayUpdates();
        try { Box.Document.SetText(TextSetOptions.None, part.Replace('\n', '\r')); Has(part); Dress(); }
        finally { Box.Document.ApplyDisplayUpdates(); }
    }

    /// Have the part around a line in the box, with what is in sight where it is.  False: it is not possible just now.
    private bool Bring(int line)
    {
        if (!Still()) return false;
        var (ends, top) = (Ends, Top);
        var height = Foot(In(top)).Y - Scrolled;
        if (!sheet.Around(line)) return true;
        Load(sheet.Shown);
        Ends = ends;
        if (Holds(top)) Put(() => Foot(In(top)).Y - height);
        return true;
    }

    /// Scroll to where something is, when the box has laid out what it was given.
    private void Put(Func<double> to)
    {
        void Go() { if (Math.Abs(Scrolled - Math.Max(0, to())) > 0.5) ScrollTo(to()); }
        loading = true;
        Box.UpdateLayout();
        Go();
        // It may not have known yet how high its text is.  By then it may also have another part.
        var part = choice;
        Later(() => { if (part == choice) Go(); loading = false; Follow(); });
    }

    /// When the edge of the part comes near: at once if it is a screen away, and with a good margin when the scrolling rests.
    private void Slide(bool resting)
    {
        if (loading || Box.Scroll is not { } scroll) return;
        var near = Seen * (resting ? 2 : 1);
        if ((sheet.First > 0 && Scrolled < near) || (sheet.MoreAfter && scroll.ExtentHeight - Scrolled - Seen < near) || (resting && sheet.TooLong)) Bring(Line((int)PlaceAt(Scrolled + Seen / 2)));
    }

    /// Before a key that types or moves the cursor: the cursor may be in a part that has been scrolled away from.  What is
    /// selected outside the box is typed over too, so it is kept until the typing is seen.  False: the box does not have the
    /// place yet, and the key would land in another.
    public bool Home()
    {
        var still = Still();
        var line = Line(Ends.Active);
        var here = line - sheet.First;
        if (still && ((here < 30 && sheet.First > 0) || (here > starts.Length - 30 && sheet.MoreAfter)))
        {
            Bring(line);
            var at = Ends.Active;
            if (Holds(at) && Foot(In(at)).Y is var y && (y - Rise < Scrolled || y > Scrolled + Clear)) Reveal(at);
        }
        Over = still && Crossing ? Selected : null;
        return Holds(Ends.Active);
    }
    public (int From, int To)? Over { get; set; }

    /// What is selected, from the end that stays to the end that moves with Shift.
    public (int Anchor, int Active) Ends
    {
        get
        {
            var s = Box.Document.Selection;
            return reach.Read(Math.Min(s.StartPosition, text.Length), Math.Min(s.EndPosition, text.Length), s.Options.HasFlag(SelectionOptions.StartActive), sheet.From, text.Length);
        }
        set
        {
            var (a, z, back) = reach.Set(value.Anchor, value.Active, sheet.From, text.Length);
            var s = Box.Document.Selection;
            s.SetRange(a, z);
            if (back && a < z) s.Options |= SelectionOptions.StartActive;
        }
    }
    public (int From, int To) Selected { get { var (a, z) = Ends; return (Math.Min(a, z), Math.Max(a, z)); } }
    private bool Crossing => Selected is var (a, z) && a < z && (!Holds(a) || !Holds(z));
    /// The end of the selection: where the cursor is after typing.  And the same in the box's own places.
    public int Cursor => Selected.To;
    public int Caret => Math.Min(Box.Document.Selection.EndPosition, text.Length);

    /// Select, and see that the cursor is on screen, with no more scrolling than that takes.
    public void Pick((int Anchor, int Active) ends)
    {
        var line = Line(Math.Clamp(ends.Active, 0, Length));
        if (!Near(line)) Reveal(ends.Active);
        Ends = ends;
        InSight();
    }
    private void InSight()
    {
        if (Box.Scroll is null || !Holds(Ends.Active)) return;
        var top = Foot(In(Ends.Active)).Y - Rise;
        if (top < Scrolled - Clear || top > Scrolled + Clear * 2) Reveal(Ends.Active);
        else if (top < Scrolled) ScrollTo(top);
        else if (top + Tall > Scrolled + Clear) ScrollTo(top + Tall - Clear);
    }
    public void Middle()
    {
        if (!Near(Line(Ends.Active))) Reveal(Ends.Active);
        if (Holds(Ends.Active)) ScrollTo(Foot(In(Ends.Active)).Y - Rise - Clear / 2);
    }

    /// Down so many rows on the screen, or up, also into the next turn and past the edge of the part in the box.  The distance from the
    /// left is kept for as long as one goes on doing this.
    public void GoRows(int rows, bool select, bool stay)
    {
        if (Box.Scroll is null) return;
        var (anchor, at) = Ends;
        if (!Holds(at)) Reveal(at);
        if (!Holds(at)) return;
        if (went.At != at) went = (at, Foot(In(at)).X);
        var to = Steps.Go(at, rows, went.X, stay, Length, place => { if (!Near(Line(place))) Bring(Line(place)); return (sheet.From, text.Length); }, i => Foot(In(i)) is var p ? (p.X, p.Y) : default);
        if (Holds(to) && In(to) is var i && i > 0 && i < text.Length && char.IsLowSurrogate(text[i])) to--;
        Pick((select ? anchor : to, to));
        went.At = to;
    }
    private (int At, double X) went = (-1, 0);
    public void Stand(int at)
    {
        var goesOn = went.At == Ends.Active;
        Pick((at, at));
        if (goesOn) went.At = at;
    }
    public void GoHalves(int halves, bool select, bool stay) => GoRows(halves * Math.Max(1, (int)(Clear / Row / 2)), select, stay);
    /// How far it is from one row to the next.
    private double Row => Larger * Worn.Size * Worn.Apart / 100;

    /// Any part of the text.
    public string Words(int from, int to) => Holds(from) && Holds(to) ? text[In(from)..In(to)] : sheet.Whole.Text(from, to);

    /// False: another program has the clipboard just now, and nothing may be cut.
    public bool Copy()
    {
        if (!PutOnClipboard(Words(Selected.From, Selected.To))) return false;
        Copied?.Invoke();
        return true;
    }
    /// The user has copied something, or is about to cut it.
    public event Action? Copied;
    public void Cut() { if (Selected is var (a, z) && a < z && Copy() && Home()) Box.Document.Selection.SetText(TextSetOptions.None, ""); }
    public static bool PutOnClipboard(string text)
    {
        var data = new Windows.ApplicationModel.DataTransfer.DataPackage();
        data.SetText(text.Replace("\n", "\r\n"));
        try { Windows.ApplicationModel.DataTransfer.Clipboard.SetContent(data); return true; }
        catch (System.Runtime.InteropServices.COMException) { return false; }
    }

    /// All of a turn, and not only its row on the screen.
    public void SelectLine(int line) => Ends = (Start(line), line + 1 < Lines ? Start(line + 1) - 1 : Length);

    public void Select(int at, int length = 0, bool show = true)
    {
        if (show) Reveal(at);
        Ends = (at, at + length);
    }

    private int In(int at) => at - sheet.From;
    public bool Holds(int at) => at >= sheet.From && at <= sheet.From + text.Length;
    /// How much longer the text is than the core has said.
    private int Ahead => text.Length - sheet.Shown.Length + sheet.Ahead;
    public int Length => sheet.Whole.Length + Ahead;
    public int Line(int at)
    {
        if (at < sheet.From) return sheet.Whole.Line(at);
        if (at > sheet.From + text.Length) return sheet.Whole.Line(at - Ahead);
        var i = Array.BinarySearch(starts, In(at));
        return sheet.First + (i >= 0 ? i : ~i - 1);
    }
    public int Start(int line)
    {
        var i = line - sheet.First;
        return i < 0 ? sheet.Whole.Start(line) : i < starts.Length ? sheet.From + starts[i] : sheet.Whole.Start(line) + Ahead;
    }
    public int Lines => sheet.Whole.Lines;

    // ---- where things are ----

    /// How far the text is scrolled.  It tells its places as if it never was.
    public double Scrolled => Box.Scroll?.VerticalOffset ?? 0;
    private double Seen => Math.Max(1, ActualHeight - Box.Padding.Top - Box.Padding.Bottom);
    /// What of it the bar and its cards do not stand over.
    private double Clear => Math.Max(80, Seen - covered);

    /// How much of the text, from below, there is something over.  The text goes on behind it, but its end has to come clear of it: the
    /// box ends above it once the end is near.
    public double Covered { get => covered; set { if (covered == value) return; var more = value > covered; covered = value; bar.Margin = new Thickness(0, 0, 0, value); Room(Scrolled); if (more) KeepClear(); } }
    private double covered;
    private void Room(double top)
    {
        if (Box.Scroll is not { } scroll) return;
        // Once it is so, it takes more to undo it, or the two could take turns.
        var (rest, now) = (scroll.ExtentHeight - top, Box.Margin.Bottom > 0);
        var end = !sheet.MoreAfter && rest < Seen + covered * (now ? 2 : 1) ? covered : 0;
        if (end == Box.Margin.Bottom) return;
        Box.Margin = new Thickness(0, 0, 0, end);
        Box.UpdateLayout();
    }
    private void ScrollTo(double y, bool still = true)
    {
        Room(Math.Max(0, y));
        Box.Scroll?.ChangeView(null, Math.Max(0, y), null, still);
    }
    /// The line being worked on is never behind the bar: the box itself only sees to it that it is in the box.
    public void KeepClear()
    {
        if (clearing) return;
        clearing = true;
        Later(() =>
        {
            clearing = false;
            if (Box.Scroll is null || IsEmpty || !Holds(Ends.Active)) return;
            var hidden = Foot(In(Ends.Active)).Y - Rise + Tall - Scrolled - Clear;
            // Much further down, and the user has scrolled away from it.
            if (hidden > 0 && hidden < covered + 80) ScrollTo(Scrolled + hidden);
        });
    }
    private bool clearing;
    private static double Larger => Windows11.TextScaleFactor;
    /// From the line the letters stand on up to the top of its row, and the height of what is marked.
    private double Rise => 18 * Larger * Worn.Size / Letters;
    private double Tall => Larger * Worn.Size * Math.Min(23 / Letters, Worn.Apart / 100.0);

    /// The foot of a character of the box's, from the top left of its text.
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
        return Math.Clamp(sheet.First + Last(starts.Length, i => Foot(starts[i]).Y - Rise <= y), 0, Rows.Count - 1);
    }
    /// The beginning of the first line in sight.
    private int Top => sheet.From + starts[Math.Max(0, Last(starts.Length, i => Foot(starts[i]).Y - Rise <= Scrolled))];

    // The scroll bar counts letters, as nobody knows how high the lines are that are not in the box.

    /// Where a line of the box's begins and ends in height.
    private (double From, double To) High(int i) => (Foot(starts[i]).Y - Rise, i + 1 < starts.Length ? Foot(starts[i + 1]).Y - Rise : Foot(text.Length).Y - Rise + Tall);
    private double PlaceAt(double y)
    {
        var i = Math.Max(0, Last(starts.Length, n => Foot(starts[n]).Y - Rise <= y));
        var (from, to) = High(i);
        var end = i + 1 < starts.Length ? starts[i + 1] : text.Length;
        return sheet.From + starts[i] + Math.Clamp((y - from) / Math.Max(1, to - from), 0, 1) * (end - starts[i]);
    }
    private void ShowBar()
    {
        if (dragging || Box.Scroll is null) return;
        var (a, z) = (PlaceAt(Scrolled), PlaceAt(Scrolled + Box.Scroll.ViewportHeight));
        (bar.Maximum, bar.ViewportSize, bar.LargeChange) = (Math.Max(0, Length - (z - a)), z - a, Math.Max(1, z - a));
        bar.Value = !sheet.MoreAfter && Scrolled + Box.Scroll.ViewportHeight >= Box.Scroll.ExtentHeight - 1 ? bar.Maximum : a;
        bar.Visibility = bar.Maximum < 1 ? Visibility.Collapsed : Visibility.Visible;
    }
    private double goal;
    private bool going;
    private void GoTo(double place)
    {
        var line = Line((int)place);
        if (!Near(line) && !Bring(line)) return;
        var i = Math.Clamp(line - sheet.First, 0, starts.Length - 1);
        var part = (place - Start(line)) / Math.Max(1, Start(line + 1) - Start(line));
        Put(() => { var (from, to) = High(i); return from + Math.Clamp(part, 0, 1) * (to - from); });
    }
    /// Whether a line is in the box, and not at an edge of it with more behind.
    private bool Near(int line) => line - sheet.First is var i && i < starts.Length && (i >= 30 || sheet.First == 0) && i >= 0 && (i < starts.Length - 30 || !sheet.MoreAfter);

    /// The height in the pane of the foot of a character.
    public double HeightOf(int at) => Math.Clamp(Foot(Math.Clamp(In(at), 0, text.Length)).Y - Scrolled, 0, ActualHeight);

    /// The character at a point in the box.
    public int CharacterAt(Point p)
    {
        var (x, y) = (p.X + Margins, p.Y + Scrolled);
        var row = Math.Max(0, Last(text.Length + 1, i => Foot(i).Y - Rise <= y));
        var foot = Foot(row).Y;
        return sheet.From + Math.Max(0, Last(row + 1, i => { var at = Foot(i); return at.Y < foot - 2 || at.X <= x; }));
    }

    private int? late;
    /// Go where it was not possible to go while something was on its way.
    public void Settled() { if (late is { } at) Reveal(at); if (unworn) Draw(); }

    /// See that a place is on screen, with some of what comes after it.  It glides only when the text follows the sound.
    public void Reveal(int at, bool always = false, bool glide = false)
    {
        if (Box.Scroll is null) return;
        var there = Near(Line(at));
        late = null;
        if (!there && !Bring(Line(at))) { late = at; return; }
        if (!Holds(at)) return;
        // Another part of the text: there is nothing to glide over.
        if (!there) { Put(() => Foot(In(at)).Y - Rise - Clear * 0.25); return; }
        var y = Foot(In(at)).Y;
        if (always || y - Rise < Scrolled + 10 || y > Scrolled + Clear * 0.75) ScrollTo(y - Rise - Clear * 0.25, still: !(glide && Moves));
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
    public bool? Away => saying is { } word ? !Holds(word.At) || (Foot(In(word.At)).Y is var foot && (foot < Scrolled || foot - Rise > Scrolled + Clear)) : null;

    // ---- what is drawn ----

    private void Dress()
    {
        var all = Box.Document.GetRange(0, text.Length + 1);
        // The box draws only in whole colours, and forgets that they follow the theme.
        all.CharacterFormat.ForegroundColor = ((SolidColorBrush)Theme.Of("RavnInkBrush")).Color;
        // The box says how large its own letters are to it, in points and with what the PC makes larger.
        var (own, name) = (Box.Document.GetDefaultCharacterFormat().Size, Box.Document.GetDefaultCharacterFormat().Name);
        all.CharacterFormat.Size = (float)((own > 0 ? own / Letters : 0.75) * Worn.Size);
        // How high a line of each is by itself, so that they are as far apart whichever it is.
        var (font, high) = Worn.Font switch { "serif" => ("Georgia", 1.136), "typewriter" => ("Consolas", 1.17), _ => (string.IsNullOrEmpty(name) ? "Segoe UI" : name, 1.33) };
        if (all.CharacterFormat.Name != font) all.CharacterFormat.Name = font;
        // What was in the box before may have lent this its style.
        if (all.CharacterFormat.Bold != FormatEffect.Off) all.CharacterFormat.Bold = FormatEffect.Off;
        if (all.CharacterFormat.Italic != FormatEffect.Off) all.CharacterFormat.Italic = FormatEffect.Off;
        if (all.CharacterFormat.Underline != UnderlineType.None) all.CharacterFormat.Underline = UnderlineType.None;
        for (var i = 0; i < starts.Length && sheet.First + i < Rows.Count; i++) if (Rows[sheet.First + i].Looks.Length > 0) Wear(i);
        // Then 14 pixels between the turns, in points.
        all.ParagraphFormat.SetLineSpacing(LineSpacingRule.Multiple, (float)(Worn.Apart / 100.0 / high));
        all.ParagraphFormat.SpaceAfter = 10.5f;
        changed = false;
        Draw();
    }

    /// How the whole text is set.  What was in sight stays there.
    public Dress Worn
    {
        get => worn;
        set
        {
            if (worn == value) return;
            worn = value;
            if (IsEmpty) return;
            var top = Top;
            var height = Foot(In(top)).Y - Rise - Scrolled;
            Box.Document.BatchDisplayUpdates();
            try { Dress(); } finally { Box.Document.ApplyDisplayUpdates(); }
            Put(() => Foot(In(top)).Y - Rise - height);
        }
    }
    private Dress worn = new("plain", 17, 145);

    /// Have the letters of a line in the box look as the core says.  What is typed looks to the box as the letter before it, and to
    /// the core that depends, so what is there is compared, and only what is otherwise is changed.
    private void Wear(int line)
    {
        var (start, looks) = (starts[line], Rows[sheet.First + line].Looks);
        var length = (line + 1 < starts.Length ? starts[line + 1] - 1 : text.Length) - start;
        foreach (var (at, n, bold, italic, under) in Look.Cut(looks, length))
        {
            var now = Box.Document.GetRange(start + at, start + at + n).CharacterFormat;
            FormatEffect On(bool on) => on ? FormatEffect.On : FormatEffect.Off;
            if (now.Bold != On(bold)) now.Bold = On(bold);
            if (now.Italic != On(italic)) now.Italic = On(italic);
            if (now.Underline != (under ? UnderlineType.Single : UnderlineType.None)) now.Underline = under ? UnderlineType.Single : UnderlineType.None;
        }
    }
    private bool unworn;   // there was typing on its way when it was drawn

    /// Draw it once more, when the text has found its place.
    public void Draw()
    {
        if (drawing) return;
        drawing = true;
        Later(() => { drawing = false; Slide(resting: true); Fill(); });
    }

    /// What is drawn moves with the text, and is drawn further on when the text comes near the end of it.
    private void Follow()
    {
        Room(Scrolled);
        shift.Y = -Scrolled;
        ShowBar();
        if (Scrolled < from || Scrolled + Seen > to) Fill();
    }

    private void Fill()
    {
        Room(Scrolled);
        shift.Y = -Scrolled;
        (from, to) = (Scrolled - Seen / 2, Scrolled + Seen * 1.5);
        lines.Children.Clear();
        PlaceSaid();
        PlaceBlock();
        if (Box.Scroll is null || Rows.Count == 0) return;
        // The core may not have said yet how a line that was just made is.
        ShowBar();
        var count = Math.Min(starts.Length, Rows.Count - sheet.First);
        if (count <= 0) return;
        var line = Math.Max(0, Last(count, i => Foot(starts[i]).Y <= from));
        var waves = new StringBuilder();   // under the words the model was unsure of, all of them in one
        var calm = !changed && Calm();
        unworn = !calm;
        var match = Last(found.Count, i => Match(i).From < sheet.From + starts[line]) + 1;
        for (; line < count; line++)
        {
            var (row, start) = (Rows[sheet.First + line], starts[line]);
            var end = line + 1 < starts.Length ? starts[line + 1] - 1 : text.Length;
            // Before anything is asked about where it is: it may wrap otherwise then.
            if (calm) Wear(line);
            var foot = Foot(start).Y;
            if (foot - Rise > to) break;
            if (row.Time.Length > 0) Write(row.Time, 16, foot, 54, 14, Theme.Of("RavnMutedBrush"), false);
            if (row.Name.Length > 0) Write(row.Name, 72, foot, Margins - 82, 14, Theme.Person(row.Who ?? 0), true);
            if (row.Checked) Lay(new Rectangle { Width = 3, Height = Math.Max(Tall, Foot(end).Y - foot + Tall), Fill = Theme.Of("RavnStillBrush") }, 4, foot - Rise);
            foreach (var look in row.Looks) if (look.IsMark && look.At + look.Length <= end - start) foreach (var part in Parts(start + look.At, look.Length))
                Lay(new Border { Width = part.Width, Height = part.Height, Background = Theme.Of(Theme.Mark(look.Style)), BorderBrush = Theme.Of("RavnMatchEdgeBrush"), BorderThickness = new Thickness(0, 0, 0, 2) }, part.X, part.Y);
            foreach (var (at, length) in row.Doubts) if (at + length <= end - start) foreach (var part in Parts(start + at, length))
            {
                waves.Append(CultureInfo.InvariantCulture, $"M{part.X:0.#} {part.Bottom - 1 - from:0.#}q1 -2.5 2 0");
                for (var x = 4.0; x <= part.Width; x += 2) waves.Append("t2 0");
            }
            for (; match < found.Count && Match(match) is var (a, z) && a <= sheet.From + end; match++)
            {
                var now = a == Gone;
                foreach (var part in Parts(In(a), z - a))
                    Lay(new Border { Width = part.Width, Height = part.Height, CornerRadius = new CornerRadius(3), Background = Theme.Of(now ? "RavnNowBrush" : "RavnMatchBrush"), BorderBrush = Theme.Of("RavnMatchEdgeBrush"), BorderThickness = new Thickness(now ? 3 : 1) }, part.X, part.Y);
            }
        }
        if (waves.Length > 0) Lay(Strip.Drawn(waves.ToString(), "RavnDoubtBrush", 1.5), 0, from);
    }

    /// The cursor covers a letter, where letters are commands.  Behind the last one, and in an empty turn, it is the usual line.
    public bool Blocks { get => blocks; set { if (blocks == value) return; blocks = value; PlaceBlock(); } }
    private bool blocks;
    private void PlaceBlock()
    {
        block.Visibility = Visibility.Collapsed;
        if (!blocks || Box.Scroll is null || IsEmpty) return;
        var (a, z) = Ends;
        var at = In(a);
        if (a != z || !Holds(a) || at >= text.Length || text[at] == '\n') return;
        var (foot, end) = (Foot(at), Foot(at + StringInfo.GetNextTextElementLength(text, at)));
        // The last letter of a row is followed by one on the next.
        var wide = end.Y > foot.Y + 2 || end.X <= foot.X ? Larger * Worn.Size / 2 : end.X - foot.X;
        (block.Width, block.Height, block.Background, block.BorderBrush, block.Visibility) = (wide, Tall, Theme.Of("RavnBlockBrush"), Theme.Of("RavnAccentBrush"), Visibility.Visible);
        Canvas.SetLeft(block, foot.X);
        Canvas.SetTop(block, foot.Y - Rise);
    }

    private void PlaceSaid()
    {
        said.Visibility = Visibility.Collapsed;
        if (saying is not { } word || !Holds(word.At) || !Holds(word.At + word.Length) || Box.Scroll is null) return;
        var part = Parts(In(word.At), word.Length).First();
        (said.Width, said.Height, said.Background, said.BorderBrush, said.Visibility) = (part.Width + 4, part.Height, Theme.Of("RavnSaidBrush"), Theme.Of("RavnSaidEdgeBrush"), Visibility.Visible);
        Canvas.SetLeft(said, part.X - 2);
        Canvas.SetTop(said, part.Y);
    }

    /// Where some words are: one place, or the row they begin on, the one they end on, and what lies between.
    private IEnumerable<Rect> Parts(int at, int length)
    {
        var (a, z) = (Foot(at), Foot(at + length));
        Rect On(double foot, double x, double end) => new(x, foot - Rise, Math.Max(2, end - x), Tall);
        if (z.Y <= a.Y + 2) { yield return On(a.Y, a.X, z.X); yield break; }
        var edgeOfText = Margins + Box.ActualWidth - Box.Padding.Right;
        yield return On(a.Y, a.X, edgeOfText);
        var left = Margins + Box.Padding.Left;
        if (z.Y - a.Y > Row * 1.5) yield return new Rect(left, a.Y - Rise + Tall, edgeOfText - left, z.Y - a.Y - Tall);
        yield return On(z.Y, left, z.X);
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
