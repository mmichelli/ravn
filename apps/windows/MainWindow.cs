// The window: a start page, and the transcript with what plays it.  It draws what the core tells it, and
// does what the Linux window does (crates/gtk/src/window.rs), with the same keys.
using System.Text.Json.Nodes;
using System.Text.RegularExpressions;
using Microsoft.UI.Input;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Automation.Peers;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Controls.Primitives;
using Microsoft.UI.Xaml.Documents;
using Microsoft.UI.Xaml.Input;
using Microsoft.UI.Xaml.Media;
using Microsoft.UI.Xaml.Media.Animation;
using Microsoft.Windows.AppLifecycle;
using Windows.ApplicationModel.DataTransfer;
using Windows.Storage;
using Windows.System;

namespace Ravn;

public sealed partial class MainWindow : Window, IHanded
{
    private readonly Grid root = new();
    private readonly TextPane pane;
    private readonly TextBlock title = new() { Text = "Ravn", FontSize = 14, FontWeight = Microsoft.UI.Text.FontWeights.SemiBold, HorizontalAlignment = HorizontalAlignment.Center, TextTrimming = TextTrimming.CharacterEllipsis };
    private readonly StackPanel recent = new() { Spacing = 4 };
    private readonly ScrollViewer start = new();
    private readonly Grid edit = new() { Visibility = Visibility.Collapsed };
    private readonly InfoBar banner = new() { IsOpen = false, IsClosable = false, Severity = InfoBarSeverity.Informational };
    private readonly ProgressBar progress = new() { Maximum = 1, Visibility = Visibility.Collapsed, VerticalAlignment = VerticalAlignment.Top };
    private readonly StackPanel finding = new() { Visibility = Visibility.Collapsed, Spacing = 8, MaxWidth = 720, Padding = new Thickness(12, 4, 12, 8) };
    private readonly StackPanel also = new() { Orientation = Orientation.Horizontal, Spacing = 8, Visibility = Visibility.Collapsed };
    private readonly Grid replacing = new() { ColumnSpacing = 8 };
    private readonly TextBox findText = new(), withText = new();
    private readonly TextBlock count = Quiet("", 14), time = Figures("0:00"), length = Figures(""), speed = Figures("1.0×"), note = Quiet("", 14);
    private readonly CheckBox whole = new() { MinWidth = 0 };
    private readonly Whole place = new();
    private readonly Strip near = new() { VerticalAlignment = VerticalAlignment.Center, Visibility = Visibility.Collapsed };
    private readonly Border toast = new() { Visibility = Visibility.Collapsed, Padding = new Thickness(16, 8, 8, 8),
        HorizontalAlignment = HorizontalAlignment.Center, MaxWidth = 640 };
    /// What lies over the text, or the start page: under each other, and never over the bar, which is the lowest.
    private readonly StackPanel foot = new() { Spacing = 8, VerticalAlignment = VerticalAlignment.Bottom, Margin = new Thickness(12, 0, 12, 14) };
    private readonly Grid page = new();
    private Button play = null!, follow = null!, undo = null!, redo = null!, doubt = null!, openButton = null!;
    private Film film = null!;
    private Stage stage = null!;
    private readonly List<Control> forText = new();   // what can be used only when there is a text

    private readonly Player? player;
    private bool following = true, moving, asked, showSaid, goThere, away, flowing, mayClose;
    private int closingId;
    private string? sound;   // the recording that is loaded
    private JsonNode? hello;
    private readonly Dictionary<string, string> words = new();
    private double stepBack = 1.5;
    private bool clickGoes = true, video = true, subtitles = true;
    private readonly DispatcherTimer clock = new() { Interval = TimeSpan.FromMilliseconds(40) }, quiet = new();
    private AppInstance? mine;

    /// A text in the user's language, as the core has it, with each `{name}` in it filled in.
    private string T(string text, params (string Name, object Value)[] with)
    {
        var said = words.GetValueOrDefault(text, text);
        return with.Length == 0 ? said : Regex.Replace(said, @"\{(\w+)\}", m => with.FirstOrDefault(w => w.Name == m.Groups[1].Value) is { Name: not null } found ? found.Value.ToString()! : m.Value);
    }

    /// Where a window of this size stands, all of it on the screen: Windows counts in the screen's own dots, and puts it where part of
    /// it may be outside.
    private Windows.Graphics.RectInt32 OnScreen(int width, int height)
    {
        var dots = GetDpiForWindow(WinRT.Interop.WindowNative.GetWindowHandle(this)) / 96.0;
        var room = Microsoft.UI.Windowing.DisplayArea.GetFromWindowId(AppWindow.Id, Microsoft.UI.Windowing.DisplayAreaFallback.Nearest).WorkArea;
        var (wide, tall) = (Math.Min((int)(width * dots), room.Width), Math.Min((int)(height * dots), room.Height));
        var at = AppWindow.Position;
        return new(Math.Clamp(at.X, room.X, room.X + room.Width - wide), Math.Clamp(at.Y, room.Y, room.Y + room.Height - tall), wide, tall);
    }
    [System.Runtime.InteropServices.DllImport("user32.dll")] private static extern uint GetDpiForWindow(IntPtr window);

    public MainWindow(string? file)
    {
        Title = "Ravn";
        hands = new Hands(this);
        pane = new TextPane(sheet) { Still = () => { Look(); return sheet.Settled && !composing; }, Calm = () => sheet.Settled && !composing };
        Content = root;
        SystemBackdrop = new MicaBackdrop();
        root.Style = Theme.Style("RavnGround");
        AppWindow.MoveAndResize(OnScreen(1100, 820));
        var icon = Path.Combine(AppContext.BaseDirectory, "ravn.ico");
        if (File.Exists(icon)) AppWindow.SetIcon(icon);
        try { player = new Player(DispatcherQueue); } catch (Exception e) { App.Note(e); }
        if (player is not null)
        {
            player.Pictured += ShowFilm;
            player.Ended += whole =>
            {
                ShowPlay();
                if (whole) return;
                ShowFilm();
                Toast(T("This computer cannot play the recording. The text can still be corrected."));
            };
        }

        // The words come from the core, so the page is made when it has answered.
        var begun = Start(said =>
        {
            if (hello is not null) return;
            hello = said.DeepClone();
            foreach (var (english, shown) in said["words"]!.AsObject()) words[english] = shown!.GetValue<string>();
            var set = said["settings"];
            stepBack = set?["step_back"]?.GetValue<double>() ?? stepBack;
            (clickGoes, video, subtitles) = (set?["click_goes"]?.GetValue<bool>() ?? true, set?["video"]?.GetValue<bool>() ?? true, set?["subtitles"]?.GetValue<bool>() ?? true);
            Build();
            ReadKeys();
            if (file is not null) Open(file);
            Demo();
        });
        if (!begun) { Build(); root.Loaded += (_, _) => Banner(T("A part of Ravn is missing, or something has blocked it. Install Ravn again."), null); }

        AppWindow.Closing += (_, e) => { if (mayClose || service is null || !IsOpen) return; e.Cancel = true; Leave(lose: false); };
        Closed += (_, _) => { clock.Stop(); Flow(false); quiet.Stop(); soon.Stop(); rest.Stop(); player?.Close(); service?.Close(); mine?.UnregisterKey(); };
    }

    // ---- how it is made ----

    private static TextBlock Quiet(string text, double size) => new() { Text = text, FontSize = size, Style = Theme.Style("RavnQuiet"), VerticalAlignment = VerticalAlignment.Center, TextTrimming = TextTrimming.CharacterEllipsis };
    private static TextBlock Figures(string text) { var t = Quiet(text, 14); t.MinWidth = 44; Typography.SetNumeralAlignment(t, FontNumeralAlignment.Tabular); return t; }

    /// A button with only a picture on it: its tip is also its name.  Clicking it leaves the cursor in the text.
    private Button Icon(string glyph, string tip, Action run, bool needsText = true)
    {
        var b = new Button { Content = new FontIcon { Glyph = glyph, FontSize = 16 }, Width = 40, Height = 34, Padding = new Thickness(0), Background = new SolidColorBrush(Microsoft.UI.Colors.Transparent),
            BorderThickness = new Thickness(0), AllowFocusOnInteraction = false };
        Name(b, T(tip));
        b.Click += (_, _) => run();
        if (needsText) forText.Add(b);
        return b;
    }
    /// One that does something from the list of actions: its tip has the key.
    private Button Icon(string glyph, string tip, string id, bool needsText = true) { var b = Icon(glyph, tip, () => Do(id), needsText); Tip(b, T(tip), id); return b; }
    private Button Worded(string text, Action run, string? tip = null)
    {
        var b = new Button { Content = T(text), AllowFocusOnInteraction = false };
        if (tip is not null) ToolTipService.SetToolTip(b, T(tip));
        b.Click += (_, _) => run();
        return b;
    }
    private static void Name(FrameworkElement what, string name) { ToolTipService.SetToolTip(what, name); AutomationProperties.SetName(what, name); }
    private static Style Accent => Theme.Style("AccentButtonStyle");
    /// Parts beside each other: each as wide as it needs, but for the one at `wide`.
    private static Grid Beside(Grid grid, int wide, params FrameworkElement[] parts)
    {
        for (var i = 0; i < parts.Length; i++)
        {
            grid.ColumnDefinitions.Add(new ColumnDefinition { Width = i == wide ? new GridLength(1, GridUnitType.Star) : GridLength.Auto });
            Grid.SetColumn(parts[i], i);
            grid.Children.Add(parts[i]);
        }
        return grid;
    }
    /// Parts under each other, with the one at `tall` taking what is left.
    private static void Stack(Grid grid, int tall, params FrameworkElement[] parts)
    {
        for (var i = 0; i < parts.Length; i++)
        {
            grid.RowDefinitions.Add(new RowDefinition { Height = i == tall ? new GridLength(1, GridUnitType.Star) : GridLength.Auto });
            Grid.SetRow(parts[i], i);
            grid.Children.Add(parts[i]);
        }
    }

    private void Build()
    {
        ExtendsContentIntoTitleBar = true;
        AppWindow.TitleBar.PreferredHeightOption = Microsoft.UI.Windowing.TitleBarHeightOption.Tall;
        // The name is what the window is moved by, with what Ravn is doing under it; the buttons beside it are buttons.
        var bar = new Grid { Background = new SolidColorBrush(Microsoft.UI.Colors.Transparent), MinWidth = 48 };
        var called = new StackPanel { VerticalAlignment = VerticalAlignment.Center };
        (note.HorizontalAlignment, note.Visibility) = (HorizontalAlignment.Center, Visibility.Collapsed);
        called.Children.Add(title);
        called.Children.Add(note);
        bar.Children.Add(called);

        var menu = new MenuFlyout();
        void Item(string text, string id, bool needsText = true, Action? run = null) => Add(new MenuFlyoutItem(), text, id, needsText, run);
        void Add(MenuFlyoutItem item, string text, string id, bool needsText = true, Action? run = null)
        {
            item.Text = T(text);
            item.Click += (_, _) => { if (run is not null) run(); else Do(id); };
            if (needsText) forText.Add(item);
            keyed.Add(() => item.KeyboardAcceleratorTextOverride = KeyOf(id));
            menu.Items.Add(item);
        }
        Item("Show all commands", "palette", needsText: false);
        Item("Import a transcript…", "import", needsText: false);
        menu.Items.Add(new MenuFlyoutSeparator());
        Item("Find and replace", "replace");
        Item("Speaker", "", run: WhoAtCursor);
        Item("Copy as a quote", "quote");
        Item("Text style", "style");
        menu.Items.Add(new MenuFlyoutSeparator());
        Item("Timing", "timing");
        Item("Find the time of each word", "fit");
        Item("Change recording…", "another");
        var shows = new ToggleMenuFlyoutItem();
        Add(shows, "Show the video", "video");
        menu.Opening += (_, _) => shows.IsChecked = video;
        Item("Earlier versions", "earlier");
        menu.Items.Add(new MenuFlyoutSeparator());
        Item("Settings", "settings", needsText: false);
        Item("Keyboard shortcuts", "keys", needsText: false);
        Item("About Ravn", "about", needsText: false);
        var more = Icon("\uE712", "Menu", () => { }, needsText: false);
        more.Flyout = menu;
        var export = Worded("Export", () => Do("export"));
        Tip(export, T("Export"), "export");
        forText.Add(export);
        openButton = Icon("\uE8E5", "Open a recording or a transcript", "open", needsText: false);
        undo = Icon("\uE7A7", "Undo", "undo");
        redo = Icon("\uE7A6", "Redo", "redo");
        doubt = new Button { CornerRadius = new CornerRadius(14), Padding = new Thickness(12, 2, 12, 2), MinHeight = 28, AllowFocusOnInteraction = false, Visibility = Visibility.Collapsed };
        doubt.Click += (_, _) => Do("doubt");
        Tip(doubt, T("Next doubtful word"), "doubt");
        // As high as Windows' own three buttons, with room for them at the end.
        var tools = Beside(new Grid { ColumnSpacing = 4, Height = 48, Padding = new Thickness(8, 0, 146, 0) }, 3, openButton, undo, redo, bar, doubt, Icon("\uE721", "Find", "find"), export, more);

        BuildStart();
        BuildEdit();
        var body = new Grid();
        body.Children.Add(start);
        body.Children.Add(edit);
        Stack(root, 2, tools, banner, body);
        SetTitleBar(bar);
        toast.Style = Theme.Style("RavnCard");
        foreach (var part in new UIElement[] { toast, follow, low }) foot.Children.Add(part);
        body.Children.Add(foot);

        root.AllowDrop = true;
        root.DragOver += (_, e) => { if (e.DataView.Contains(StandardDataFormats.StorageItems)) e.AcceptedOperation = DataPackageOperation.Copy; };
        root.Drop += async (_, e) =>
        {
            if (!e.DataView.Contains(StandardDataFormats.StorageItems)) return;
            var wait = e.GetDeferral();
            try { if ((await e.DataView.GetStorageItemsAsync()).OfType<StorageFile>().FirstOrDefault() is { } f) Open(f.Path); } finally { wait.Complete(); }
        };
        root.PreviewKeyDown += (_, e) => { if (!e.Handled) e.Handled = Pressed(e.Key, Held(VirtualKey.Control), Held(VirtualKey.Shift), Held(VirtualKey.Menu)); };
        var ticks = 0;
        clock.Tick += (_, _) =>
        {
            var on = player?.Playing == true;
            if (on) ShowTime();
            if (on || showSaid) ShowSaid();
            if (++ticks % 50 == 0) { KeepPlace(); if (KeysChanged() != keysRead) ReadKeys(); }
        };
        clock.Start();
        soon.Tick += (_, _) => FindAgain();
        rest.Tick += (_, _) => { rest.Stop(); PickedUp(); if (InText && !composing) hands.Rested(); };
        quiet.Tick += (_, _) => { quiet.Stop(); toast.Visibility = Visibility.Collapsed; };
        foreach (var c in forText) c.IsEnabled = false;
    }

    private void BuildStart()
    {
        var drop = new StackPanel { Spacing = 12, Padding = new Thickness(36) };
        var head = new TextBlock { Text = T("Drop a recording or a transcript"), FontFamily = new FontFamily("ms-appx:///SpaceGrotesk-Bold.ttf#Space Grotesk"), FontSize = 29, FontWeight = Microsoft.UI.Text.FontWeights.Bold, TextAlignment = TextAlignment.Center, TextWrapping = TextWrapping.Wrap };
        AutomationProperties.SetHeadingLevel(head, AutomationHeadingLevel.Level1);
        drop.Children.Add(head);
        drop.Children.Add(new TextBlock { Text = T("Your recordings stay on this computer"), FontSize = 17, TextWrapping = TextWrapping.Wrap, TextAlignment = TextAlignment.Center, MaxWidth = 400, Style = Theme.Style("RavnQuiet") });
        var (choose, import) = (Worded("Open a recording…", () => _ = Choose()), Worded("Import a transcript…", () => _ = Import(), "Word, text, Markdown, subtitles or Whisper's JSON"));
        // The one main button is round.
        (choose.Style, choose.CornerRadius) = (Accent, new CornerRadius(16));
        var both = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 12, HorizontalAlignment = HorizontalAlignment.Center, Margin = new Thickness(0, 8, 0, 0) };
        both.Children.Add(choose);
        both.Children.Add(import);
        drop.Children.Add(both);
        var frame = new Grid();
        // A border cannot be dashed; the edge of a rectangle can.
        frame.Children.Add(new Microsoft.UI.Xaml.Shapes.Rectangle { RadiusX = 12, RadiusY = 12, StrokeThickness = 2, StrokeDashArray = new DoubleCollection { 4, 3 }, Style = Theme.Style("RavnDrop") });
        frame.Children.Add(drop);
        foreach (var r in hello?["recent"]?.AsArray() ?? new JsonArray())
        {
            var path = r!["path"]!.GetValue<string>();
            var row = Listed(r["name"]!.GetValue<string>(), r["folder"]?.GetValue<string>() ?? "", "");
            row.Click += (_, _) => Open(path);
            recent.Children.Add(row);
        }
        var page = new StackPanel { Spacing = 24, MaxWidth = 560, VerticalAlignment = VerticalAlignment.Center, Margin = new Thickness(24, 24, 24, 48) };
        page.Children.Add(frame);
        page.Children.Add(recent);
        start.Content = page;
    }

    /// A row that can be pressed: a name, what there is to say about it, and something at the end.
    private static Button Listed(string name, string about, string end)
    {
        var both = new StackPanel { Spacing = 4 };
        both.Children.Add(new TextBlock { Text = name, TextWrapping = TextWrapping.Wrap });
        if (about.Length > 0) both.Children.Add(Quiet(about, 14));
        var row = Beside(new Grid { ColumnSpacing = 12 }, 0, both, end.Length > 0 ? Quiet(end, 14) : new FontIcon { Glyph = "\uE76C", FontSize = 12 });
        var b = new Button { Content = row, HorizontalAlignment = HorizontalAlignment.Stretch, HorizontalContentAlignment = HorizontalAlignment.Stretch, Padding = new Thickness(12, 8, 12, 8) };
        AutomationProperties.SetName(b, $"{name}. {about} {end}".Trim());
        return b;
    }

    private void BuildEdit()
    {
        AutomationProperties.SetName(pane.Box, T("Transcript"));
        AutomationProperties.SetName(place, T("Place in the recording"));
        AutomationProperties.SetName(progress, T("Transcript"));

        // Finding.
        findText.PlaceholderText = T("Find a word, or a time such as 12:34");
        withText.PlaceholderText = T("Replace with");
        AutomationProperties.SetName(findText, T("Find"));
        AutomationProperties.SetName(withText, T("Replace with"));
        AutomationProperties.SetLiveSetting(count, AutomationLiveSetting.Polite);
        whole.Content = T("Whole words");
        count.MinWidth = 70;
        finding.Children.Add(Beside(new Grid { ColumnSpacing = 8 }, 0, findText, count, Icon("\uE70E", "The one before (Shift+Enter)", () => GoMatch(false)), Icon("\uE70D", "The next (Enter)", () => GoMatch(true)), whole));
        finding.Children.Add(new ScrollViewer { Content = also, HorizontalScrollBarVisibility = ScrollBarVisibility.Auto, VerticalScrollBarVisibility = ScrollBarVisibility.Disabled, HorizontalScrollMode = ScrollMode.Auto });
        finding.Children.Add(Beside(replacing, 0, withText, Worded("Replace", () => Replace(false)), Worded("Replace all", () => Replace(true))));
        findText.TextChanged += (_, _) => Sought();
        findText.KeyDown += (_, e) => { if (e.Key == VirtualKey.Enter) { GoMatch(!Held(VirtualKey.Shift)); e.Handled = true; } };
        withText.KeyDown += (_, e) => { if (e.Key == VirtualKey.Enter) { Replace(false); e.Handled = true; } };
        whole.Click += (_, _) => { wholeOnce = false; FindAgain(go: true); };

        // The text.
        follow = Worded("Back to the sound", GoToSound);
        (follow.Style, follow.HorizontalAlignment, follow.CornerRadius, follow.Visibility) = (Accent, HorizontalAlignment.Center, new CornerRadius(16), Visibility.Collapsed);
        foreach (var part in new FrameworkElement[] { pane, progress }) page.Children.Add(part);
        film = new Film(T("The video"));
        film.Clicked += Toggle;
        film.Put += PutSubtitle;
        stage = new Stage(page, film);
        pane.Scrolls += ShowFollow;
        pane.UserScrolls += StopFollowing;
        var box = pane.Box;
        pane.Edited += Look;
        // No place is in it, so it need not wait; and it comes before the edit of a cut.
        pane.Copied += () => { Look(); Ask("copied"); };
        pane.WhoAsked += Who;
        box.TextCompositionStarted += (_, _) => Composing(true);
        // Where letters are commands, not before all it wrote is there: it is taken away again.
        box.TextCompositionEnded += (_, _) => { if (refused is null) Composing(false); else DispatcherQueue.TryEnqueue(Microsoft.UI.Dispatching.DispatcherQueuePriority.Low, () => { if (composing) Composing(false); }); };
        box.LostFocus += (_, _) => { if (composing) Composing(false); };
        box.Paste += (_, e) => { e.Handled = true; _ = Paste(); };
        // The styling comes with a selection, once the pointer rests, so that nothing comes and goes while something is being selected.
        box.SelectionChanged += (_, _) => { rest.Stop(); rest.Start(); };
        box.LostFocus += (_, _) => rest.Start();
        // The buttons on the side of a mouse.
        pane.AddHandler(UIElement.PointerPressedEvent, new PointerEventHandler((_, e) =>
        {
            var button = e.GetCurrentPoint(pane).Properties;
            if (button.IsXButton1Pressed || button.IsXButton2Pressed) GoPlace(button.IsXButton2Pressed, () => { });
        }), true);
        // The box handles these itself, so it has to be asked to pass them on.
        var (playing, clicks, pressed, last) = (false, 0, (Windows.Foundation.Point?)null, (At: 0L, new Windows.Foundation.Point()));
        static bool Close(Windows.Foundation.Point a, Windows.Foundation.Point b) => Math.Abs(a.X - b.X) + Math.Abs(a.Y - b.Y) < 5;
        box.AddHandler(UIElement.PointerPressedEvent, new PointerEventHandler((_, e) =>
        {
            pane.Over = null;
            var point = e.GetCurrentPoint(box);
            if (point.Properties.IsXButton1Pressed || point.Properties.IsXButton2Pressed) return;
            playing = Held(VirtualKey.Control);
            clicks = Close(last.Item2, point.Position) && Environment.TickCount64 - last.At < GetDoubleClickTime() ? clicks + 1 : 1;
            last = (Environment.TickCount64, point.Position);
            pressed = !playing && !point.Properties.IsRightButtonPressed && !Held(VirtualKey.Shift) ? point.Position : null;
            if (!playing) StopFollowing();
        }), true);
        box.AddHandler(UIElement.PointerReleasedEvent, new PointerEventHandler((_, e) =>
        {
            var there = e.GetCurrentPoint(box).Position;
            if (playing)
            {
                playing = false;
                var at = pane.CharacterAt(there);
                pane.Select(at, show: false);
                PlayFrom(at);
                return;
            }
            if (pressed is not { } from || !Close(from, there)) return;
            pressed = null;
            DispatcherQueue.TryEnqueue(Microsoft.UI.Dispatching.DispatcherQueuePriority.Low, hands.Rested);
            // Once the box has done with it: then it is known whether something is selected.
            if (clicks == 1) DispatcherQueue.TryEnqueue(Microsoft.UI.Dispatching.DispatcherQueuePriority.Low, GoSentence);
            if (clicks == 3) DispatcherQueue.TryEnqueue(Microsoft.UI.Dispatching.DispatcherQueuePriority.Low, () => pane.SelectLine(pane.Line(pane.Selected.From)));
        }), true);
        box.AddHandler(UIElement.PointerWheelChangedEvent, new PointerEventHandler((_, _) => StopFollowing()), true);
        foreach (var how in new[] { UIElement.PointerWheelChangedEvent, UIElement.PointerPressedEvent }) pane.Beside.AddHandler(how, new PointerEventHandler((_, _) => StopFollowing()), true);

        BuildBar();
        Stack(edit, 1, finding, stage);
    }
    [System.Runtime.InteropServices.DllImport("user32.dll")] private static extern uint GetDoubleClickTime();

    // ---- keys ----

    private static bool Held(VirtualKey key) => InputKeyboardSource.GetKeyStateForCurrentThread(key).HasFlag(Windows.UI.Core.CoreVirtualKeyStates.Down);

    /// Before the box sees it.  True: it is not to have it.
    private bool Pressed(VirtualKey key, bool ctrl, bool shift, bool alt)
    {
        // The keys of an input method are its own; it says 229 for those it has taken.
        if (composing) return false;
        if ((int)key == 229)
        {
            if (InText) { Look(); before = pane.Ends; hands.Begins(); }
            return false;
        }
        if (key is VirtualKey.Shift or VirtualKey.Control or VirtualKey.Menu or VirtualKey.CapitalLock or VirtualKey.LeftWindows or VirtualKey.RightWindows or (>= VirtualKey.LeftShift and <= VirtualKey.RightMenu)) return false;
        Measure("typed", when: InText && !hands.Block && !ctrl && !alt && key is VirtualKey.Space or (>= VirtualKey.A and <= VirtualKey.Z));
        return hands.Press(Named(key, ctrl, shift, alt));
    }

    /// What a key does when the core leaves it to the window.  `held`: the box never got it.  True: it was for the window.
    bool IHanded.Key(Stroke stroke, bool held)
    {
        var (key, ctrl, shift, alt) = ((VirtualKey)stroke.Code, stroke.Ctrl, stroke.Shift, stroke.Alt);
        var focus = FocusManager.GetFocusedElement(root.XamlRoot);
        var text = InText;
        // Undoing in a field of the find bar is the field's own.
        if (!(focus is TextBox && ctrl && key is VirtualKey.Z or VirtualKey.Y))
        {
            var (taken, does) = keymap.Press(stroke.Names);
            if (does is not null && actions.Contains(does)) { Act(does); return true; }
            if (does is not null)
            {
                // These are for the text; a field has its own.
                if (text) { hands.Run(does); return true; }
                if (does == "cancel" && IsShown(finding)) { HideFind(); return true; }
            }
            else if (taken) return true;
        }
        if (held && !text) { TypeIn(focus, stroke); return true; }
        if (!IsOpen || (ctrl && alt)) return false;
        // Those that belong to the text, and to getting in and out of it.
        Action? run = (key, ctrl, shift, alt) switch
        {
            // Tab plays, so there have to be other ways out of the text.
            (VirtualKey.Tab, false, false, false) when text => Toggle,
            (VirtualKey.Tab, false, true, false) when text => () => openButton.Focus(FocusState.Keyboard),
            (VirtualKey.F6, false, _, false) => () => { if (text) play.Focus(FocusState.Keyboard); else pane.Box.Focus(FocusState.Keyboard); },
            (VirtualKey.Escape, false, false, false) when IsShown(timing) || IsShown(style) => () => ShowCard(null),
            (VirtualKey.Escape, false, false, false) when IsShown(finding) => HideFind,
            (VirtualKey.Up, true, false, _) when text => () => GoTurn(-1),
            (VirtualKey.Down, true, false, _) when text => () => GoTurn(1),
            // Another kind of line break to rich edit, but not to a transcript.
            (VirtualKey.Enter, false, true, false) when text => () => { pane.Home(); pane.Box.Document.Selection.TypeText("\r"); pane.KeepClear(); },
            // The box would go no further than to the ends of what is in it.
            (VirtualKey.A, true, false, _) when text => () => pane.Ends = (0, pane.Length),
            (VirtualKey.Home, true, _, _) when text => () => GoEnd(0, shift),
            (VirtualKey.End, true, _, _) when text => () => GoEnd(pane.Length, shift),
            _ => null,
        };
        if (run is not null) { run(); return true; }
        // Moving the cursor may scroll the text too.
        if (text && key is >= VirtualKey.PageUp and <= VirtualKey.Down) StopFollowing();
        if (text && !ctrl && !alt && key is VirtualKey.Up or VirtualKey.Down or VirtualKey.PageUp or VirtualKey.PageDown)
        {
            // The box itself stays on the first row and the last, and pages past what the bar stands over.
            ReadBox();
            var by = key is VirtualKey.Up or VirtualKey.PageUp ? -1 : 1;
            if (key is VirtualKey.Up or VirtualKey.Down) pane.GoRows(by, shift, hands.Block); else pane.GoHalves(by * 2, shift, hands.Block);
            return true;
        }
        // Nothing is before the beginning or after the end, and the box is not to beep about it.
        if (text && !alt && pane.Ends is var (anchor, active) && (anchor == active || shift)
            && ((active == 0 && key is VirtualKey.Back or VirtualKey.Left) || (active == pane.Length && key is VirtualKey.Delete or VirtualKey.Right))) return true;
        // Rich edit has keys for centring, bullets and raised letters.  Here there are only the core's.
        var sign = key is (>= VirtualKey.Number0 and <= VirtualKey.Z) or >= (VirtualKey)186;
        if (text && ctrl && sign && key is not (VirtualKey.C or VirtualKey.V or VirtualKey.X)) return true;
        // What is left types, or moves the cursor.
        if (held) { TypeHeld(stroke); return true; }
        var silent = alt || (ctrl && key is VirtualKey.C) || key is VirtualKey.Escape or VirtualKey.Application or (>= VirtualKey.F1 and <= (VirtualKey)183);
        if (!text || silent) return false;
        if (!pane.Home()) return true;
        pane.KeepClear();
        return false;
    }
    /// A key that came while the answer to another was awaited, or that the core was asked about, does here what it does in the box.
    private void TypeHeld(Stroke key)
    {
        if (key.Ctrl && key.Code == (int)VirtualKey.C) { if (pane.Selected is var (a, z) && a < z) pane.Copy(); return; }
        if (!pane.Home()) return;
        var selection = pane.Box.Document.Selection;
        var unit = key.Ctrl ? Microsoft.UI.Text.TextRangeUnit.Word : Microsoft.UI.Text.TextRangeUnit.Character;
        switch ((VirtualKey)key.Code)
        {
            case VirtualKey.X when key.Ctrl: pane.Cut(); break;
            case VirtualKey.V when key.Ctrl: _ = Paste(); break;
            case VirtualKey.Back or VirtualKey.Delete when selection.Length != 0: selection.SetText(Microsoft.UI.Text.TextSetOptions.None, ""); break;
            case VirtualKey.Back: selection.Delete(unit, -1); break;
            case VirtualKey.Delete: selection.Delete(unit, 1); break;
            case VirtualKey.Left: selection.MoveLeft(unit, 1, key.Shift); break;
            case VirtualKey.Right: selection.MoveRight(unit, 1, key.Shift); break;
            case VirtualKey.Home: selection.HomeKey(Microsoft.UI.Text.TextRangeUnit.Line, key.Shift); break;
            case VirtualKey.End: selection.EndKey(Microsoft.UI.Text.TextRangeUnit.Line, key.Shift); break;
            case VirtualKey.Enter: selection.TypeText("\r"); break;
            // An accent that was held writes nothing by itself.
            default: if (key.Typed.Length > 0 && !key.Dead) selection.TypeText(key.Typed); break;
        }
        pane.KeepClear();
    }
    /// The key before it has opened the find bar, or the list of commands, and it is for the field there.
    private void TypeIn(object? focus, Stroke key)
    {
        if (focus is not TextBox field) return;
        if (key.Word == "enter" && ReferenceEquals(field, findText)) { GoMatch(!key.Shift); return; }
        if (key.Word == "backspace" && field.SelectionLength == 0 && field.SelectionStart > 0) field.Select(field.SelectionStart - 1, 1);
        if (key.Dead || key.Typed.Length == 0 && key.Word != "backspace") return;
        field.SelectedText = key.Typed;
        field.Select(field.SelectionStart + field.SelectionLength, 0);
    }
    private static bool IsShown(UIElement what) => what.Visibility == Visibility.Visible;

    private void GoEnd(int at, bool select)
    {
        StopFollowing();
        var (anchor, _) = pane.Ends;
        pane.Reveal(at);
        pane.Ends = (select ? anchor : at, at);
    }

    /// Only the words: no colours, no pictures.
    private async Task Paste()
    {
        try
        {
            var there = Clipboard.GetContent();
            if (!there.Contains(StandardDataFormats.Text)) return;
            var text = (await there.GetTextAsync()).Replace("\r\n", "\r").Replace('\n', '\r');
            if (!pane.Home()) return;
            var selection = pane.Box.Document.Selection;
            selection.SetText(Microsoft.UI.Text.TextSetOptions.None, text);
            selection.SetRange(selection.EndPosition, selection.EndPosition);
        }
        catch (System.Runtime.InteropServices.COMException) { }   // another program has the clipboard just now
    }

    // ---- what the core says of the window ----

    private void ShowState()
    {
        if (state is null) return;
        title.Text = state["title"]!.GetValue<string>();
        Title = $"{title.Text} – Ravn";
        ShowDoubts();
        var say = state["note"]!.GetValue<string>();
        (note.Text, note.Visibility) = (say, say.Length > 0 ? Visibility.Visible : Visibility.Collapsed);
        ShowPins();
        ShowDress(state["dress"]);
        progress.Visibility = state["progress"] is not null ? Visibility.Visible : Visibility.Collapsed;
        progress.Value = state["progress"]?.GetValue<double>() ?? 0;
        foreach (var c in forText) c.IsEnabled = true;
        undo.IsEnabled = state["undo"]!.GetValue<bool>();
        redo.IsEnabled = state["redo"]!.GetValue<bool>();
        Banner(state["banner"]?["text"]?.GetValue<string>(), state["banner"]?["button"]?.GetValue<string>(), state["banner"]?["does"]?.GetValue<string>());
        var recording = state["recording"]?.GetValue<string>();
        if (recording is not null && recording != outlined) { outlined = recording; waves = new(); Ask("waves"); }
        ShowLength();
        if (recording is not null && recording != sound) FindSound(recording, startAt);
    }

    private void ShowDoubts()
    {
        var n = state?["doubtful"]?.GetValue<int>() ?? 0;
        doubt.Content = T("{n} doubtful", ("n", n));
        doubt.Visibility = n > 0 && !narrow ? Visibility.Visible : Visibility.Collapsed;
    }

    private string bannerSays = "";
    /// What is wrong or unfinished, and what can be done about it.
    private void Banner(string? text, string? button, string? does = null)
    {
        if (bannerSays == $"{text}\n{button}\n{does}") return;
        bannerSays = $"{text}\n{button}\n{does}";
        if (text is not null && !banner.IsOpen && TextPane.Moves) SlideIn(banner);
        banner.IsOpen = text is not null;
        banner.Message = text ?? "";
        banner.ActionButton = null;
        if (button is null) return;
        var b = new Button { Content = button };
        b.Click += (_, _) => { switch (does) { case "listen": Ask("listen"); break; case "fit": Fit(); break; case "recording": Another(); break; } };
        banner.ActionButton = b;
    }
    private static void SlideIn(FrameworkElement what)
    {
        var (from, slide) = (new TranslateTransform(), new Storyboard());
        var down = new DoubleAnimation { From = -12, To = 0, Duration = TimeSpan.FromMilliseconds(160) };
        what.RenderTransform = from;
        Storyboard.SetTarget(down, from);
        Storyboard.SetTargetProperty(down, "Y");
        slide.Children.Add(down);
        slide.Begin();
    }

    /// Something to say for a moment, and perhaps something to do about it.
    private void Toast(string text, string? button = null, Action? run = null, double? seconds = null)
    {
        var line = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 12 };
        line.Children.Add(new TextBlock { Text = text, TextWrapping = TextWrapping.Wrap, MaxWidth = button is null ? 600 : 460, VerticalAlignment = VerticalAlignment.Center, Margin = new Thickness(0, 4, 8, 4) });
        if (button is not null)
        {
            var b = new Button { Content = button };
            b.Click += (_, _) => { toast.Visibility = Visibility.Collapsed; run?.Invoke(); };
            line.Children.Add(b);
        }
        toast.Child = line;
        toast.Visibility = Visibility.Visible;
        quiet.Stop();
        quiet.Interval = TimeSpan.FromSeconds(seconds ?? Math.Clamp(3 + text.Length / 15.0, 5, 12));
        quiet.Start();
        Speak(text);
    }

    /// Have Narrator say something that is shown but does not take the keyboard.
    private void Speak(string text) =>
        FrameworkElementAutomationPeer.CreatePeerForElement(pane.Box)?.RaiseNotificationEvent(AutomationNotificationKind.Other, AutomationNotificationProcessing.ImportantMostRecent, text, "ravn");

    // ---- going about in the text ----

    private void Go(int at, int length = 0) { StopFollowing(); pane.Select(at, length); pane.Box.Focus(FocusState.Programmatic); }

    private void GoTurn(int by)
    {
        Look();
        var line = pane.Line(pane.Cursor);
        // Up goes to the beginning of this turn first.
        GoLine(by < 0 && pane.Cursor > pane.Start(line) ? line : Math.Clamp(line + by, 0, pane.Lines - 1));
    }
    private void GoLine(int line)
    {
        Go(pane.Start(line));
        // The margin is outside the text, so Narrator does not come by it.
        if (line >= pane.Rows.Count) return;
        var who = pane.Rows[line].Who is { } w ? state?["speakers"]?[w]?.GetValue<string>() : null;
        Speak($"{who} {pane.Rows[line].Time}".Trim());
    }

    private void GoDoubt(bool back) => At("doubt", () => new JsonObject { ["at"] = back ? pane.Selected.From : pane.Cursor, ["back"] = back }, said => { if (Spot(said["place"]) is { } p) Go(p.At, p.Length); });
    private static (int At, int Length)? Spot(JsonNode? p) => p is null ? null : (p[0]!.GetValue<int>(), p[1]!.GetValue<int>());

    private void GoUnchecked()
    {
        var line = pane.Rows.FindIndex(r => !r.Checked);
        if (line >= 0) GoLine(line); else Toast(T("All of it is checked."));
    }

    private void Checked(bool yes) => At("check", () => new JsonObject { ["at"] = pane.Cursor, ["on"] = yes }, _ => { if (yes) GoTurn(1); });

    // ---- who is speaking ----

    /// Those there are: their names, and their numbers to the core.  One who turned out to be somebody else has no name.
    private List<(string Name, int Who)> People() =>
        (state?["speakers"]?.AsArray() ?? new JsonArray()).Select((n, i) => (Name: n?.GetValue<string>(), Who: i)).Where(p => p.Name is not null).Select(p => (p.Name!, p.Who)).ToList();

    /// Give the turns that are selected to the n-th there is.
    private void Give(int n)
    {
        var people = People();
        if (n >= people.Count) { Toast(T("There is no speaker {n}. Click in the margin to add one.", ("n", n + 1))); return; }
        At("speaker", () => new JsonObject { ["from"] = pane.Selected.From, ["to"] = pane.Selected.To, ["who"] = people[n].Who });
    }

    private void WhoAtCursor()
    {
        pane.Reveal(pane.Cursor);
        var line = pane.Line(pane.Cursor);
        Who(line, new Windows.Foundation.Point(TextPane.Margins, pane.HeightOf(pane.Start(line))));
    }

    private void Who(int line, Windows.Foundation.Point where)
    {
        var (list, people) = (new StackPanel { Spacing = 4, MinWidth = 240 }, People());
        var flyout = new Flyout { Content = list };
        var now = line < pane.Rows.Count ? pane.Rows[line].Who : null;
        // The turn may have moved when somebody has been chosen, but the box cannot be typed in while this is open.
        var at = pane.Start(line);
        JsonObject Here() => new() { ["from"] = at, ["to"] = at };
        TextBlock Head(string text) => new() { Text = T(text), Style = Theme.Style("BodyStrongTextBlockStyle"), Margin = new Thickness(8, 4, 0, 4) };
        list.Children.Add(Head("Speaker"));
        for (var i = 0; i < people.Count; i++)
        {
            var (name, who) = people[i];
            var row = Beside(new Grid { ColumnSpacing = 12 }, 1, new FontIcon { Glyph = "\uE73E", FontSize = 14, Opacity = who == now ? 1 : 0 }, new TextBlock { Text = name }, Quiet(KeyOf($"speaker-{i + 1}"), 14));
            var b = new Button { Content = row, HorizontalAlignment = HorizontalAlignment.Stretch, HorizontalContentAlignment = HorizontalAlignment.Stretch, Background = new SolidColorBrush(Microsoft.UI.Colors.Transparent), BorderThickness = new Thickness(0) };
            AutomationProperties.SetName(b, who == now ? name + " ✓" : name);
            b.Click += (_, _) => { flyout.Hide(); At("speaker", () => { var h = Here(); h["who"] = who; return h; }); };
            list.Children.Add(b);
        }
        TextBox Field(string name, Action<string> done)
        {
            var field = new TextBox();
            AutomationProperties.SetName(field, T(name));
            field.KeyDown += (_, e) => { if (e.Key != VirtualKey.Enter || field.Text.Trim().Length == 0) return; e.Handled = true; flyout.Hide(); done(field.Text); };
            list.Children.Add(field);
            return field;
        }
        Field("New speaker", name => At("somebody", () => { var h = Here(); h["text"] = name; return h; })).PlaceholderText = T("New speaker");
        if (people.FirstOrDefault(p => p.Who == now) is { Name: not null } named)
        {
            list.Children.Add(Head("Name"));
            var field = Field("Name", name => Rename(named.Who, name));
            field.Text = named.Name;
            // The name is what one comes here for, as long as it is only a number.
            var known = state?["known"]?[named.Who];
            if (known is null) flyout.Opened += (_, _) => { field.Focus(FocusState.Programmatic); field.SelectAll(); };
            // Only for somebody with a name, and off until the user wants it: a voice points out a person.
            if (known is not null)
            {
                var knows = new ToggleSwitch { IsOn = known.GetValue<bool>(), OnContent = "", OffContent = "", MinWidth = 0 };
                AutomationProperties.SetName(knows, T("Remember this voice"));
                knows.Toggled += (_, _) => { flyout.Hide(); Know(named.Who, knows.IsOn); };
                var row = Beside(new Grid { ColumnSpacing = 16, Margin = new Thickness(8, 4, 0, 0) }, 0, new TextBlock { Text = T("Remember this voice"), VerticalAlignment = VerticalAlignment.Center }, knows);
                ToolTipService.SetToolTip(row, T("Ravn keeps numbers that say what the voice is like, on this computer only. Ask the person first."));
                list.Children.Add(row);
            }
        }
        flyout.Closed += (_, _) => pane.Box.Focus(FocusState.Programmatic);
        flyout.ShowAt(pane, new FlyoutShowOptions { Position = where, Placement = FlyoutPlacementMode.BottomEdgeAlignedLeft });
    }

    private void Know(int who, bool on) => At("know", () => new JsonObject { ["who"] = who, ["on"] = on });

    /// Somebody who had no name gets one: then the voice can be known again.
    private void Rename(int who, string name)
    {
        var first = state?["known"]?[who] is null;
        At("rename", () => new JsonObject { ["who"] = who, ["text"] = name }, said =>
        {
            // The name may be somebody's who was here already.
            var called = name.Trim();
            if (!first || People().FirstOrDefault(p => p.Name == called) is not { Name: not null } now) return;
            if (!Untimed && state?["recording"] is not null && state["known"]?[now.Who]?.GetValue<bool>() == false)
                Toast(T("Remember the voice of {name}?", ("name", called)), T("Remember"), () => Know(now.Who, true), seconds: 8);
        });
    }

    // ---- find and replace ----

    private bool lookingFor, lookAgain, goThen;

    private void ShowFind(bool replace)
    {
        replacing.Visibility = replace ? Visibility.Visible : Visibility.Collapsed;
        finding.Visibility = Visibility.Visible;
        // They select too, and one thing at a time is enough.
        foreach (var card in new[] { timing, picked }) card.Visibility = Visibility.Collapsed;
        var (from, to) = pane.Selected;
        if (from < to && pane.Line(from) == pane.Line(to)) findText.Text = pane.Words(from, to);
        if (wholeOnce) whole.IsChecked = wholeOnce = false;
        findText.Focus(FocusState.Programmatic);
        findText.SelectAll();
        FindAgain();
    }
    /// Whole words are looked for only because Vim looked for one.
    private bool wholeOnce;
    private void HideFind()
    {
        finding.Visibility = Visibility.Collapsed;
        pane.Found = Array.Empty<(int, int)>();
        pane.Draw();
        pane.Box.Focus(FocusState.Programmatic);
        // What was found is gone to, in Vim, and not selected.
        if (hands.Block && pane.Selected is var (from, to) && from < to) pane.Ends = (from, from);
    }

    /// Other spellings of what is looked for that the user has taken along.
    private readonly HashSet<string> alsoTaken = new();
    private string alsoShown = "";

    /// What is looked for is another now.
    private void Sought()
    {
        // Vim's own words are looked for as they are put in the field.
        if (findText.Text == put) return;
        put = null;
        alsoTaken.Clear();
        FindSoon(go: true);
    }
    private string? put;

    /// When the typing pauses: a single letter stands in many places in a long text, and all of them are sent over.
    private void FindSoon(bool go = false) { goThen |= go; soon.Stop(); soon.Start(); }
    private readonly DispatcherTimer soon = new() { Interval = TimeSpan.FromMilliseconds(200) };

    private JsonObject LookedFor()
    {
        var with = new JsonArray();
        foreach (var word in alsoTaken) with.Add(word);
        return new JsonObject { ["text"] = findText.Text, ["whole"] = whole.IsChecked == true, ["also"] = with };
    }

    /// Ask where it stands now.  One question at a time: the last one is asked again if there was more typing meanwhile.
    private void FindAgain(bool go = false, Action? then = null)
    {
        soon.Stop();
        goThen |= go;
        if (lookingFor && then is null) { lookAgain = true; return; }
        lookingFor = true;
        At("find", LookedFor, said =>
        {
            lookingFor = false;
            if (lookAgain && then is null) { lookAgain = false; FindAgain(); return; }
            var (places, gone) = (said["places"]!.GetValue<(int At, int Length)[]>(), goThen);
            looked = said["time"] is null ? places : Array.Empty<(int, int)>();
            goThen = false;
            OfferSpellings(said["also"]?.AsArray().Select(w => (w![0]!.GetValue<string>(), w[1]!.GetValue<int>())).ToList() ?? new());
            // A time was written: go there, though only when it is written, not each time the text changes.
            var when = said["time"]?.GetValue<double>();
            pane.Found = when is null && finding.Visibility == Visibility.Visible ? places : Array.Empty<(int, int)>();
            if (gone && when is { } second) Seek(second);
            if (gone && places.Length > 0) GoTo(when is null ? places.FirstOrDefault(m => m.At >= pane.Selected.From, places[0]) : places[0]);
            CountMatches();
            if (when is { } w) count.Text = Clock(w);
            pane.Draw();
            then?.Invoke();
        });
    }

    /// What was found last, also when the find bar is not there to show it.
    private IReadOnlyList<(int At, int Length)> looked = Array.Empty<(int, int)>();

    /// The other ways the text spells it, to be taken along.
    private void OfferSpellings(List<(string Word, int Count)> others)
    {
        alsoTaken.IntersectWith(others.Select(o => o.Word));
        // Made anew only when they are others, or the keyboard would lose its place among them.
        var shown = string.Join("\n", others);
        if (shown == alsoShown) return;
        alsoShown = shown;
        also.Children.Clear();
        also.Visibility = others.Count > 0 ? Visibility.Visible : Visibility.Collapsed;
        also.Children.Add(Quiet(T("Also spelled"), 14));
        foreach (var (word, n) in others)
        {
            var b = new ToggleButton { Content = $"{word}  {n}", IsChecked = alsoTaken.Contains(word) };
            ToolTipService.SetToolTip(b, T("Find and replace this too"));
            b.Click += (_, _) => { if (b.IsChecked == true) alsoTaken.Add(word); else alsoTaken.Remove(word); FindAgain(go: true); };
            also.Children.Add(b);
        }
    }

    private void GoTo((int At, int Length) match)
    {
        StopFollowing();
        pane.Select(match.At, hands.Block && InText ? 0 : match.Length);
        pane.Gone = match.At;
        CountMatches();
        pane.Draw();
    }

    private void CountMatches()
    {
        var at = pane.Selected.From;
        var i = pane.Found.TakeWhile(m => m.At < at).Count();
        if (i < pane.Found.Count && pane.Found[i].At != at) i = pane.Found.Count;
        if (findText.Text.Length == 0) count.Text = "";
        else if (pane.Found.Count == 0) count.Text = T("None");
        else if (i < pane.Found.Count) count.Text = T("{n} of {all}", ("n", i + 1), ("all", pane.Found.Count));
        else count.Text = pane.Found.Count.ToString();
    }

    private void GoMatch(bool on)
    {
        // Enter, before it has been looked for: that comes first, and goes to the first one.
        if (soon.IsEnabled) FindAgain(go: true); else if (IsShown(finding)) Step(pane.Found, on); else GoMatch(on, () => { });
    }
    /// The next one or the one before, also when the find bar is not there.  It is looked for anew.
    private void GoMatch(bool on, Action done)
    {
        if (findText.Text.Length == 0) { done(); return; }
        goThen = false;
        FindAgain(then: () => { Step(looked, on); done(); });
    }
    private void Step(IReadOnlyList<(int At, int Length)> all, bool on)
    {
        if (all.Count == 0) return;
        var at = pane.Selected.From;
        GoTo(on ? all.FirstOrDefault(m => m.At > at, all[0]) : all.LastOrDefault(m => m.At < at, all[^1]));
    }

    private void Replace(bool everywhere)
    {
        if (soon.IsEnabled) { FindAgain(then: () => Replace(everywhere)); return; }
        if (pane.Found.Count == 0) return;
        JsonObject What() { var w = LookedFor(); w["with"] = withText.Text; return w; }
        if (everywhere) { Change("replace", What, said => { Toast(T("Replaced in {n} places. Ctrl+Z takes it back.", ("n", said["count"]?.GetValue<int>() ?? 0))); FindAgain(); }); return; }
        // First to a place, and when it has been seen, the text there and on to the next.
        var (from, to) = pane.Selected;
        if (!pane.Found.Contains((from, to - from))) { GoMatch(true); return; }
        Change("replace", () => { var w = What(); w["only"] = pane.Selected.From; return w; }, _ => FindAgain(then: () => NextFrom(pane.Cursor)));
    }
    /// The next one from a place on, also when it begins just there.
    private void NextFrom(int at)
    {
        if (pane.Found.Count > 0) GoTo(pane.Found.FirstOrDefault(m => m.At >= at, pane.Found[0]));
    }

    // ---- the sound ----

    private double startAt;
    private string? outlined;   // the recording the waves are of
    private Waves waves = new();
    private readonly Steady steady = new();
    private static double Now => System.Diagnostics.Stopwatch.GetTimestamp() / (double)System.Diagnostics.Stopwatch.Frequency;

    private void HearWaves(JsonNode said)
    {
        waves.Add(said["from"]!.GetValue<int>(), said["heights"]!.GetValue<string>(), said["done"]!.GetValue<bool>());
        ShowLength();
    }

    /// How long the recording is.  A text from elsewhere does not say, until all the waves have come.
    private void ShowLength()
    {
        var many = Math.Max(state?["duration"]?.GetValue<double>() ?? 0, waves.Seconds);
        moving = true;
        place.Maximum = Math.Max(0.1, many);
        moving = false;
        length.Text = Clock(many);
        near.Visibility = waves.Seconds > 0 && state?["recording"] is not null ? Visibility.Visible : Visibility.Collapsed;
        near.Show(waves, many);
    }

    /// While it plays, the strip moves with each picture on screen, and nothing else does.
    private void Flow(bool on)
    {
        if (on == flowing) return;
        flowing = on;
        if (on) { steady.Is(player!.Time, Now); CompositionTarget.Rendering += Flows; } else CompositionTarget.Rendering -= Flows;
    }
    private void Flows(object? sender, object e) { if (player is not null) near.Now = steady.At(player.Time, player.Speed, Now); }

    private void FindSound(string recording, double at)
    {
        sound = recording;
        if (player is null) { Toast(T("This computer cannot play the recording. The text can still be corrected.")); return; }
        _ = player.Open(recording, at);
        ShowTime();
    }

    private void Toggle()
    {
        if (player is null || sound is null) return;
        if (player.Playing)
        {
            player.Pause();
            // "Sync" must be now.
            if (stepBack > 0 && !IsShown(timing)) player.Seek(player.Time - stepBack * player.Speed);
            KeepPlace();
        }
        else { following = true; player.Play(); }
        ShowPlay();
    }

    private void PlayFrom(int at) => At("time", () => new JsonObject { ["at"] = at }, said =>
    {
        if (player is null || sound is null) return;
        if (said["time"]?.GetValue<double>() is { } second) player.Seek(second);
        player.Play();
        following = true;
        ShowPlay();
    });

    /// A click: the recording goes to where the sentence there begins, and plays on if it played.
    private void GoSentence()
    {
        if (player is null || sound is null || !clickGoes || IsShown(timing) || pane.Selected is var (from, to) && from != to) return;
        At("time", () => new JsonObject { ["at"] = pane.Cursor, ["sentence"] = true }, said =>
        {
            if (said["time"]?.GetValue<double>() is not { } second) return;
            Seek(second);
            // The word is marked where it stands, and only then followed: the text must not move under the pointer.
            followNext = true;
            ShowSaid();
        });
    }
    private bool followNext;

    private void Seek(double to) { player?.Seek(Math.Min(to, place.Maximum)); ShowTime(); }
    private void Skip(double by) { if (player is null) return; Seek(player.Time + by); ShowSaid(); }
    private void Faster(double by)
    {
        if (player is null) return;
        player.Speed += by;
        Ask("settings", new JsonObject { ["speed"] = player.Speed });
        ShowSpeed();
    }
    private void ShowSpeed() => speed.Text = $"{player?.Speed ?? 1:0.0}×";

    private void ShowPlay()
    {
        var on = player?.Playing == true;
        Flow(on);
        ((FontIcon)play.Content).Glyph = on ? "\uE769" : "\uE768";
        Name(play, T(on ? "Stop (Tab)" : "Play (Tab)"));
        ShowTime();
        ShowSaid();
        ShowFollow();
    }
    private void ShowTime()
    {
        var now = player?.Time ?? 0;
        moving = true;
        place.Value = now;
        moving = false;
        time.Text = Clock(now);
        if (!flowing) near.Now = now;
    }

    private void StopFollowing() { following = followNext = false; ShowFollow(); }
    /// Show the text where the sound is, and follow it from there.
    private void GoToSound() { following = goThere = true; ShowFollow(); ShowSaid(); }

    /// The way back to the sound is offered when the word being said is out of sight.
    private void ShowFollow()
    {
        // The mark is taken off for a moment while there is typing: it is still where it was.
        away = pane.Away ?? away;
        follow.Visibility = !following && away && player?.Playing == true ? Visibility.Visible : Visibility.Collapsed;
    }

    /// Mark the word that is being said, and keep it in sight while the view follows.  Until the core has the text that is on
    /// screen its places are of no use, so the next tick asks again.
    private void ShowSaid()
    {
        showSaid = true;
        if (!IsOpen || asked || !sheet.Settled) return;
        (asked, showSaid) = (true, false);
        var now = player?.Time ?? 0;
        Ask("said", new JsonObject { ["time"] = now }, said =>
        {
            asked = false;
            if (!sheet.Settled) { showSaid = true; return; }
            var word = Spot(said["place"]);
            // More has been asked for meanwhile: that answer is the one to go to.
            var go = goThere && !showSaid;
            pane.Say(word, following, go);
            goThere &= !go;
            if (word is null) away = false;
            if (followNext && !showSaid) (following, followNext) = (true, false);
            ShowSubtitle(now, word?.At);
            ShowFollow();
            near.Word = said["times"] is { } times ? (times[0]!.GetValue<double>(), times[1]!.GetValue<double>()) : null;
        });
    }

    private static string Clock(double seconds)
    {
        var s = (long)Math.Max(0, seconds);
        return s >= 3600 ? $"{s / 3600}:{s / 60 % 60:00}:{s % 60:00}" : $"{s / 60}:{s % 60:00}";
    }

    // ---- files ----

    /// Open a transcript, or a recording: the one it has already, or else a new one.
    private void Open(string path)
    {
        // One transcript, one window.
        if (IsOpen) { App.Another(path); return; }
        if (Path.GetExtension(path).ToLowerInvariant() is ".doc" or ".odt" or ".rtf" or ".pdf" or ".pages" or ".html" or ".htm") { Toast(T("Ravn cannot read this kind of file. Save it as Word (.docx) or plain text, and import that.")); return; }
        Ask("open", new JsonObject { ["path"] = path }, said =>
        {
            if (said["ask"] is { } ask) _ = AskRecording(path, ask.DeepClone());
            else if (said["opened"] is { } opened) _ = Opened(opened);
        });
    }

    private async Task Opened(JsonNode opened)
    {
        var (whole, cursor, second, quick) = (opened["text"]!.GetValue<string>(), opened["cursor"]!.GetValue<int>(), opened["time"]!.GetValue<double>(), opened["speed"]!.GetValue<double>());
        startAt = second;
        if (player is not null) { player.Speed = quick; if (sound is not null) player.Seek(startAt); }
        ShowSpeed();
        pane.Open();
        (start.Visibility, edit.Visibility) = (Visibility.Collapsed, Visibility.Visible);
        low.Visibility = Visibility.Visible;
        // Once the lines have been laid out, where the user was can be shown.
        DispatcherQueue.TryEnqueue(Microsoft.UI.Dispatching.DispatcherQueuePriority.Low, () => { pane.Box.Focus(FocusState.Programmatic); pane.Select(Math.Min(cursor, whole.Length)); pane.Draw(); Measure("opened"); });
        await OnlyHere(state?["path"]?.GetValue<string>());
    }

    /// Two windows on one transcript would each save their own: the one that has it comes forward, and this one goes.
    private async Task OnlyHere(string? path)
    {
        if (path is null) return;
        try
        {
            var one = AppInstance.FindOrRegisterForKey(path.ToLowerInvariant());
            if (one.IsCurrent)
            {
                mine = one;
                one.Activated += (_, _) => DispatcherQueue.TryEnqueue(() => { Activate(); SetForegroundWindow(WinRT.Interop.WindowNative.GetWindowHandle(this)); });
                return;
            }
            // Only the one in front may put another there.
            AllowSetForegroundWindow(one.ProcessId);
            await one.RedirectActivationToAsync(AppInstance.GetCurrent().GetActivatedEventArgs());
            Leave(lose: true);
        }
        catch (System.Runtime.InteropServices.COMException e) { App.Note(e); }
    }
    [System.Runtime.InteropServices.DllImport("user32.dll")] private static extern bool SetForegroundWindow(IntPtr window);
    [System.Runtime.InteropServices.DllImport("user32.dll")] private static extern bool AllowSetForegroundWindow(uint process);

    /// Where the user is, for the next time.  The core keeps it with the next change, or when the window closes.
    private void KeepPlace()
    {
        var now = (pane.Cursor, player?.Time ?? startAt);
        if (!IsOpen || !sheet.Settled || composing || kept == now) return;
        kept = now;
        Ask("place", new JsonObject { ["at"] = kept.At, ["time"] = kept.Time });
    }
    private (int At, double Time) kept;

    /// The window is asked to close: when everything is saved, it does.
    private void Leave(bool lose)
    {
        if (service is null || !IsOpen) { mayClose = true; Close(); return; }
        if (closingId != 0 && !lose) return;
        player?.Pause();
        if (composing) Composing(false);
        At("place", () => new JsonObject { ["at"] = pane.Cursor, ["time"] = player?.Time ?? startAt });
        void Close_() => closingId = Ask("close", new JsonObject { ["lose"] = lose }, said =>
        {
            closingId = 0;
            if (said["ok"]!.GetValue<bool>()) { state = null; mayClose = true; Close(); } else _ = AskToLose(said["error"]!.GetValue<string>());
        });
        if (sheet.Waiting) next.Enqueue(Close_); else Close_();
    }

    // ---- for scripts ----

    private System.Diagnostics.Stopwatch? measuring;
    /// With RAVN_MEASURE set to a file, write in it how long it is from now until it is seen on screen:
    /// docs/product/jobs.md promises what that may be.
    private void Measure(string what, bool when = true)
    {
        if (!when || measuring is not null || Environment.GetEnvironmentVariable("RAVN_MEASURE") is not { } file) return;
        var (from, frames) = (System.Diagnostics.Stopwatch.StartNew(), 0);
        measuring = from;
        void Seen(object? sender, object e)
        {
            // The first may have been on its way already.
            if (++frames < 2) return;
            CompositionTarget.Rendering -= Seen;
            measuring = null;
            try { File.AppendAllText(file, FormattableString.Invariant($"{what} {from.Elapsed.TotalMilliseconds:0.0} ms, {(DateTime.Now - System.Diagnostics.Process.GetCurrentProcess().StartTime).TotalMilliseconds:0} ms since the start\n")); } catch (IOException) { }
        }
        CompositionTarget.Rendering += Seen;
    }

    /// RAVN_SHOW=find|who|export|keys|settings|palette|timing|style walks to a part of the window, for its picture.
    private void Demo()
    {
        if (Environment.GetEnvironmentVariable("RAVN_SHOW") is not { } want) return;
        var later = new DispatcherTimer { Interval = TimeSpan.FromSeconds(3) };
        later.Tick += (_, _) =>
        {
            later.Stop();
            switch (want)
            {
                case "find": findText.Text = "Kari"; ShowFind(true); break;
                case "who": WhoAtCursor(); break;
                default: Do(want); break;
            }
        };
        later.Start();
    }
}
