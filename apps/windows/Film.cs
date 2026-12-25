// The picture of the recording, with its subtitle on it, and the room it has beside the text or above it.
using Microsoft.UI.Input;
using Microsoft.UI.Text;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Documents;
using Microsoft.UI.Xaml.Input;
using Microsoft.UI.Xaml.Media;
using Windows.Foundation;
using Windows.Media.Playback;

namespace Ravn;

/// Something with a pointer of its own.
public sealed partial class Held : Grid
{
    public Held(InputSystemCursorShape shape) { Pointer = shape; Background = new SolidColorBrush(Microsoft.UI.Colors.Transparent); }
    public InputSystemCursorShape Pointer { set => ProtectedCursor = InputSystemCursor.Create(value); }
}

public sealed partial class Film : Grid
{
    private readonly MediaPlayerElement screen = new() { AutoPlay = false, AreTransportControlsEnabled = false, Stretch = Stretch.Uniform, IsHitTestVisible = false, IsTabStop = false };
    private readonly Border frame = new() { CornerRadius = new CornerRadius(12), VerticalAlignment = VerticalAlignment.Top, HorizontalAlignment = HorizontalAlignment.Center };
    private readonly Held touch = new(InputSystemCursorShape.Hand), subtitle = new(InputSystemCursorShape.Hand) { Visibility = Visibility.Collapsed };
    private readonly TextBlock words = new() { Foreground = new SolidColorBrush(Microsoft.UI.Colors.White), TextWrapping = TextWrapping.Wrap, IsTextScaleFactorEnabled = false };
    private double ratio = 16.0 / 9;
    private Point? from;     // where the subtitle was taken hold of
    private int? dragged;

    /// The picture was clicked; and the subtitle was let go at another place.
    public event Action? Clicked;
    public event Action<int>? Put;

    public Film(string name)
    {
        AutomationProperties.SetName(screen, name);
        subtitle.Children.Add(new Border { Child = words, Background = new SolidColorBrush(Windows.UI.Color.FromArgb(0x9E, 0, 0, 0)), CornerRadius = new CornerRadius(4), Padding = new Thickness(8, 2, 8, 3) });
        var all = new Grid();
        foreach (var part in new UIElement[] { screen, touch, subtitle }) all.Children.Add(part);
        frame.Child = all;
        Children.Add(frame);
        SizeChanged += (_, _) => Fit();
        touch.Tapped += (_, _) => Clicked?.Invoke();

        subtitle.PointerPressed += (_, e) =>
        {
            if (!e.GetCurrentPoint(frame).Properties.IsLeftButtonPressed || !subtitle.CapturePointer(e.Pointer)) return;
            from = e.GetCurrentPoint(frame).Position;
            e.Handled = true;
        };
        subtitle.PointerMoved += (_, e) =>
        {
            // Counted from the picture: the subtitle itself moves under the pointer when it goes to another place.
            var p = e.GetCurrentPoint(frame).Position;
            if (from is not { } a || (dragged is null && Math.Abs(p.X - a.X) + Math.Abs(p.Y - a.Y) < 8)) return;
            Stand((dragged = Cue.At(p.X, p.Y, frame.ActualWidth, frame.ActualHeight)).Value);
        };
        subtitle.PointerReleased += (_, e) =>
        {
            if (from is null) return;
            var to = dragged;
            (from, dragged) = (null, null);
            subtitle.ReleasePointerCapture(e.Pointer);
            if (to is { } spot) Put?.Invoke(spot); else Clicked?.Invoke();
        };
        subtitle.PointerCaptureLost += (_, _) => (from, dragged) = (null, null);
    }

    /// Show what this plays, or nothing: then nothing asks for its pictures.
    public void Show(MediaPlayer? of) => screen.SetMediaPlayer(of);
    public double Ratio { set { if (value > 0 && value != ratio) { ratio = value; Fit(); } } }
    /// While it is held, it does not change.
    public bool Dragging => from is not null;

    private void Fit()
    {
        frame.Width = Math.Max(1, Math.Min(ActualWidth, ActualHeight * ratio));
        frame.Height = frame.Width / ratio;
        subtitle.MaxWidth = frame.Width * 0.94;
        subtitle.Margin = new Thickness(frame.Width * 0.03, frame.Height * 0.04, frame.Width * 0.03, frame.Height * 0.04);
        // As large as subtitles usually are for the picture.
        words.FontSize = Math.Max(9, frame.Height / 18);
    }

    public void Say(Cue? cue)
    {
        subtitle.Visibility = cue is null ? Visibility.Collapsed : Visibility.Visible;
        if (cue is null) return;
        words.Inlines.Clear();
        foreach (var (text, bold, italic, under) in cue.Runs())
            words.Inlines.Add(new Run { Text = text, FontWeight = bold ? FontWeights.Bold : FontWeights.Normal, FontStyle = italic ? Windows.UI.Text.FontStyle.Italic : Windows.UI.Text.FontStyle.Normal,
                TextDecorations = under ? Windows.UI.Text.TextDecorations.Underline : Windows.UI.Text.TextDecorations.None });
        Stand(cue.Spot);
    }
    private void Stand(int spot)
    {
        var (across, up) = Cue.Where(spot);
        subtitle.HorizontalAlignment = new[] { HorizontalAlignment.Left, HorizontalAlignment.Center, HorizontalAlignment.Right }[across];
        subtitle.VerticalAlignment = new[] { VerticalAlignment.Bottom, VerticalAlignment.Center, VerticalAlignment.Top }[up];
        words.TextAlignment = new[] { TextAlignment.Left, TextAlignment.Center, TextAlignment.Right }[across];
    }
}

/// The text, and the picture to the right of it, or above it where the window is narrow.  The edge between them can be dragged.
public sealed partial class Stage : Grid
{
    private const double Usual = 0.4;
    private readonly FrameworkElement text;
    private readonly Film film;
    private readonly Held edge = new(InputSystemCursorShape.SizeWestEast);
    private double share = Usual;
    private bool shown, above, held;

    public Stage(FrameworkElement text, Film film)
    {
        (this.text, this.film) = (text, film);
        for (var i = 0; i < 3; i++) { ColumnDefinitions.Add(new ColumnDefinition()); RowDefinitions.Add(new RowDefinition()); }
        foreach (var part in new FrameworkElement[] { text, edge, film }) Children.Add(part);
        SizeChanged += (_, _) => Lay();
        edge.PointerPressed += (_, e) => { held = edge.CapturePointer(e.Pointer); e.Handled = true; };
        edge.PointerMoved += (_, e) =>
        {
            if (!held) return;
            var p = e.GetCurrentPoint(this).Position;
            share = above ? p.Y / Math.Max(1, ActualHeight) : 1 - p.X / Math.Max(1, ActualWidth);
            Lay();
        };
        edge.PointerReleased += (_, e) => { held = false; edge.ReleasePointerCapture(e.Pointer); };
        edge.PointerCaptureLost += (_, _) => held = false;
        Lay();
    }

    public bool Shown { get => shown; set { if (shown == value) return; shown = value; Lay(); } }

    private void Lay()
    {
        var narrow = ActualWidth < 900;
        // Where the edge was dragged to was for the other way round.
        if (narrow != above) (above, share) = (narrow, Usual);
        edge.Pointer = above ? InputSystemCursorShape.SizeNorthSouth : InputSystemCursorShape.SizeWestEast;
        edge.Visibility = film.Visibility = shown ? Visibility.Visible : Visibility.Collapsed;
        var (star, none, gap) = (new GridLength(1, GridUnitType.Star), new GridLength(0), new GridLength(shown ? 12 : 0));
        // As large as it was dragged to, but never so small that nothing is seen, nor so large that the text has no room.
        var (all, least, forText) = above ? (ActualHeight, 150, 240) : (ActualWidth, 320, 420);
        var size = shown ? new GridLength(Math.Clamp(all * share, least, Math.Max(least, all - forText))) : none;
        var (across, down) = above ? (new[] { star, none, none }, new[] { size, gap, star }) : (new[] { star, gap, size }, new[] { star, none, none });
        for (var i = 0; i < 3; i++) (ColumnDefinitions[i].Width, RowDefinitions[i].Height) = (across[i], down[i]);
        void At(FrameworkElement what, int place) { SetColumn(what, above ? 0 : place); SetRow(what, above ? place : 0); }
        At(text, above ? 2 : 0); At(edge, 1); At(film, above ? 0 : 2);
        film.Margin = above ? new Thickness(16, 16, 16, 0) : new Thickness(0, 16, 16, 8);
    }
}
