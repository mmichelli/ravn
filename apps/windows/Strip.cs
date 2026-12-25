// The sound close by: some seconds of it, with the playhead in the middle.  Click to go there, take hold of it and pull,
// or turn the wheel to see more or less of it.
//
// The bars are drawn once for a good way to both sides, and then only moved: nothing is made anew for each picture.
using Microsoft.UI.Input;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Input;
using Microsoft.UI.Xaml.Markup;
using Microsoft.UI.Xaml.Media;
using Microsoft.UI.Xaml.Shapes;
using Windows.Foundation;
using Path = Microsoft.UI.Xaml.Shapes.Path;

namespace Ravn;

public sealed partial class Strip : Grid
{
    private readonly Canvas bars = new() { IsHitTestVisible = false };
    private readonly TranslateTransform shift = new();
    private readonly Rectangle head = new() { Width = 1.5, HorizontalAlignment = HorizontalAlignment.Center, IsHitTestVisible = false };
    private Waves waves = new();
    private double span = 20, now, drawnAt, duration;
    private int first, end;   // the bars that are drawn
    private (double From, double To)? word;
    private Path? said;
    private (double X, double Time)? held;   // where it was taken hold of
    private bool pulled;

    /// The user wants to be at a time.
    public event Action<double>? Go;

    public Strip()
    {
        Height = 32;
        Background = new SolidColorBrush(Microsoft.UI.Colors.Transparent);
        ProtectedCursor = InputSystemCursor.Create(InputSystemCursorShape.Hand);
        bars.RenderTransform = shift;
        Children.Add(bars);
        Children.Add(head);
        SizeChanged += (_, e) => { Clip = new RectangleGeometry { Rect = new Rect(0, 0, e.NewSize.Width, e.NewSize.Height) }; Fill(); };
        ActualThemeChanged += (_, _) => Fill();

        PointerPressed += (_, e) =>
        {
            if (!e.GetCurrentPoint(this).Properties.IsLeftButtonPressed || !CapturePointer(e.Pointer)) return;
            (held, pulled) = ((e.GetCurrentPoint(this).Position.X, now), false);
            e.Handled = true;
        };
        PointerMoved += (_, e) =>
        {
            if (held is not { } from) return;
            var by = e.GetCurrentPoint(this).Position.X - from.X;
            if (!pulled && Math.Abs(by) <= 4) return;
            pulled = true;
            Move(Within(from.Time - by * APixel));
        };
        PointerReleased += (_, e) =>
        {
            if (held is null) return;
            var to = pulled ? now : Within(now + (e.GetCurrentPoint(this).Position.X - ActualWidth / 2) * APixel);
            held = null;
            ReleasePointerCapture(e.Pointer);
            Go?.Invoke(to);
        };
        PointerCaptureLost += (_, _) => held = null;
        PointerWheelChanged += (_, e) =>
        {
            span = Math.Clamp(span * Math.Pow(1.15, -e.GetCurrentPoint(this).Properties.MouseWheelDelta / 120.0), 4, 120);
            e.Handled = true;
            Fill();
        };
    }

    private double APixel => span / Math.Max(1, ActualWidth);
    /// How many seconds a bar is.
    private double Each => APixel * Waves.Step;
    private double Within(double time) => Math.Clamp(time, 0, duration);

    /// What is known of the sound, and how long the recording is.
    public void Show(Waves of, double seconds)
    {
        // Told with each letter that is typed, but there is seldom anything new to draw.
        if (shown == (of, of.Seconds, of.Done, seconds)) return;
        shown = (of, of.Seconds, of.Done, seconds);
        (waves, duration) = (of, seconds);
        Fill();
    }
    private (Waves, double, bool, double) shown;

    /// Where the sound is.  While the user holds it, it is where the user has pulled it.
    public double Now { get => now; set { if (!pulled || held is null) Move(value); } }

    /// When the word being said begins and ends.
    public (double From, double To)? Word { get => word; set { if (word == value) return; word = value; FillWord(); } }

    private void Move(double to)
    {
        now = to;
        if (Math.Abs(now - drawnAt) > span / 2) Fill(); else Place();
    }

    /// On a whole pixel of the screen, or the bars would blur.
    private void Place()
    {
        var scale = XamlRoot?.RasterizationScale ?? 1;
        shift.X = Math.Round((ActualWidth / 2 + (first - now / Each) * Waves.Step) * scale) / scale;
    }

    private void Fill()
    {
        bars.Children.Clear();
        said = null;
        if (ActualWidth < 1) return;
        drawnAt = now;
        (first, end) = ((int)Math.Max(0, (now - span) / Each), (int)Math.Ceiling(Math.Min(now + span, duration) / Each));
        if (Lines(first, end, "RavnStillBrush") is { } all) bars.Children.Add(all);
        head.Fill = Theme.Of("RavnInkBrush");
        FillWord();
        Place();
    }

    private void FillWord()
    {
        if (said is not null) bars.Children.Remove(said);
        said = null;
        if (word is not { } w || ActualWidth < 1) return;
        var from = Math.Max(first, (int)(w.From / Each));
        said = Lines(from, Math.Min(end, (int)Math.Ceiling(w.To / Each)), "RavnAccentBrush");
        if (said is null) return;
        Canvas.SetLeft(said, (from - first) * Waves.Step);
        bars.Children.Add(said);
    }

    private Path? Lines(int from, int to, string brush) => to <= from ? null : Drawn(waves.Bars(Each, from, to, ActualHeight), brush, 2);

    /// Lines from their short form, as one thing to draw.
    public static Path Drawn(string lines, string brush, double thick)
    {
        var path = (Path)XamlReader.Load($"<Path xmlns=\"http://schemas.microsoft.com/winfx/2006/xaml/presentation\" Data=\"{lines}\" />");
        (path.Stroke, path.StrokeThickness) = (Theme.Of(brush), thick);
        return path;
    }
}

/// The whole recording: a line along the top of the player.  Its handle shows when it is pointed at or has the keyboard.
public sealed partial class Whole : Slider
{
    private UIElement? thumb;
    private bool over;

    public Whole()
    {
        (Style, Margin) = (Theme.Style("RavnWhole"), new Thickness(0, -6, 0, 0));
        (Minimum, Maximum, StepFrequency, SmallChange, LargeChange, IsThumbToolTipEnabled, AllowFocusOnInteraction) = (0, 1, 0.1, 5, 30, false, false);
        PointerEntered += (_, _) => { over = true; Handle(); };
        PointerExited += (_, _) => { over = false; Handle(); };
        GotFocus += (_, _) => Handle();
        LostFocus += (_, _) => Handle();
    }
    protected override void OnApplyTemplate() { base.OnApplyTemplate(); thumb = GetTemplateChild("HorizontalThumb") as UIElement; Handle(); }
    private void Handle() { if (thumb is not null) thumb.Opacity = over || FocusState == FocusState.Keyboard ? 1 : 0; }
}
