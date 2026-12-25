using System.Text.Json.Nodes;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Markup;
using Microsoft.UI.Xaml.Media;
using Windows.UI;

namespace Ravn;

/// The colours the app wears: Ravn's own (site/style.css), or the PC's.  Light or dark follows the PC, and so does a contrast theme.
public static class Theme
{
    /// Colours for people, told apart in light and in dark, and by those who mix up red and green.
    private static readonly (int Light, int Dark)[] People = { (0x2F63B0, 0x8FB1EA), (0x9A4A12, 0xE8A667), (0x1B7461, 0x6CCDB4), (0x8A3A86, 0xDE9BD9), (0x7A6200, 0xD9C24F), (0x4F5B6B, 0xB4BECB) };

    /// WinUI reads the accent as the first window is made, so another choice is worn from the next start.
    public static void Wear(Application app)
    {
        var own = !OfThePc();
        if (own)
        {
            // Light mode draws with the darker shades, dark mode with the lighter ones.
            app.Resources["SystemAccentColor"] = Hex(0x8A3F74);
            foreach (var (shade, colour) in new[] { ("Dark1", 0x8A3F74), ("Dark2", 0x6F325E), ("Dark3", 0x4A2140), ("Light1", 0xC27BAC), ("Light2", 0xE0A3CC), ("Light3", 0xEFC8E2) })
                app.Resources["SystemAccentColor" + shade] = Hex(colour);
        }
        var colours = new ResourceDictionary();
        colours.ThemeDictionaries["Light"] = Page(own, dark: false, ground: 0xF5F5F2, page: 0xFFFFFF, raised: 0xFFFFFF);
        colours.ThemeDictionaries["Default"] = Page(own, dark: true, ground: 0x14121C, page: 0x1D1A28, raised: 0x292536);
        // A contrast theme keeps its own colours: people are told apart by name, and marks have an edge in place of a tint.
        colours.ThemeDictionaries["HighContrast"] = (ResourceDictionary)XamlReader.Load($$"""
            <ResourceDictionary xmlns="http://schemas.microsoft.com/winfx/2006/xaml/presentation" xmlns:x="http://schemas.microsoft.com/winfx/2006/xaml">
                <SolidColorBrush x:Key="RavnGroundBrush" Color="{ThemeResource SystemColorWindowColor}" />
                <SolidColorBrush x:Key="LayerFillColorDefaultBrush" Color="{ThemeResource SystemColorWindowColor}" />
                <SolidColorBrush x:Key="RavnSaidBrush" Color="Transparent" />
                <SolidColorBrush x:Key="RavnSaidEdgeBrush" Color="{ThemeResource SystemColorHighlightColor}" />
                <SolidColorBrush x:Key="RavnMatchBrush" Color="Transparent" />
                <SolidColorBrush x:Key="RavnMatchEdgeBrush" Color="{ThemeResource SystemColorWindowTextColor}" />
                <SolidColorBrush x:Key="RavnNowBrush" Color="Transparent" />
                <SolidColorBrush x:Key="RavnDoubtBrush" Color="{ThemeResource SystemColorWindowTextColor}" />
                {{string.Concat(People.Select((_, i) => $"<SolidColorBrush x:Key=\"RavnPerson{i}Brush\" Color=\"{{ThemeResource SystemColorWindowTextColor}}\" />"))}}
            </ResourceDictionary>
            """);
        app.Resources.MergedDictionaries.Add(colours);
        // A brush that is looked up stays as it was when the PC goes from light to dark; one in a style follows.
        app.Resources.MergedDictionaries.Add((ResourceDictionary)XamlReader.Load($$"""
            <ResourceDictionary xmlns="http://schemas.microsoft.com/winfx/2006/xaml/presentation" xmlns:x="http://schemas.microsoft.com/winfx/2006/xaml">
                <Style x:Key="RavnQuiet" TargetType="TextBlock"><Setter Property="Foreground" Value="{ThemeResource TextFillColorSecondaryBrush}" /></Style>
                <Style x:Key="RavnGround" TargetType="Grid">{{(own ? "<Setter Property=\"Background\" Value=\"{ThemeResource RavnGroundBrush}\" />" : "")}}</Style>
                <Style x:Key="RavnPage" TargetType="Grid">
                    <Setter Property="Background" Value="{ThemeResource LayerFillColorDefaultBrush}" />
                    <Setter Property="BorderBrush" Value="{ThemeResource CardStrokeColorDefaultBrush}" />
                </Style>
                <Style x:Key="RavnToast" TargetType="Border">
                    <Setter Property="Background" Value="{ThemeResource SolidBackgroundFillColorQuarternaryBrush}" />
                    <Setter Property="BorderBrush" Value="{ThemeResource SurfaceStrokeColorFlyoutBrush}" />
                </Style>
                <Style x:Key="RavnDrop" TargetType="Rectangle">
                    <Setter Property="Fill" Value="{ThemeResource LayerFillColorDefaultBrush}" />
                    <Setter Property="Stroke" Value="{ThemeResource ControlStrongStrokeColorDefaultBrush}" />
                </Style>
            </ResourceDictionary>
            """));
        // Its colours are used throughout, so Windows need not paint a strip behind every text.
        app.HighContrastAdjustment = ApplicationHighContrastAdjustment.None;
        Own = own;
    }

    public static bool Own { get; private set; }
    public static Style Style(string name) => (Style)Application.Current.Resources[name];
    public static Brush Of(string name) => (Brush)Application.Current.Resources[name];
    public static Brush Person(int who) => Of($"RavnPerson{who % People.Length}Brush");

    /// A dialog in the colours of what opens over the page.  It does not take them from the app by itself, as a menu does.
    public static ContentDialog Raised(this ContentDialog dialog)
    {
        var app = Application.Current.Resources;
        dialog.Background = (Brush)app["ContentDialogBackground"];
        dialog.Resources["ContentDialogTopOverlay"] = app["ContentDialogTopOverlay"];
        return dialog;
    }

    private static ResourceDictionary Page(bool own, bool dark, int ground, int page, int raised)
    {
        var colours = new ResourceDictionary
        {
            ["RavnSaidBrush"] = dark ? Tint(0x4D, 0xE0A3CC) : Tint(0x2E, 0x8A3F74), ["RavnSaidEdgeBrush"] = Tint(0, 0),
            ["RavnMatchBrush"] = Tint(dark ? 0x57 : 0x61, 0xE0AA3C), ["RavnMatchEdgeBrush"] = Tint(0, 0),
            // The one gone to: the field has the keyboard, so the selection is hardly seen.
            ["RavnNowBrush"] = Tint(dark ? 0xB3 : 0xCC, 0xE0961E),
            ["RavnDoubtBrush"] = Tint(0xE6, 0xCC8C26),
        };
        for (var i = 0; i < People.Length; i++) colours[$"RavnPerson{i}Brush"] = new SolidColorBrush(Hex(dark ? People[i].Dark : People[i].Light));
        if (!own) return colours;
        colours["RavnGroundBrush"] = new SolidColorBrush(Hex(ground));
        colours["LayerFillColorDefaultBrush"] = new SolidColorBrush(Hex(page));
        // The strip a dialog's buttons are on, and then what opens over the page.
        colours["ContentDialogBackground"] = new SolidColorBrush(Hex(ground));
        foreach (var name in new[] { "ContentDialogTopOverlay", "FlyoutPresenterBackground", "MenuFlyoutPresenterBackground", "ComboBoxDropDownBackground", "ToolTipBackgroundBrush" })
            colours[name] = new SolidColorBrush(Hex(raised));
        return colours;
    }

    private static SolidColorBrush Tint(int alpha, int rgb) => new(Color.FromArgb((byte)alpha, (byte)(rgb >> 16), (byte)(rgb >> 8), (byte)rgb));
    private static Color Hex(int rgb) => Color.FromArgb(255, (byte)(rgb >> 16), (byte)(rgb >> 8), (byte)rgb);

    /// Read from the file, as it is needed before there is a core to ask.
    private static bool OfThePc()
    {
        try { return JsonNode.Parse(File.ReadAllText(Path.Combine(App.Data, "settings.json")))?["computer_colours"]?.GetValue<bool>() == true; }
        catch (Exception) { return false; }   // no settings yet
    }
}
