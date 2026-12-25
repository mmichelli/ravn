// What stands low over the text: the bar with what plays it, and above it the cards, one at a time.  Also the picture beside the text.
using System.Text.Json.Nodes;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Controls.Primitives;
using Microsoft.UI.Xaml.Input;
using Microsoft.UI.Xaml.Media;

namespace Ravn;

public sealed partial class MainWindow
{
    private readonly StackPanel low = new() { Spacing = 8, MaxWidth = 760, Visibility = Visibility.Collapsed };
    private readonly Border timing = Card(new Thickness(12, 8, 8, 8)), style = Card(new Thickness(12, 8, 12, 8)), picked = Card(new Thickness(8, 4, 8, 4));
    private readonly TextBlock tie = Quiet("", 14), sized = Figures("17");
    private readonly List<(ToggleButton Button, string Font)> fonts = new();
    private readonly List<(ToggleButton Button, int Apart)> aparts = new();
    private readonly DispatcherTimer rest = new() { Interval = TimeSpan.FromMilliseconds(250) };
    private bool narrow;

    /// What floats is one card: raised, a soft shadow, a hairline.
    private static Border Card(Thickness padding) => new() { Style = Theme.Style("RavnCard"), Padding = padding, Visibility = Visibility.Collapsed, Shadow = new ThemeShadow(), Translation = new System.Numerics.Vector3(0, 0, 24) };
    private static StackPanel Row(double spacing, params UIElement[] parts)
    {
        var row = new StackPanel { Orientation = Orientation.Horizontal, Spacing = spacing };
        foreach (var part in parts) row.Children.Add(part);
        return row;
    }

    private void BuildBar()
    {
        play = Icon("\uE768", "Play (Tab)", Toggle);
        (play.Style, play.Width, play.Height, play.CornerRadius) = (Accent, 40, 40, new CornerRadius(20));
        play.ClearValue(Control.BackgroundProperty);
        place.ValueChanged += (_, e) => { if (moving) return; Seek(e.NewValue); GoToSound(); };
        near.Go += to => { Seek(to); GoToSound(); };
        var (back, on, slower, faster) = (Icon("\uEB9E", "Back 5 seconds", "back"), Icon("\uEB9D", "Forward 5 seconds", "on"), Icon("\uE738", "Slower", "slower"), Icon("\uE710", "Faster", "faster"));
        var letters = Icon("", "Text style", "style");
        letters.Content = new TextBlock { Text = "Aa", FontSize = 15 };
        var row = Beside(new Grid { ColumnSpacing = 4, MinHeight = 40 }, 4, back, play, on, time, near, length, slower, speed, faster, Icon("\uE73E", "Checked to here", "checked"), letters);
        var card = Card(new Thickness(8, 7, 8, 5));
        (card.Child, card.Visibility) = (row, Visibility.Visible);
        // The whole recording is a line along the edge of the card, from corner to corner: its handle may stand out over it.
        (place.VerticalAlignment, place.Margin) = (VerticalAlignment.Top, new Thickness(12, -5, 12, 0));
        var bar = new Grid();
        bar.Children.Add(card);
        bar.Children.Add(place);
        BuildTiming();
        BuildStyle();
        foreach (var part in new FrameworkElement[] { timing, style, picked, bar }) low.Children.Add(part);
        low.SizeChanged += (_, e) => pane.Covered = e.NewSize.Height + foot.Margin.Bottom + 10;
        // A narrow window gives up what is on the keyboard anyway.
        edit.SizeChanged += (_, e) =>
        {
            narrow = e.NewSize.Width < 640;
            foreach (var part in new FrameworkElement[] { back, on, length, slower, faster }) part.Visibility = narrow ? Visibility.Collapsed : Visibility.Visible;
            undo.Visibility = redo.Visibility = e.NewSize.Width < 560 ? Visibility.Collapsed : Visibility.Visible;
            ShowDoubts();
        };
    }

    // ---- the cards ----

    /// One at a time, or none.
    private void ShowCard(Border? card)
    {
        foreach (var c in new[] { timing, style, picked }) c.Visibility = c == card ? Visibility.Visible : Visibility.Collapsed;
        pane.Box.Focus(FocusState.Programmatic);
        pane.KeepClear();
    }

    /// Something is selected, or no longer: the buttons that style it come and go.  Not while finding or timing, which select too.
    private void PickedUp()
    {
        if (!IsOpen || composing) return;
        var focus = FocusManager.GetFocusedElement(root.XamlRoot) as DependencyObject;
        var within = focus;
        while (within is not null && within != picked) within = VisualTreeHelper.GetParent(within);
        var on = pane.Selected is var (from, to) && from < to && (ReferenceEquals(focus, pane.Box) || within is not null) && !IsShown(finding) && !IsShown(timing);
        if (on == IsShown(picked)) return;
        picked.Visibility = on ? Visibility.Visible : Visibility.Collapsed;
        if (on) style.Visibility = Visibility.Collapsed;
    }

    private void BuildTiming()
    {
        var now = Worded("Sync", () => Do("said-now"));
        now.Style = Accent;
        var steps = Row(4);
        foreach (var (label, by, tip) in new[] { ("−1 s", -1.0, "Earlier"), ("−0.1 s", -0.1, "Earlier"), ("+0.1 s", 0.1, "Later"), ("+1 s", 1.0, "Later") }) steps.Children.Add(Worded(label, () => MoveTimes(by), tip));
        var all = Worded("Auto-sync", () => Do("fit"));
        var shut = Icon("\uE711", "Close (Esc)", () => ShowCard(null), needsText: false);
        var card = Beside(new Grid { ColumnSpacing = 8, RowSpacing = 8 }, 3, now, steps, all, tie, shut);
        timing.Child = card;
        tie.HorizontalAlignment = HorizontalAlignment.Right;
        TwoRows(card, steps, 1, 0, 5);
    }

    private void ShowTiming()
    {
        if (IsShown(timing)) { ShowCard(null); return; }
        if (state?["not_timed"]?.GetValue<string>() is { } why) { Toast(why); return; }
        if (IsShown(finding)) HideFind();
        ShowCard(timing);
    }
    private void SaidNow() => At("tie", () => new JsonObject { ["at"] = pane.Cursor, ["time"] = player?.Time ?? 0 });
    /// Those of the turns that are selected, or all.
    private void MoveTimes(double by) => At("shift", () =>
    {
        var with = new JsonObject { ["time"] = by };
        if (pane.Selected is var (from, to) && from < to) (with["from"], with["to"]) = (from, to);
        return with;
    });
    private void ShowPins()
    {
        var pins = state?["pins"]?.AsArray().Select(p => p!.GetValue<double>()).Order().ToList() ?? new();
        tie.Text = pins.Count switch { 0 => "", 1 => T("Synced at {time}", ("time", Clock(pins[0]))), _ => T("Synced at {a} and {b}", ("a", Clock(pins[0])), ("b", Clock(pins[1]))) };
    }

    private void BuildStyle()
    {
        var buttons = Row(4, Icon("\uE8DD", "Bold", "bold"), Icon("\uE8DB", "Italic", "italic"), Icon("\uE8DC", "Underline", "underline"));
        foreach (var (tip, colour) in new[] { ("Highlight yellow", "yellow"), ("Highlight green", "green"), ("Highlight blue", "blue") })
        {
            var b = Icon("", tip, "mark-" + colour);
            b.Content = new Border { Width = 18, Height = 18, CornerRadius = new CornerRadius(6), Background = Theme.Swatch(colour) };
            buttons.Children.Add(b);
        }
        buttons.Children.Add(Icon("\uE75C", "Clear formatting", "plain"));
        (picked.Child, picked.HorizontalAlignment) = (buttons, HorizontalAlignment.Center);

        ToggleButton Choice(string label, Action run)
        {
            var b = new ToggleButton { Content = T(label), AllowFocusOnInteraction = false };
            b.Click += (_, _) => run();
            return b;
        }
        foreach (var (label, font, name) in new[] { ("Sans", "plain", ""), ("Serif", "serif", "Georgia"), ("Mono", "typewriter", "Consolas") })
        {
            var b = Choice(label, () => Dressed(d => d with { Font = font }));
            if (name.Length > 0) b.FontFamily = new FontFamily(name);
            fonts.Add((b, font));
        }
        foreach (var (label, apart) in new[] { ("Tight", 125), ("Normal", 145), ("Loose", 175) })
        {
            var b = Choice(label, () => Dressed(d => d with { Apart = apart }));
            ToolTipService.SetToolTip(b, T("Line spacing"));
            aparts.Add((b, apart));
        }
        (sized.MinWidth, sized.TextAlignment) = (24, TextAlignment.Center);
        var (first, size, last) = (Row(4, fonts.Select(f => (UIElement)f.Button).ToArray()), Row(0, Icon("\uE738", "Smaller text", "smaller"), sized, Icon("\uE710", "Larger text", "larger")), Row(4, aparts.Select(a => (UIElement)a.Button).ToArray()));
        style.Child = Beside(new Grid { ColumnSpacing = 16, RowSpacing = 8, HorizontalAlignment = HorizontalAlignment.Center }, -1, first, size, last);
        TwoRows((Grid)style.Child, last, 2, 0, 2);
    }

    /// Two rows where there is no room for one: a part of it goes to the second.
    private void TwoRows(Grid card, FrameworkElement part, int column, int under, int wide)
    {
        for (var i = 0; i < 2; i++) card.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        low.SizeChanged += (_, e) =>
        {
            var tight = e.NewSize.Width < 640;
            Grid.SetRow(part, tight ? 1 : 0);
            Grid.SetColumn(part, tight ? under : column);
            Grid.SetColumnSpan(part, tight ? wide : 1);
        };
    }

    /// The same style again takes it away; with nothing selected it is the word there.  The core sees to both.
    private void GiveStyle(string which) => At("style", () => new JsonObject { ["from"] = pane.Selected.From, ["to"] = pane.Selected.To, ["text"] = which });

    /// Set the whole text otherwise.  It is worn at once, so that the next press goes on from there.
    private void Dressed(Func<Dress, Dress> how)
    {
        var to = how(pane.Worn);
        Ask("dress", new JsonObject { ["dress"] = new JsonObject { ["font"] = to.Font, ["size"] = to.Size, ["apart"] = to.Apart } });
        ShowDress(pane.Worn);
    }
    private void ShowDress(JsonNode? said) { if (said is not null) ShowDress(new Dress(said["font"]!.GetValue<string>(), said["size"]!.GetValue<int>(), said["apart"]!.GetValue<int>())); }
    private void ShowDress(Dress now)
    {
        pane.Worn = now;
        sized.Text = now.Size.ToString();
        foreach (var (b, font) in fonts) b.IsChecked = font == now.Font;
        foreach (var (b, apart) in aparts) b.IsChecked = apart == now.Apart;
    }

    // ---- the picture ----

    /// A text from elsewhere, whose times are not known.
    private bool Untimed => pane.Rows.Count == 0 || pane.Rows[0].Time.Length == 0;
    private bool cueStale = true, askingCue;
    private Cue? cue;
    private double cueFrom;
    private int? cuePlace;    // where in the text what it says begins

    private void ShowFilm()
    {
        if (player is null) return;
        stage.Shown = IsOpen && video && player.HasPicture;
        film.Ratio = player.Ratio;
        if (shownFilm != stage.Shown) film.Show((shownFilm = stage.Shown) ? player.Media : null);
        player.Looked = video;
        showSaid = cueStale = true;
    }
    private bool shownFilm;
    private void ShowVideo()
    {
        video = !video;
        Ask("settings", new JsonObject { ["video"] = video });
        ShowFilm();
    }
    private void ShowSubtitles()
    {
        subtitles = !subtitles;
        Ask("settings", new JsonObject { ["subtitles"] = subtitles });
        showSaid = cueStale = true;
    }

    /// What is being said, on the picture, as the subtitle files will have it.  `place` is the word: another can begin only with another word.
    private void ShowSubtitle(double at, int? place)
    {
        if (!stage.Shown || !subtitles || Untimed) { if (cue is not null) film.Say(cue = null); cueStale = true; return; }
        if (film.Dragging || askingCue) return;
        if (!cueStale && (cue is { } now ? at >= cueFrom && at < now.Until : place == cuePlace)) return;
        (cueStale, askingCue) = (false, true);
        Ask("subtitle", new JsonObject { ["time"] = at }, said =>
        {
            askingCue = false;
            if (film.Dragging) { cueStale = true; return; }
            cue = said["subtitle"] is { } s ? new Cue(s["lines"]!.GetValue<string>(), s["spot"]!.GetValue<int>(), s["until"]!.GetValue<double>()) : null;
            (cueFrom, cuePlace) = (at, place);
            film.Say(cue);
        });
    }

    /// The subtitles of the turn that is shown stand here; those of all that are selected, when it is one of them.
    private void PutSubtitle(int spot)
    {
        if (cuePlace is not { } place) { film.Say(cue); return; }
        At("put", () =>
        {
            var ((from, to), line) = (pane.Selected, pane.Line(place));
            if (from == to || line < pane.Line(from) || line > pane.Line(to)) (from, to) = (place, place);
            return new JsonObject { ["from"] = from, ["to"] = to, ["spot"] = spot };
        });
    }
    /// One step across or up, for the turn the cursor is in or those that are selected.
    private void MoveSubtitle(int across, int up)
    {
        if (!stage.Shown || Untimed) return;
        At("put", () =>
        {
            var (from, to) = pane.Selected;
            var line = pane.Line(from);
            return new JsonObject { ["from"] = from, ["to"] = to, ["spot"] = Cue.Step(line < pane.Rows.Count ? pane.Rows[line].Spot : 0, across, up) };
        });
    }
}
