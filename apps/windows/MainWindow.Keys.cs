// Everything that can be done, by the names the core has for it (crates/core/src/keys.rs): the keys, the tips, the list of
// commands and the list of keys are all made from the core's list.
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Text.Json.Nodes;
using Microsoft.UI.Input;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Input;
using Windows.System;

namespace Ravn;

public sealed partial class MainWindow
{
    private Keymap keymap = new(Array.Empty<(string, string)>());
    private Dictionary<string, string> shownKeys = new();
    /// What says a key, and is told again when the user has changed it.
    private readonly List<Action> keyed = new();
    private string? keysFile;
    private DateTime keysRead;

    /// Those that are the app's; the other commands that keys have are only for the text, and the core does them.
    private HashSet<string> actions = new();
    private readonly Hands hands;
    /// The sets of keys there are: "vim", and what it is called.
    private List<(string Id, string Name)> sets = new();

    private string KeyOf(string id) => shownKeys.GetValueOrDefault(id, "");
    private void Tip(FrameworkElement what, string says, string id)
    {
        void Tell() => ToolTipService.SetToolTip(what, KeyOf(id) is { Length: > 0 } key ? $"{says} ({key})" : says);
        if (what is not Button { Content: string }) AutomationProperties.SetName(what, says);
        Tell();
        keyed.Add(Tell);
    }

    private DateTime KeysChanged() { try { return keysFile is null ? default : File.GetLastWriteTimeUtc(keysFile); } catch (Exception e) when (e is IOException or UnauthorizedAccessException) { return keysRead; } }

    /// Read the user's keys: at the beginning, and whenever the file is saved.  The core tells what is wrong in it.
    private void ReadKeys(bool open = false)
    {
        keysRead = KeysChanged();
        Ask("keymap", new JsonObject { ["on"] = open }, said =>
        {
            if (said["keys"] is null) return;
            keymap = new Keymap(said["keys"]!.AsArray().Select(k => (k![0]!.GetValue<string>(), k[1]!.GetValue<string>())));
            shownKeys = said["shown"]!.AsObject().ToDictionary(k => k.Key, k => k.Value!.GetValue<string>());
            actions = shownKeys.Keys.ToHashSet();
            sets = said["sets"]!.AsArray().Select(k => (k![0]!.GetValue<string>(), k[1]!.GetValue<string>())).ToList();
            hands.Choose(said["chosen"]!.GetValue<string>(), said["block"]!.GetValue<bool>());
            foreach (var tell in keyed) tell();
            if (keysFile is null || open) { keysFile = said["path"]!.GetValue<string>(); keysRead = KeysChanged(); }
            if (!open) return;
            try { Process.Start(new ProcessStartInfo(keysFile) { UseShellExecute = true })?.Dispose(); }
            catch (System.ComponentModel.Win32Exception) { Toast(T("Your keys are in {path}", ("path", keysFile))); }
        });
    }

    private void ChooseKeys(string id)
    {
        Ask("settings", new JsonObject { ["keys"] = id });
        ReadKeys();
    }

    private static readonly HashSet<string> WithoutText = new() { "palette", "open", "import", "settings", "keys", "keymap", "keys-vscode", "keys-vim", "keys-emacs", "about", "close" };

    /// An action that a key has.
    private void Act(string id)
    {
        // Emacs looks further with the key it looks with.
        if (id == "find" && hands.Chosen == "emacs" && IsShown(finding) && !InText && findText.Text.Length > 0) { GoMatch(true); return; }
        // The keys that come before the list of commands is there are for its field, and not for the text.
        if (id == "palette") { hands.Hold(done => _ = Palette(done)); return; }
        Do(id);
    }

    // ---- what the hands ask of the window (Hands.cs) ----

    public bool InText => IsOpen && ReferenceEquals(FocusManager.GetFocusedElement(root.XamlRoot), pane.Box);
    bool IHanded.HalfPressed => keymap.Waits;
    (int Anchor, int Active) IHanded.Picked { get => pane.Ends; set { StopFollowing(); pane.Pick(value); } }
    bool IHanded.Behind { get { Look(); return sheet.Waiting; } }
    bool IHanded.Away { get { Look(); return !sheet.Settled && !pane.Holds(pane.Ends.Active); } }
    void IHanded.WhenTold(Action then) => next.Enqueue(then);
    void IHanded.Stand(int at) => pane.Stand(at);
    void IHanded.AskHands(string cmd, Func<JsonObject> with, Action<JsonNode> then) => Change(cmd, with, then);
    void IHanded.Put(Edit change)
    {
        sheet.Wait(pane.Caret);
        selected = pane.Ends;
        Answered(change);
        StopFollowing();
        // The places of the words are others now.
        pane.Say(null, false);
        showSaid = cueStale = true;
        pane.Pick(pane.Ends);
        if (IsShown(finding)) FindSoon();
    }
    void IHanded.PutOnClipboard(string text) { if (TextPane.PutOnClipboard(text)) ours = GetClipboardSequenceNumber(); }
    /// Windows counts each time that something is put on the clipboard.
    private uint ours;
    [DllImport("user32.dll")] private static extern uint GetClipboardSequenceNumber();
    async void IHanded.Clipboard(Action<string, bool> then)
    {
        if (ours != 0 && ours == GetClipboardSequenceNumber()) { then("", true); return; }
        var text = "";
        try
        {
            var there = Windows.ApplicationModel.DataTransfer.Clipboard.GetContent();
            if (there.Contains(Windows.ApplicationModel.DataTransfer.StandardDataFormats.Text)) text = await there.GetTextAsync();
        }
        catch (COMException) { }   // another program has the clipboard just now
        then(text.Replace("\r\n", "\n").Replace('\r', '\n'), false);
    }
    void IHanded.GoRows(int rows, bool select, bool stay) { StopFollowing(); pane.GoRows(rows, select, stay); }
    void IHanded.GoHalves(int halves, bool select, bool stay) { StopFollowing(); pane.GoHalves(halves, select, stay); }
    void IHanded.Middle() { StopFollowing(); pane.Middle(); }
    void IHanded.Find(string text, bool on, Action done)
    {
        if (whole.IsChecked != true) whole.IsChecked = wholeOnce = true;
        if (findText.Text != text) { put = findText.Text = text; alsoTaken.Clear(); }
        GoMatch(on, done);
    }
    void IHanded.Run(string id, Action done)
    {
        switch (id)
        {
            case "palette": _ = Palette(done); break;
            case "find-next" or "find-back": GoMatch(id == "find-next", done); break;
            case "place-back" or "place-on": GoPlace(id == "place-on", done); break;
            default: Do(id); done(); break;
        }
    }
    void IHanded.ShowBlock() => pane.Blocks = hands.Block;

    /// Where one was in the text before a jump, or after it.
    private void GoPlace(bool on, Action done)
    {
        if (!IsOpen) { done(); return; }
        pane.Box.Focus(FocusState.Programmatic);
        hands.Go(on, done);
    }

    /// Do something by its name.
    private void Do(string id)
    {
        if (!IsOpen && !WithoutText.Contains(id)) return;
        switch (id)
        {
            case "palette": _ = Palette(() => { }); break;
            case "open": _ = Choose(); break;
            case "import": _ = Import(); break;
            case "export": _ = Export(); break;
            case "play": Toggle(); break;
            case "play-here": PlayFrom(pane.Cursor); break;
            case "back": Skip(-5); break;
            case "on": Skip(5); break;
            case "slower": Faster(-0.1); break;
            case "faster": Faster(0.1); break;
            case "undo" or "redo": Change(id); break;
            case "find": ShowFind(false); break;
            case "replace": ShowFind(true); break;
            case "find-next" or "find-back": GoMatch(id == "find-next"); break;
            case "place-back" or "place-on": hands.Hold(done => GoPlace(id == "place-on", done)); break;
            case "keys-vscode" or "keys-vim" or "keys-emacs": ChooseKeys(id["keys-".Length..]); break;
            case "doubt": GoDoubt(back: false); break;
            case "doubt-back": GoDoubt(back: true); break;
            case "checked": Checked(true); break;
            case "unchecked": Checked(false); break;
            case "go-on": GoUnchecked(); break;
            case "quote": Quote(); break;
            case "bold" or "italic" or "underline": GiveStyle(id); break;
            case "mark-yellow" or "mark-green" or "mark-blue": GiveStyle(id["mark-".Length..]); break;
            case "plain": GiveStyle(""); break;
            case "style": ShowCard(IsShown(style) ? null : style); break;
            case "larger": Dressed(d => d with { Size = d.Size + 1 }); break;
            case "smaller": Dressed(d => d with { Size = d.Size - 1 }); break;
            case "usual-size": Dressed(d => d with { Size = 17 }); break;
            case "timing": ShowTiming(); break;
            case "said-now": SaidNow(); break;
            case "fit": Fit(); break;
            case "another": Another(); break;
            case "video": ShowVideo(); break;
            case "subtitles": if (stage.Shown && !Untimed) ShowSubtitles(); break;
            case "subtitle-up": MoveSubtitle(0, 1); break;
            case "subtitle-down": MoveSubtitle(0, -1); break;
            case "subtitle-left": MoveSubtitle(-1, 0); break;
            case "subtitle-right": MoveSubtitle(1, 0); break;
            case "earlier": Earlier(); break;
            case "settings": _ = Settings(); break;
            case "keys": _ = Keys(); break;
            case "keymap": ReadKeys(open: true); break;
            case "about": _ = About(); break;
            case "close": Leave(lose: false); break;
            default: if (id.StartsWith("speaker-") && int.TryParse(id["speaker-".Length..], out var n)) Give(n - 1); break;
        }
    }

    // ---- a key that is pressed ----

    private static Stroke Named(VirtualKey key, bool ctrl, bool shift, bool alt)
    {
        var cmd = Held(VirtualKey.LeftWindows) || Held(VirtualKey.RightWindows);
        var word = key switch
        {
            VirtualKey.Enter => "enter", VirtualKey.Space => "space", VirtualKey.Tab => "tab", VirtualKey.Escape => "escape", VirtualKey.Back => "backspace", VirtualKey.Delete => "delete",
            VirtualKey.Up => "up", VirtualKey.Down => "down", VirtualKey.Left => "left", VirtualKey.Right => "right", VirtualKey.Home => "home", VirtualKey.End => "end", VirtualKey.PageUp => "pageup", VirtualKey.PageDown => "pagedown",
            >= VirtualKey.F1 and <= VirtualKey.F12 => $"f{key - VirtualKey.F1 + 1}",
            _ => "",
        };
        // AltGr only chooses a sign, and to Windows it is Ctrl and Alt.
        if (ctrl && Held(VirtualKey.RightMenu) && word.Length == 0 && Sign(key, shift, altGr: true) is { Length: > 0 } sign)
            return new Stroke((int)key, new[] { sign }, sign, "", sign, Dead: IsDead(key, shift, altGr: true));
        var names = Keymap.Names(ctrl, alt, shift, cmd, word.Length > 0 ? word : Sign(key, false), word.Length > 0 ? "" : Sign(key, true));
        var typed = ctrl || alt || cmd || word.Length > 0 && word != "space" ? "" : Sign(key, shift, caps: true);
        // "[" is on another key on many keyboards, so to Vim a sign is what it says and not where it is.
        var says = word.Length == 0 && Sign(key, shift) is { Length: 1 } s && (char.IsPunctuation(s[0]) || char.IsSymbol(s[0])) ? Keymap.Names(ctrl, alt, shift, cmd, s, "")[0] : names.FirstOrDefault() ?? "";
        return new Stroke((int)key, names, says, word, typed, ctrl, shift, alt, typed.Length > 0 && IsDead(key, shift));
    }
    /// What a key types on this keyboard, whatever else is held.
    private static string Sign(VirtualKey key, bool shift, bool altGr = false, bool caps = false) => Looked(key, shift, altGr, caps).Sign;
    private static bool IsDead(VirtualKey key, bool shift, bool altGr = false) => Looked(key, shift, altGr, false).Dead;
    private static (string Sign, bool Dead) Looked(VirtualKey key, bool shift, bool altGr, bool caps)
    {
        var (held, typed) = (new byte[256], new char[8]);
        if (shift) held[(int)VirtualKey.Shift] = 0x80;
        if (altGr) held[(int)VirtualKey.Control] = held[(int)VirtualKey.Menu] = 0x80;
        if (caps && InputKeyboardSource.GetKeyStateForCurrentThread(VirtualKey.CapitalLock).HasFlag(Windows.UI.Core.CoreVirtualKeyStates.Locked)) held[(int)VirtualKey.CapitalLock] = 1;
        // 4: only looked up, so that an accent waiting for its letter goes on waiting.
        var n = ToUnicodeEx((uint)key, 0, held, typed, typed.Length, 4, GetKeyboardLayout(0));
        return (n != 0 && !char.IsControl(typed[0]) ? typed[0].ToString() : "", n < 0);
    }
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] private static extern int ToUnicodeEx(uint key, uint scan, byte[] state, [Out] char[] typed, int size, uint flags, IntPtr layout);
    [DllImport("user32.dll")] private static extern IntPtr GetKeyboardLayout(uint thread);

    // ---- all commands ----

    private sealed record Found(string Id, string Name, string Key);
    private static List<Found> Actions(JsonNode said) => said["actions"]?.AsArray().Select(a => new Found(a!["id"]!.GetValue<string>(), a["name"]!.GetValue<string>(), a["key"]!.GetValue<string>())).ToList() ?? new();

    /// What cannot be done now, and what is called by the names of the people here.
    private JsonObject CalledNow()
    {
        var names = new JsonObject();
        if (!IsOpen) return names;
        var people = People();
        for (var i = 1; i <= 9; i++) names[$"speaker-{i}"] = i <= people.Count ? T("Change speaker to {name}", ("name", people[i - 1].Name)) : null;
        foreach (var id in new[] { "undo", "redo" }) if (!state![id]!.GetValue<bool>()) names[id] = null;
        if (!stage.Shown || Untimed) foreach (var id in new[] { "subtitles", "subtitle-up", "subtitle-down", "subtitle-left", "subtitle-right" }) names[id] = null;
        return names;
    }

    /// Everything that can be done now, found by typing.
    private async Task Palette(Action opened)
    {
        var field = new TextBox { PlaceholderText = T("Search commands") };
        AutomationProperties.SetName(field, T("Search commands"));
        var list = new ListView { SelectionMode = ListViewSelectionMode.Single, Height = 340, Width = 460, IsTabStop = false };
        AutomationProperties.SetName(list, T("Commands"));
        var none = Quiet(T("No matches"), 14);
        (none.HorizontalAlignment, none.VerticalAlignment, none.Margin, none.Visibility) = (HorizontalAlignment.Center, VerticalAlignment.Top, new Thickness(0, 24, 0, 0), Visibility.Collapsed);
        var under = new Grid();
        under.Children.Add(list);
        under.Children.Add(none);
        var page = new StackPanel { Spacing = 8 };
        page.Children.Add(field);
        page.Children.Add(under);
        var dialog = new ContentDialog { Content = page };
        AutomationProperties.SetName(dialog, T("Commands"));
        var (found, chosen, asked) = (new List<Found>(), (string?)null, 0);
        void Search() => asked = Ask("actions", new JsonObject { ["text"] = field.Text, ["names"] = CalledNow() }, said =>
        {
            // One that was asked before the last letter comes too late.
            if (said["id"]!.GetValue<int>() != asked) return;
            found = Actions(said);
            list.Items.Clear();
            foreach (var a in found)
            {
                var row = new ListViewItem { Content = Beside(new Grid { ColumnSpacing = 12 }, 0, new TextBlock { Text = a.Name, TextTrimming = TextTrimming.CharacterEllipsis }, Quiet(a.Key, 14)), HorizontalContentAlignment = HorizontalAlignment.Stretch };
                AutomationProperties.SetName(row, $"{a.Name} {a.Key}".Trim());
                row.Tapped += (_, _) => Run(list.Items.IndexOf(row));
                list.Items.Add(row);
            }
            none.Visibility = found.Count == 0 ? Visibility.Visible : Visibility.Collapsed;
            Mark(0);
        });
        void Mark(int i)
        {
            if (found.Count == 0) return;
            list.SelectedIndex = Math.Clamp(i, 0, found.Count - 1);
            list.ScrollIntoView(list.SelectedItem);
            // Typing goes on in the field, so the list has no focus to tell of.
            Speak(found[list.SelectedIndex].Name);
        }
        void Run(int i) { if (i < 0 || i >= found.Count) return; chosen = found[i].Id; dialog.Hide(); }
        field.TextChanged += (_, _) => Search();
        page.PreviewKeyDown += (_, e) =>
        {
            e.Handled = e.Key is VirtualKey.Down or VirtualKey.Up or VirtualKey.Enter;
            if (e.Key == VirtualKey.Enter) Run(list.SelectedIndex); else if (e.Handled) Mark(list.SelectedIndex + (e.Key == VirtualKey.Down ? 1 : -1));
        };
        // Once, also when it never opened.
        void Open() { var then = opened; opened = () => { }; then(); }
        dialog.Opened += (_, _) => { field.Focus(FocusState.Programmatic); DispatcherQueue.TryEnqueue(Microsoft.UI.Dispatching.DispatcherQueuePriority.Low, Open); };
        Search();
        await Ask(dialog);
        Open();
        // Once the list is gone, so that what is asked for has the window to itself.
        if (chosen is not null) Do(chosen);
    }

    /// All the keys there are, and the ones that cannot be changed.
    private Task Keys()
    {
        var shown = new TaskCompletionSource();
        Ask("actions", new JsonObject { ["all"] = true }, async said =>
        {
            var play = string.Join(", ", new[] { T("Tab"), KeyOf("play") }.Where(k => k.Length > 0));
            var rows = new List<(string What, string Key)> { (T("Play and stop"), play) };
            foreach (var (what, key) in new[] { ("Go to a sentence", "Click"), ("Play from a word", "Ctrl+click"), ("Previous or next turn", "Ctrl+↑ ↓"), ("Split a turn, or join two", "Enter, Backspace"), ("From the text to what plays it", "F6") }) rows.Add((T(what), T(key)));
            rows.Add((T("Show all commands"), KeyOf("palette")));
            rows.AddRange(Actions(said).Where(a => a.Id != "play" && a.Key.Length > 0).Select(a => (a.Name, a.Key)));
            var dialog = new ContentDialog { Title = T("Keyboard shortcuts"), CloseButtonText = T("Close"), PrimaryButtonText = T("Edit shortcuts"), DefaultButton = ContentDialogButton.Close,
                Content = Page(12, rows.Select(k => (UIElement)Beside(new Grid { ColumnSpacing = 24 }, 0, new TextBlock { Text = k.What, TextWrapping = TextWrapping.Wrap }, Quiet(k.Key, 14))).ToArray()) };
            if (await Ask(dialog) == ContentDialogResult.Primary) Do("keymap");
            shown.TrySetResult();
        });
        return shown.Task;
    }
}
