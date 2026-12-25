// What opens over the window: questions, lists to choose from, and files.
using System.Diagnostics;
using System.Text.Json.Nodes;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;
using Windows.ApplicationModel.DataTransfer;
using Windows.Storage.Pickers;

namespace Ravn;

public sealed partial class MainWindow
{
    private ContentDialog? over;

    /// Show a dialog, in place of the one there may be: WinUI has room for one.
    private async Task<ContentDialogResult> Ask(ContentDialog dialog)
    {
        dialog.XamlRoot = root.XamlRoot;
        over?.Hide();
        over = dialog;
        try
        {
            for (var tries = 0; ; tries++)
            {
                try { return await dialog.Raised().ShowAsync(); }
                // The one before is still on its way out.
                catch (System.Runtime.InteropServices.COMException) when (tries < 20) { await Task.Delay(50); }
            }
        }
        catch (System.Runtime.InteropServices.COMException e) { App.Note(e); return ContentDialogResult.None; }
        finally { if (over == dialog) over = null; }
    }

    private static ScrollViewer Page(double spacing, params UIElement[] parts)
    {
        var page = new StackPanel { Spacing = spacing, MinWidth = 380 };
        foreach (var part in parts) page.Children.Add(part);
        // Room for the bar that scrolls it, beside what is in it.
        return new ScrollViewer { Content = page, Padding = new Thickness(0, 0, 14, 0), Margin = new Thickness(0, 0, -14, 0) };
    }
    private TextBlock Said(string text, params (string, object)[] with) => new() { Text = T(text, with), TextWrapping = TextWrapping.Wrap, MaxWidth = 440, HorizontalAlignment = HorizontalAlignment.Left };

    /// A list to choose one thing from.  Choosing it shuts the list.
    private async Task Pick(string head, IEnumerable<(string Name, string About, string End, bool Can, Action Run)> all)
    {
        var dialog = new ContentDialog { Title = T(head), CloseButtonText = T("Cancel") };
        Action? chosen = null;
        dialog.Content = Page(4, all.Select(one =>
        {
            var row = Listed(one.Name, one.About, one.End);
            row.IsEnabled = one.Can;
            row.Click += (_, _) => { chosen = one.Run; dialog.Hide(); };
            return (UIElement)row;
        }).ToArray());
        await Ask(dialog);
        chosen?.Invoke();
    }

    // ---- questions ----

    /// What must be known before Ravn listens: the language, and for a new recording how many people there are.  Null: do not.
    private async Task<JsonObject?> AskSpoken(JsonNode ask, string button, bool many)
    {
        var choices = hello!["languages"]!.AsArray().Select(l => (Name: l!["name"]!.GetValue<string>(), Codes: l["codes"]!.AsArray().Select(c => c!.GetValue<string>()).ToArray())).ToList();
        var before = ask["languages"]?.AsArray().Select(c => c!.GetValue<string>()).ToArray() ?? Array.Empty<string>();
        // The last one chosen; the first time, the one the user reads.
        var likely = choices.FindIndex(c => c.Codes.SequenceEqual(before));
        if (before.Length == 0) likely = hello["language"]?.GetValue<string>() == "nb" ? 0 : 1;
        else if (likely < 0) likely = choices.Count - 1;
        var language = new ComboBox { Header = T("Language"), HorizontalAlignment = HorizontalAlignment.Stretch, ItemsSource = choices.Select(c => c.Name).ToList(),
            SelectedIndex = likely };
        var people = new ComboBox { Header = T("Speakers"), HorizontalAlignment = HorizontalAlignment.Stretch, ItemsSource = new List<string> { T("Find out"), "1", "2", "3", "4", "5", "6" }, SelectedIndex = 0 };
        var name = new TextBlock { Text = ask["name"]!.GetValue<string>(), TextWrapping = TextWrapping.Wrap, MaxWidth = 440, HorizontalAlignment = HorizontalAlignment.Left };
        var dialog = new ContentDialog { Title = T("New transcript"), Content = many ? Page(16, name, language, people) : Page(16, name, language), PrimaryButtonText = T(button), CloseButtonText = T("Cancel"), DefaultButton = ContentDialogButton.Primary };
        if (await Ask(dialog) != ContentDialogResult.Primary) return null;
        var codes = new JsonArray();
        foreach (var code in choices[language.SelectedIndex].Codes) codes.Add(code);
        var with = new JsonObject { ["languages"] = codes };
        if (many) with["people"] = people.SelectedIndex;
        return with;
    }
    private async Task AskRecording(string path, JsonNode ask)
    {
        if (await AskSpoken(ask, "Transcribe", many: true) is not { } with) return;
        with["path"] = path;
        Ask("begin", with, said => { if (said["opened"] is { } opened) _ = Opened(opened); });
    }

    /// Listen to the recording to give each word of the text the time it was said.
    private void Fit(JsonObject? with = null) => At("fit", () => with ?? new JsonObject(), said => { if (said["ask"] is { } ask) _ = AskFit(ask.DeepClone()); });
    private async Task AskFit(JsonNode ask) { if (await AskSpoken(ask, "Find the times", many: false) is { } with) Fit(with); }

    private async Task AskDownload(string size)
    {
        var text = Said("It downloads {size} from GitHub and Hugging Face, once. After that it needs no connection. Your recording and your text are never sent anywhere.", ("size", size));
        var dialog = new ContentDialog { Title = T("Ravn needs its speech models first"), Content = text, PrimaryButtonText = T("Download"), CloseButtonText = T("Not now"), DefaultButton = ContentDialogButton.Primary };
        if (await Ask(dialog) == ContentDialogResult.Primary) Ask("download");
    }

    private async Task AskToLose(string why)
    {
        var dialog = new ContentDialog { Title = T("Your last changes are not saved"), Content = new TextBlock { Text = why, TextWrapping = TextWrapping.Wrap }, PrimaryButtonText = T("Close anyway"), CloseButtonText = T("Keep it open"), DefaultButton = ContentDialogButton.Close };
        if (await Ask(dialog) == ContentDialogResult.Primary) Leave(lose: true);
    }

    // ---- files ----

    private async Task<string?> PickFile(IEnumerable<string> ends)
    {
        var picker = new FileOpenPicker();
        foreach (var end in ends) picker.FileTypeFilter.Add("." + end);
        WinRT.Interop.InitializeWithWindow.Initialize(picker, WinRT.Interop.WindowNative.GetWindowHandle(this));
        return (await picker.PickSingleFileAsync())?.Path;
    }
    private IEnumerable<string> Media => hello?["media"]?.AsArray().Select(m => m!.GetValue<string>()) ?? new[] { "mp3", "m4a", "wav" };
    /// Transcripts made elsewhere.
    private IEnumerable<string> Imports => hello?["imports"]?.AsArray().Select(m => m!.GetValue<string>()) ?? new[] { "docx", "txt", "srt", "vtt" };

    private async Task Choose() { if (await PickFile(Media.Concat(Imports).Append("ravn")) is { } path) Open(path); }
    private async Task Import() { if (await PickFile(Imports) is { } path) Open(path); }

    /// The recording is somewhere else, or it is another one of the same: the camera's, and not the recorder's.
    private void Another()
    {
        if (state?["progress"] is not null) Toast(T("Ravn is still writing. Choose another recording when it is done.")); else _ = ChooseSound();
    }
    private async Task ChooseSound()
    {
        if (await PickFile(Media) is not { } path) return;
        var other = state?["recording"]?.GetValue<string>() is { } was && was != path;
        if (other) startAt = 0;
        // Another one may begin at another moment.
        Ask("recording", new JsonObject { ["path"] = path }, _ => { if (other && state?["not_timed"] is null && !IsShown(timing)) ShowTiming(); });
    }

    private Task Export() => !IsOpen ? Task.CompletedTask : Pick("Export", (hello?["exports"]?.AsArray() ?? new JsonArray()).Select(e =>
    {
        var (to, name, end) = (e!["to"]!.GetValue<string>(), e["name"]!.GetValue<string>(), e["extension"]!.GetValue<string>());
        var can = !(Untimed && e["needs_times"]?.GetValue<bool>() == true);
        return (name, can ? e["about"]!.GetValue<string>() : T("Needs the time of each word"), "." + end, can, (Action)(() => _ = ExportTo(to, name, end)));
    }));

    private async Task ExportTo(string to, string name, string end)
    {
        var picker = new FileSavePicker { SuggestedFileName = state?["title"]?.GetValue<string>() ?? "Ravn" };
        picker.FileTypeChoices.Add(name, new List<string> { "." + end });
        WinRT.Interop.InitializeWithWindow.Initialize(picker, WinRT.Interop.WindowNative.GetWindowHandle(this));
        if ((await picker.PickSaveFileAsync())?.Path is not { } path) return;
        At("export", () => new JsonObject { ["to"] = to, ["path"] = path }, said =>
        {
            if (said["ok"]!.GetValue<bool>()) Toast(T("Saved {name}", ("name", Path.GetFileName(path))), T("Show"), () => Explorer($"/select,\"{path}\""));
        });
    }

    private static void Explorer(string what) { try { Process.Start("explorer.exe", what)?.Dispose(); } catch (System.ComponentModel.Win32Exception e) { App.Note(e); } }

    private void Quote()
    {
        if (pane.Selected is var (from, to) && from == to) { Toast(T("Select what you want to quote first.")); return; }
        At("quote", () => new JsonObject { ["from"] = pane.Selected.From, ["to"] = pane.Selected.To }, said =>
        {
            var data = new DataPackage();
            data.SetText(said["text"]!.GetValue<string>());
            Clipboard.SetContent(data);
            Toast(T("Copied, with who said it and when."));
        });
    }

    /// The transcript as it was at another time: opened beside this one, which stays as it is.
    private void Earlier() => Ask("versions", null, said =>
    {
        var all = said["versions"]?.AsArray() ?? new JsonArray();
        if (all.Count == 0) { Toast(T("There is no earlier version yet. Ravn keeps one for every hour you work.")); return; }
        _ = Pick("Earlier versions", all.Select(v =>
        {
            var (when, path) = (DateTimeOffset.FromUnixTimeSeconds(v!["when"]!.GetValue<long>()).LocalDateTime, v["path"]!.GetValue<string>());
            return (when.ToString("g"), T("Opens as a copy"), "", true, (Action)(() => Ask("restore", new JsonObject { ["path"] = path }, made => { if (made["path"]?.GetValue<string>() is { } copy) App.Another(copy); })));
        }).ToList());
    });

    // ---- the rest ----

    private async Task Settings()
    {
        var back = new NumberBox { Header = T("Rewind on pause"), Description = T("Seconds"), Minimum = 0, Maximum = 10, SmallChange = 0.5, Value = stepBack, SpinButtonPlacementMode = NumberBoxSpinButtonPlacementMode.Inline };
        // An empty field is not a number.
        back.ValueChanged += (_, e) => { if (double.IsNaN(e.NewValue)) { back.Value = stepBack; return; } stepBack = e.NewValue; Ask("settings", new JsonObject { ["step_back"] = stepBack }); };
        var goes = new ToggleSwitch { Header = T("Click text to jump in the recording"), IsOn = clickGoes };
        goes.Toggled += (_, _) => Ask("settings", new JsonObject { ["click_goes"] = clickGoes = goes.IsOn });
        var keys = new ComboBox { Header = T("Keyboard shortcuts"), ItemsSource = sets.Select(k => k.Name).ToList(), SelectedIndex = sets.FindIndex(k => k.Id == hands.Chosen), MinWidth = 160 };
        keys.SelectionChanged += (_, _) => { if (keys.SelectedIndex >= 0) ChooseKeys(sets[keys.SelectedIndex].Id); };
        var own = new ToggleSwitch { Header = T("Use system colours"), IsOn = !Theme.Own };
        // WinUI takes its colours as it starts.  That is said when it matters, and not before.
        var later = Quiet(T("In place of Ravn's own, from the next time Ravn is opened."), 14);
        later.Visibility = Visibility.Collapsed;
        own.Toggled += (_, _) => { Ask("settings", new JsonObject { ["computer_colours"] = own.IsOn }); later.Visibility = own.IsOn == Theme.Own ? Visibility.Visible : Visibility.Collapsed; };
        var voices = new StackPanel { Spacing = 8, Visibility = Visibility.Collapsed };
        void ShowVoices(JsonNode said)
        {
            var names = said["voices"]?.AsArray().Select(n => n!.GetValue<string>()).ToList() ?? new();
            voices.Children.Clear();
            voices.Visibility = names.Count > 0 ? Visibility.Visible : Visibility.Collapsed;
            voices.Children.Add(new TextBlock { Text = T("Saved voices") });
            foreach (var name in names)
            {
                var forget = Worded("Forget", () => Ask("voices", new JsonObject { ["forget"] = name }, ShowVoices));
                AutomationProperties.SetName(forget, $"{T("Forget")} {name}");
                voices.Children.Add(Beside(new Grid { ColumnSpacing = 12 }, 0, new TextBlock { Text = name, VerticalAlignment = VerticalAlignment.Center, TextTrimming = TextTrimming.CharacterEllipsis }, forget));
            }
        }
        Ask("voices", null, ShowVoices);
        var parts = new List<UIElement> { back, goes, keys, voices, own, later, Said("Transcripts are saved beside their recordings. When you delete one, delete its earlier versions here too.") };
        foreach (var (name, folder) in new[] { ("Earlier versions", "versions"), ("Speech models", "models") })
        {
            var path = hello?["folders"]?[folder]?.GetValue<string>() ?? Path.Combine(App.Data, folder);
            var row = Listed(T(name), path, "");
            row.Click += (_, _) => { Directory.CreateDirectory(path); Explorer($"\"{path}\""); };
            parts.Add(row);
        }
        await Ask(new ContentDialog { Title = T("Settings"), Content = Page(16, parts.ToArray()), CloseButtonText = T("Close") });
    }

    private async Task About()
    {
        var version = typeof(App).Assembly.GetName().Version?.ToString(3) ?? "";
        var site = new HyperlinkButton { Content = "ravn.michelli.no", NavigateUri = new Uri("https://ravn.michelli.no"), Padding = new Thickness(0) };
        await Ask(new ContentDialog { Title = $"Ravn {version}", Content = Page(12, Said("Transcribes recordings and lets you correct them, on your own computer."), site), CloseButtonText = T("Close") });
    }
}
