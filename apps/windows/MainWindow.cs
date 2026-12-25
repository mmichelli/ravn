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
using Microsoft.Windows.AppLifecycle;
using Windows.ApplicationModel.DataTransfer;
using Windows.Storage;
using Windows.System;

namespace Ravn;

public sealed partial class MainWindow : Window
{
    private readonly Grid root = new();
    private readonly TextPane pane = new();
    private readonly TextBlock title = new() { Text = "Ravn", FontSize = 12, VerticalAlignment = VerticalAlignment.Center, TextTrimming = TextTrimming.CharacterEllipsis };
    private readonly StackPanel recent = new() { Spacing = 2 };
    private readonly ScrollViewer start = new();
    private readonly Grid edit = new() { Visibility = Visibility.Collapsed };
    private readonly InfoBar banner = new() { IsOpen = false, IsClosable = false, Severity = InfoBarSeverity.Warning };
    private readonly ProgressBar progress = new() { Maximum = 1, Visibility = Visibility.Collapsed, VerticalAlignment = VerticalAlignment.Top };
    private readonly StackPanel finding = new() { Visibility = Visibility.Collapsed, Spacing = 6, MaxWidth = 720, Padding = new Thickness(12, 4, 12, 8) };
    private readonly StackPanel also = new() { Orientation = Orientation.Horizontal, Spacing = 6, Visibility = Visibility.Collapsed };
    private readonly Grid replacing = new() { ColumnSpacing = 6 };
    private readonly TextBox findText = new(), withText = new();
    private readonly TextBlock count = Quiet("", 14), time = Figures("0:00"), length = Figures(""), speed = Figures("1.0×"), note = Quiet("", 12);
    private readonly CheckBox whole = new() { MinWidth = 0 };
    private readonly Slider place = new() { Minimum = 0, Maximum = 1, StepFrequency = 0.1, SmallChange = 5, LargeChange = 30, IsThumbToolTipEnabled = false, VerticalAlignment = VerticalAlignment.Center };
    private readonly Border toast = new() { Visibility = Visibility.Collapsed, CornerRadius = new CornerRadius(8), BorderThickness = new Thickness(1), Padding = new Thickness(16, 8, 8, 8), Margin = new Thickness(24, 0, 24, 14),
        HorizontalAlignment = HorizontalAlignment.Center, VerticalAlignment = VerticalAlignment.Bottom, MaxWidth = 640 };
    private Button play = null!, follow = null!, undo = null!, redo = null!, doubt = null!, openButton = null!;
    private readonly List<Control> forText = new();   // what can be used only when there is a text

    private readonly Player? player;
    private bool following = true, moving, asked, mayClose;
    private int closingId;
    private string? sound;   // the recording that is loaded
    private JsonNode? hello;
    private readonly Dictionary<string, string> words = new();
    private double stepBack = 1.5;
    private readonly DispatcherTimer clock = new() { Interval = TimeSpan.FromMilliseconds(40) }, quiet = new();
    private AppInstance? mine;

    /// A text in the user's language, as the core has it, with each `{name}` in it filled in.
    private string T(string text, params (string Name, object Value)[] with)
    {
        var said = words.GetValueOrDefault(text, text);
        return with.Length == 0 ? said : Regex.Replace(said, @"\{(\w+)\}", m => with.FirstOrDefault(w => w.Name == m.Groups[1].Value) is { Name: not null } found ? found.Value.ToString()! : m.Value);
    }

    public MainWindow(string? file)
    {
        Title = "Ravn";
        Content = root;
        SystemBackdrop = new MicaBackdrop();
        root.Style = Theme.Style("RavnGround");
        AppWindow.Resize(new Windows.Graphics.SizeInt32(1100, 820));
        var icon = Path.Combine(AppContext.BaseDirectory, "ravn.ico");
        if (File.Exists(icon)) AppWindow.SetIcon(icon);
        try { player = new Player(DispatcherQueue); } catch (Exception e) { App.Note(e); }
        if (player is not null) player.Ended += whole => { ShowPlay(); if (!whole) Toast(T("This computer cannot play the recording. The text can still be corrected.")); };

        // The words come from the core, so the page is made when it has answered.
        var begun = Start(said =>
        {
            if (hello is not null) return;
            hello = said.DeepClone();
            foreach (var (english, shown) in said["words"]!.AsObject()) words[english] = shown!.GetValue<string>();
            stepBack = said["settings"]?["step_back"]?.GetValue<double>() ?? stepBack;
            Build(icon);
            if (file is not null) Open(file);
            Demo();
        });
        if (!begun) { Build(icon); root.Loaded += (_, _) => Banner(T("A part of Ravn is missing, or something has blocked it. Install Ravn again."), null); }

        AppWindow.Closing += (_, e) => { if (mayClose || service is null || !IsOpen) return; e.Cancel = true; Leave(lose: false); };
        Closed += (_, _) => { clock.Stop(); quiet.Stop(); soon.Stop(); player?.Close(); service?.Close(); mine?.UnregisterKey(); };
    }

    // ---- how it is made ----

    private static TextBlock Quiet(string text, double size) => new() { Text = text, FontSize = size, Style = Theme.Style("RavnQuiet"), VerticalAlignment = VerticalAlignment.Center, TextTrimming = TextTrimming.CharacterEllipsis };
    private static TextBlock Figures(string text) { var t = Quiet(text, 14); t.MinWidth = 44; Typography.SetNumeralAlignment(t, FontNumeralAlignment.Tabular); return t; }

    /// A button with only a picture on it: its tip is also its name.  Clicking it leaves the cursor in the text.
    private Button Icon(string glyph, string tip, Action run, bool needsText = true)
    {
        var b = new Button { Content = new FontIcon { Glyph = glyph, FontSize = 16 }, Width = 40, Height = 36, Padding = new Thickness(0), Background = new SolidColorBrush(Microsoft.UI.Colors.Transparent),
            BorderThickness = new Thickness(0), AllowFocusOnInteraction = false };
        Name(b, T(tip));
        b.Click += (_, _) => run();
        if (needsText) forText.Add(b);
        return b;
    }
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

    private void Build(string icon)
    {
        ExtendsContentIntoTitleBar = true;
        var caption = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 12, Height = 32, Padding = new Thickness(12, 0, 0, 0) };
        if (File.Exists(icon)) caption.Children.Add(new Image { Source = new Microsoft.UI.Xaml.Media.Imaging.BitmapImage(new Uri(icon)), Width = 16, Height = 16 });
        caption.Children.Add(title);
        // Something to take hold of, all the way across.
        var bar = new Grid { Background = new SolidColorBrush(Microsoft.UI.Colors.Transparent) };
        bar.Children.Add(caption);
        SetTitleBar(bar);

        var menu = new MenuFlyout();
        void Item(string text, Action run, string keys = "", bool needsText = true)
        {
            var item = new MenuFlyoutItem { Text = T(text), KeyboardAcceleratorTextOverride = keys };
            item.Click += (_, _) => run();
            if (needsText) forText.Add(item);
            menu.Items.Add(item);
        }
        Item("Find and replace", () => ShowFind(true), "Ctrl+H");
        Item("Who says this?", WhoAtCursor);
        Item("Copy as a quote", Quote, "Ctrl+Shift+C");
        Item("Earlier versions", Earlier);
        menu.Items.Add(new MenuFlyoutSeparator());
        Item("Settings", () => _ = Settings(), "Ctrl+,", needsText: false);
        Item("Keys", () => _ = Keys(), "F1", needsText: false);
        Item("About Ravn", () => _ = About(), needsText: false);
        var more = Icon("\uE712", "Menu", () => { }, needsText: false);
        more.Flyout = menu;
        var export = Worded("Export", () => _ = Export(), "Save the text for another program (Ctrl+E)");
        forText.Add(export);
        openButton = Icon("\uE8E5", "Open a recording or a transcript (Ctrl+O)", () => _ = Choose(), needsText: false);
        undo = Icon("\uE7A7", "Undo (Ctrl+Z)", () => Change("undo"));
        redo = Icon("\uE7A6", "Redo (Ctrl+Shift+Z)", () => Change("redo"));
        var tools = Beside(new Grid { ColumnSpacing = 4, Padding = new Thickness(8, 2, 8, 4) }, 3, openButton, undo, redo, new Grid(), Icon("\uE721", "Find (Ctrl+F)", () => ShowFind(false)), export, more);

        BuildStart();
        BuildEdit();
        var body = new Grid();
        body.Children.Add(start);
        body.Children.Add(edit);
        Stack(root, 3, bar, tools, banner, body);
        toast.Style = Theme.Style("RavnToast");
        Grid.SetRow(toast, 3);
        root.Children.Add(toast);

        root.AllowDrop = true;
        root.DragOver += (_, e) => { if (e.DataView.Contains(StandardDataFormats.StorageItems)) e.AcceptedOperation = DataPackageOperation.Copy; };
        root.Drop += async (_, e) =>
        {
            if (!e.DataView.Contains(StandardDataFormats.StorageItems)) return;
            var wait = e.GetDeferral();
            try { if ((await e.DataView.GetStorageItemsAsync()).OfType<StorageFile>().FirstOrDefault() is { } f) Open(f.Path); } finally { wait.Complete(); }
        };
        root.PreviewKeyDown += (_, e) => { if (!e.Handled) e.Handled = Key(e.Key, Held(VirtualKey.Control), Held(VirtualKey.Shift), Held(VirtualKey.Menu)); };
        var ticks = 0;
        clock.Tick += (_, _) => { if (player?.Playing == true) { ShowTime(); ShowSaid(); } if (++ticks % 50 == 0) KeepPlace(); };
        clock.Start();
        soon.Tick += (_, _) => FindAgain();
        quiet.Tick += (_, _) => { quiet.Stop(); toast.Visibility = Visibility.Collapsed; };
        foreach (var c in forText) c.IsEnabled = false;
    }

    private void BuildStart()
    {
        var drop = new StackPanel { Spacing = 12, Padding = new Thickness(44, 36, 44, 36) };
        var head = new TextBlock { Text = T("Drop a recording here"), Style = Theme.Style("TitleTextBlockStyle"), TextAlignment = TextAlignment.Center, TextWrapping = TextWrapping.Wrap };
        AutomationProperties.SetHeadingLevel(head, AutomationHeadingLevel.Level1);
        drop.Children.Add(head);
        drop.Children.Add(new TextBlock { Text = T("Ravn writes down what is said, on this computer. Then you correct it while you listen."), FontSize = 16, TextWrapping = TextWrapping.Wrap, TextAlignment = TextAlignment.Center, MaxWidth = 400, Style = Theme.Style("RavnQuiet") });
        var choose = new Button { Content = T("Choose a file…"), Style = Accent, HorizontalAlignment = HorizontalAlignment.Center, Margin = new Thickness(0, 8, 0, 0) };
        choose.Click += (_, _) => _ = Choose();
        drop.Children.Add(choose);
        var frame = new Grid();
        // A border cannot be dashed; the edge of a rectangle can.
        frame.Children.Add(new Microsoft.UI.Xaml.Shapes.Rectangle { RadiusX = 8, RadiusY = 8, StrokeThickness = 2, StrokeDashArray = new DoubleCollection { 4, 3 }, Style = Theme.Style("RavnDrop"), Opacity = 0.6 });
        frame.Children.Add(drop);
        foreach (var r in hello?["recent"]?.AsArray() ?? new JsonArray())
        {
            var path = r!["path"]!.GetValue<string>();
            var row = Listed(r["name"]!.GetValue<string>(), r["folder"]?.GetValue<string>() ?? "", "");
            row.Click += (_, _) => Open(path);
            recent.Children.Add(row);
        }
        var page = new StackPanel { Spacing = 22, MaxWidth = 560, VerticalAlignment = VerticalAlignment.Center, Margin = new Thickness(24, 24, 24, 48) };
        page.Children.Add(frame);
        page.Children.Add(recent);
        start.Content = page;
    }

    /// A row that can be pressed: a name, what there is to say about it, and something at the end.
    private static Button Listed(string name, string about, string end)
    {
        var both = new StackPanel { Spacing = 2 };
        both.Children.Add(new TextBlock { Text = name, TextWrapping = TextWrapping.Wrap });
        if (about.Length > 0) both.Children.Add(Quiet(about, 12));
        var row = Beside(new Grid { ColumnSpacing = 12 }, 0, both, end.Length > 0 ? Quiet(end, 12) : new FontIcon { Glyph = "\uE76C", FontSize = 12 });
        var b = new Button { Content = row, HorizontalAlignment = HorizontalAlignment.Stretch, HorizontalContentAlignment = HorizontalAlignment.Stretch, Padding = new Thickness(14, 10, 14, 10) };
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
        finding.Children.Add(Beside(new Grid { ColumnSpacing = 6 }, 0, findText, count, Icon("\uE70E", "The one before (Shift+Enter)", () => GoMatch(false)), Icon("\uE70D", "The next (Enter)", () => GoMatch(true)), whole));
        finding.Children.Add(new ScrollViewer { Content = also, HorizontalScrollBarVisibility = ScrollBarVisibility.Auto, VerticalScrollBarVisibility = ScrollBarVisibility.Disabled, HorizontalScrollMode = ScrollMode.Auto });
        finding.Children.Add(Beside(replacing, 0, withText, Worded("Replace", () => Replace(false)), Worded("Replace all", () => Replace(true))));
        findText.TextChanged += (_, _) => Sought();
        findText.KeyDown += (_, e) => { if (e.Key == VirtualKey.Enter) { GoMatch(!Held(VirtualKey.Shift)); e.Handled = true; } };
        withText.KeyDown += (_, e) => { if (e.Key == VirtualKey.Enter) { Replace(false); e.Handled = true; } };
        whole.Click += (_, _) => FindAgain(go: true);

        // The text.
        var page = new Grid { Style = Theme.Style("RavnPage"), BorderThickness = new Thickness(0, 1, 0, 1) };
        follow = Worded("Back to the sound", () => { following = true; ShowFollow(); ShowSaid(always: true); });
        (follow.Style, follow.HorizontalAlignment, follow.VerticalAlignment, follow.Margin, follow.Visibility) = (Accent, HorizontalAlignment.Center, VerticalAlignment.Bottom, new Thickness(0, 0, 0, 14), Visibility.Collapsed);
        foreach (var part in new FrameworkElement[] { pane, progress, follow }) page.Children.Add(part);
        var box = pane.Box;
        pane.Edited += Look;
        pane.WhoAsked += Who;
        box.TextCompositionStarted += (_, _) => Composing(true);
        box.TextCompositionEnded += (_, _) => Composing(false);
        box.LostFocus += (_, _) => { if (composing) Composing(false); };
        box.Paste += (_, e) => { e.Handled = true; _ = Paste(); };
        // The box handles these itself, so it has to be asked to pass them on.
        var playing = false;
        box.AddHandler(UIElement.PointerPressedEvent, new PointerEventHandler((_, _) => { playing = Held(VirtualKey.Control); if (!playing) StopFollowing(); }), true);
        box.AddHandler(UIElement.PointerReleasedEvent, new PointerEventHandler((_, e) =>
        {
            if (!playing) return;
            playing = false;
            var at = pane.CharacterAt(e.GetCurrentPoint(box).Position);
            pane.Select(at, show: false);
            PlayFrom(at);
        }), true);
        box.AddHandler(UIElement.PointerWheelChangedEvent, new PointerEventHandler((_, _) => StopFollowing()), true);
        pane.Beside.AddHandler(UIElement.PointerWheelChangedEvent, new PointerEventHandler((_, _) => StopFollowing()), true);

        // What plays it.
        doubt = Worded("Next doubtful word", () => GoDoubt(false), "Go to the next word the model was unsure of (F8)");
        doubt.Visibility = Visibility.Collapsed;
        var line = Beside(new Grid { ColumnSpacing = 8, Padding = new Thickness(16, 8, 12, 0) }, 0, note, doubt, Worded("Checked to here", () => Checked(true), "Mark the text above the cursor as checked (Ctrl+Enter)"));
        play = Icon("\uE768", "Play (Tab)", Toggle);
        (play.Style, play.Width, play.Height, play.CornerRadius) = (Accent, 40, 40, new CornerRadius(20));
        play.ClearValue(Control.BackgroundProperty);
        place.ValueChanged += (_, e) => { if (moving) return; Seek(e.NewValue); following = true; ShowSaid(always: true); };
        var bar = Beside(new Grid { ColumnSpacing = 8, Padding = new Thickness(12, 4, 12, 10) }, 4, Icon("\uEB9E", "Five seconds back (Alt+←)", () => Skip(-5)), play, Icon("\uEB9D", "Five seconds on (Alt+→)", () => Skip(5)),
            time, place, length, speed, Icon("\uE738", "Slower (Alt+−)", () => Faster(-0.1)), Icon("\uE710", "Faster (Alt++)", () => Faster(0.1)));
        Stack(edit, 1, finding, page, line, bar);
    }

    // ---- keys ----

    private static bool Held(VirtualKey key) => InputKeyboardSource.GetKeyStateForCurrentThread(key).HasFlag(Windows.UI.Core.CoreVirtualKeyStates.Down);

    /// Before the box sees it.  True: it was for the window.
    private bool Key(VirtualKey key, bool ctrl, bool shift, bool alt)
    {
        // The keys of an input method are its own.  Ctrl with Alt is AltGr, which only chooses a sign.
        if (composing || (ctrl && alt)) return false;
        var focus = FocusManager.GetFocusedElement(root.XamlRoot);
        var text = ReferenceEquals(focus, pane.Box);
        Measure("typed", when: text && !ctrl && !alt && key is VirtualKey.Space or (>= VirtualKey.A and <= VirtualKey.Z));
        switch (key)
        {
            case VirtualKey.O when ctrl && !shift: _ = Choose(); return true;
            case VirtualKey.W when ctrl && !shift: Leave(lose: false); return true;
            case VirtualKey.F1: _ = Keys(); return true;
            case (VirtualKey)188 when ctrl: _ = Settings(); return true;   // the comma
        }
        if (!IsOpen) return false;
        Action? run = (key, ctrl, shift, alt) switch
        {
            // Tab plays, so there have to be other ways out of the text.
            (VirtualKey.Tab, false, false, false) when text => Toggle,
            (VirtualKey.Tab, false, true, false) when text => () => openButton.Focus(FocusState.Keyboard),
            (VirtualKey.F6, false, _, false) => () => { if (text) play.Focus(FocusState.Keyboard); else pane.Box.Focus(FocusState.Keyboard); },
            (VirtualKey.Escape, false, false, false) when finding.Visibility == Visibility.Visible => HideFind,
            (VirtualKey.Space, true, false, _) => Toggle,
            (VirtualKey.J, true, false, _) => () => PlayFrom(pane.Cursor),
            (VirtualKey.Left, false, false, true) => () => Skip(-5),
            (VirtualKey.Right, false, false, true) => () => Skip(5),
            ((VirtualKey)189 or VirtualKey.Subtract, false, _, true) => () => Faster(-0.1),
            ((VirtualKey)187 or VirtualKey.Add, false, _, true) => () => Faster(0.1),
            // In the fields of the find bar these are the field's own.
            (VirtualKey.Z, true, false, _) when focus is not TextBox => () => Change("undo"),
            (VirtualKey.Z, true, true, _) or (VirtualKey.Y, true, false, _) when focus is not TextBox => () => Change("redo"),
            (VirtualKey.F, true, false, _) => () => ShowFind(false),
            (VirtualKey.H, true, false, _) => () => ShowFind(true),
            (VirtualKey.F7, false, false, false) => GoUnchecked,
            (VirtualKey.F8, false, _, false) => () => GoDoubt(back: shift),
            (VirtualKey.Enter, true, _, _) => () => Checked(!shift),
            (VirtualKey.Up, true, false, _) when text => () => GoTurn(-1),
            (VirtualKey.Down, true, false, _) when text => () => GoTurn(1),
            (VirtualKey.E, true, false, _) => () => _ = Export(),
            (VirtualKey.C, true, true, _) => Quote,
            ( >= VirtualKey.Number1 and <= VirtualKey.Number9, true, false, _) => () => Give(key - VirtualKey.Number1),
            // Another kind of line break to rich edit, but not to a transcript.
            (VirtualKey.Enter, false, true, false) when text => () => pane.Box.Document.Selection.TypeText("\r"),
            _ => null,
        };
        if (run is not null) { run(); return true; }
        if (text && !ctrl && key is (VirtualKey.Up or VirtualKey.Down or VirtualKey.PageUp or VirtualKey.PageDown)) StopFollowing();
        // Rich edit has keys for centring, bullets and raised letters.  Here there is only text.
        var sign = key is (>= VirtualKey.Number0 and <= VirtualKey.Z) or >= (VirtualKey)186;
        return text && ctrl && sign && key is not (VirtualKey.A or VirtualKey.C or VirtualKey.V or VirtualKey.X);
    }

    /// Only the words: no colours, no pictures.
    private async Task Paste()
    {
        try
        {
            var there = Clipboard.GetContent();
            if (!there.Contains(StandardDataFormats.Text)) return;
            var text = (await there.GetTextAsync()).Replace("\r\n", "\r").Replace('\n', '\r');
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
        title.Text = Title = $"{state["title"]!.GetValue<string>()} – Ravn";
        var many = state["duration"]!.GetValue<double>();
        moving = true;
        place.Maximum = Math.Max(0.1, many);
        moving = false;
        length.Text = Clock(many);
        note.Text = state["note"]!.GetValue<string>();
        ToolTipService.SetToolTip(note, note.Text);
        doubt.Visibility = state["doubtful"]!.GetValue<int>() > 0 ? Visibility.Visible : Visibility.Collapsed;
        progress.Visibility = state["progress"] is not null ? Visibility.Visible : Visibility.Collapsed;
        progress.Value = state["progress"]?.GetValue<double>() ?? 0;
        foreach (var c in forText) c.IsEnabled = true;
        undo.IsEnabled = state["undo"]!.GetValue<bool>();
        redo.IsEnabled = state["redo"]!.GetValue<bool>();
        Banner(state["banner"]?["text"]?.GetValue<string>(), state["banner"]?["button"]?.GetValue<string>());
        if (state["recording"]?.GetValue<string>() is { } recording && recording != sound) FindSound(recording, startAt);
    }

    private string bannerSays = "";
    /// What is wrong or unfinished, and what can be done about it.
    private void Banner(string? text, string? button)
    {
        if (bannerSays == text + "\n" + button) return;
        bannerSays = text + "\n" + button;
        banner.IsOpen = text is not null;
        banner.Message = text ?? "";
        banner.ActionButton = null;
        if (button is null) return;
        var b = new Button { Content = button };
        b.Click += (_, _) => { if (state?["recording"] is null) _ = ChooseSound(); else Ask("listen"); };
        banner.ActionButton = b;
    }

    /// Something to say for a moment, and perhaps something to do about it.
    private void Toast(string text, string? button = null, Action? run = null)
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
        quiet.Interval = TimeSpan.FromSeconds(Math.Clamp(3 + text.Length / 15.0, 5, 12));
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
        list.Children.Add(Head("Who says this?"));
        for (var i = 0; i < people.Count; i++)
        {
            var (name, who) = people[i];
            var row = Beside(new Grid { ColumnSpacing = 10 }, 1, new FontIcon { Glyph = "\uE73E", FontSize = 14, Opacity = who == now ? 1 : 0 }, new TextBlock { Text = name }, Quiet(i < 9 ? $"Ctrl+{i + 1}" : "", 12));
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
        Field("Somebody else", name => At("somebody", () => { var h = Here(); h["text"] = name; return h; })).PlaceholderText = T("Somebody else");
        if (people.FirstOrDefault(p => p.Who == now) is { Name: not null } named)
        {
            list.Children.Add(Head("Name, everywhere"));
            var field = Field("Name, everywhere", name => At("rename", () => new JsonObject { ["who"] = named.Who, ["text"] = name }));
            field.Text = named.Name;
            // The name is what one comes here for, as long as it is only a number.
            if (char.IsDigit(named.Name[^1])) flyout.Opened += (_, _) => { field.Focus(FocusState.Programmatic); field.SelectAll(); };
        }
        flyout.Closed += (_, _) => pane.Box.Focus(FocusState.Programmatic);
        flyout.ShowAt(pane, new FlyoutShowOptions { Position = where, Placement = FlyoutPlacementMode.BottomEdgeAlignedLeft });
    }

    // ---- find and replace ----

    private bool lookingFor, lookAgain, goThen;

    private void ShowFind(bool replace)
    {
        replacing.Visibility = replace ? Visibility.Visible : Visibility.Collapsed;
        finding.Visibility = Visibility.Visible;
        var (from, to) = pane.Selected;
        var text = pane.Read();
        var some = text[Math.Min(from, text.Length)..Math.Min(to, text.Length)];
        if (some.Length > 0 && !some.Contains('\n')) findText.Text = some;
        findText.Focus(FocusState.Programmatic);
        findText.SelectAll();
        FindAgain();
    }
    private void HideFind()
    {
        finding.Visibility = Visibility.Collapsed;
        pane.Found = Array.Empty<(int, int)>();
        pane.Draw();
        pane.Box.Focus(FocusState.Programmatic);
    }

    /// Other spellings of what is looked for that the user has taken along.
    private readonly HashSet<string> alsoTaken = new();
    private string alsoShown = "";

    /// What is looked for is another now.
    private void Sought() { alsoTaken.Clear(); FindSoon(go: true); }

    /// When the typing pauses: a single letter stands in so many places that looking for it is slow in a long text.
    private void FindSoon(bool go = false) { goThen |= go; soon.Stop(); soon.Start(); }
    private readonly DispatcherTimer soon = new() { Interval = TimeSpan.FromMilliseconds(250) };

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
            var (places, gone) = (said["places"]!.AsArray().Select(p => Spot(p)!.Value).ToArray(), goThen);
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
        pane.Select(match.At, match.Length);
        pane.Gone = match.At;
        CountMatches();
        pane.Draw();
    }

    private void CountMatches()
    {
        var at = pane.Selected.From;
        var i = pane.Found.ToList().FindIndex(m => m.At == at);
        if (findText.Text.Length == 0) count.Text = "";
        else if (pane.Found.Count == 0) count.Text = T("None");
        else if (i >= 0) count.Text = T("{n} of {all}", ("n", i + 1), ("all", pane.Found.Count));
        else count.Text = pane.Found.Count.ToString();
    }

    private void GoMatch(bool on)
    {
        // Enter, before it has been looked for: that comes first, and goes to the first one.
        if (soon.IsEnabled) { FindAgain(go: true); return; }
        var (at, all) = (pane.Selected.From, pane.Found);
        if (all.Count == 0) return;
        var to = on ? all.FirstOrDefault(m => m.At > at, all[0]) : all.LastOrDefault(m => m.At < at, all[^1]);
        GoTo(to);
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
            if (stepBack > 0) player.Seek(player.Time - stepBack * player.Speed);
            KeepPlace();
        }
        else { following = true; player.Play(); }
        ShowPlay();
    }

    private void PlayFrom(int at) => At("time", () => new JsonObject { ["at"] = at }, said =>
    {
        if (player is null || sound is null) return;
        player.Seek(said["time"]!.GetValue<double>());
        player.Play();
        following = true;
        ShowPlay();
    });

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
    }

    private void StopFollowing() { following = false; ShowFollow(); }
    private void ShowFollow() => follow.Visibility = !following && player?.Playing == true ? Visibility.Visible : Visibility.Collapsed;

    /// Mark the word that is being said, and keep it in sight while the view follows.  Asked for again at the next
    /// tick, so an answer about a text that has just been typed in is let go.
    private void ShowSaid(bool always = false)
    {
        if (!IsOpen || (asked && !always) || !sheet.Settled) return;
        asked = true;
        Ask("said", new JsonObject { ["time"] = player?.Time ?? 0 }, said => { asked = false; if (sheet.Settled) pane.Say(Spot(said["place"]), following, always); });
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
        pane.Open(whole);
        (start.Visibility, edit.Visibility) = (Visibility.Collapsed, Visibility.Visible);
        toast.Margin = new Thickness(24, 0, 24, 118);   // over what plays it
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

    /// RAVN_SHOW=find|who|export|keys|settings walks to a part of the window, for its picture.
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
                case "export": _ = Export(); break;
                case "keys": _ = Keys(); break;
                case "settings": _ = Settings(); break;
            }
        };
        later.Start();
    }
}
