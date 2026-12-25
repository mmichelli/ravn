using System.Text.Json.Nodes;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Markup;
using Microsoft.UI.Xaml.Media;
using Windows.UI;

namespace Ravn;

/// The colours the app wears: Ravn's own (docs/design-system.md), or the PC's.  Light or dark follows the PC, and so does a contrast theme.
public static class Theme
{
    /// Colours for people, told apart in light and in dark, and by those who mix up red and green.
    private static readonly (int Light, int Dark)[] People = { (0x2F63B0, 0x8FB1EA), (0x9A4A12, 0xE8A667), (0x1B7461, 0x6CCDB4), (0xB0342C, 0xF2958C), (0x7A6200, 0xD9C24F), (0x4F5B6B, 0xB4BECB) };

    /// What the user marks with, on the page in light and in dark.
    private static readonly (string Name, int LightAlpha, int Light, int DarkAlpha, int Dark)[] Marks =
        { ("RavnYellowBrush", 0x80, 0xFAD63C, 0x5C, 0xE6BE28), ("RavnGreenBrush", 0x73, 0x6ECD82, 0x66, 0x50B46E), ("RavnBlueBrush", 0x73, 0x6EB9F0, 0x6B, 0x5096DC) };
    public static string Mark(string style) => $"Ravn{char.ToUpperInvariant(style[0])}{style[1..]}Brush";
    /// The same colour in full, for the button that gives it.
    public static Brush Swatch(string style) => Tint(0xFF, Marks.First(m => m.Name == Mark(style)).Light);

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
        // Three roundings: 8 for buttons and fields, 12 for cards and dialogs, and play is round.
        (app.Resources["ControlCornerRadius"], app.Resources["OverlayCornerRadius"]) = (new CornerRadius(8), new CornerRadius(12));
        var colours = new ResourceDictionary();
        colours.ThemeDictionaries["Light"] = Page(own, dark: false, ground: 0xF5F5F2, raised: 0xFFFFFF);
        colours.ThemeDictionaries["Default"] = Page(own, dark: true, ground: 0x14121C, raised: 0x292536);
        // A contrast theme keeps its own colours: people are told apart by name, and marks have an edge in place of a tint.
        colours.ThemeDictionaries["HighContrast"] = (ResourceDictionary)XamlReader.Load($$"""
            <ResourceDictionary xmlns="http://schemas.microsoft.com/winfx/2006/xaml/presentation" xmlns:x="http://schemas.microsoft.com/winfx/2006/xaml">
                <SolidColorBrush x:Key="RavnGroundBrush" Color="{ThemeResource SystemColorWindowColor}" />
                <SolidColorBrush x:Key="RavnInkBrush" Color="{ThemeResource SystemColorWindowTextColor}" />
                <SolidColorBrush x:Key="RavnMutedBrush" Color="{ThemeResource SystemColorWindowTextColor}" />
                <SolidColorBrush x:Key="RavnStillBrush" Color="{ThemeResource SystemColorGrayTextColor}" />
                <SolidColorBrush x:Key="RavnAccentBrush" Color="{ThemeResource SystemColorHighlightColor}" />
                <SolidColorBrush x:Key="RavnSaidBrush" Color="Transparent" />
                <SolidColorBrush x:Key="RavnBlockBrush" Color="Transparent" />
                <SolidColorBrush x:Key="RavnSaidEdgeBrush" Color="{ThemeResource SystemColorHighlightColor}" />
                <SolidColorBrush x:Key="RavnMatchBrush" Color="Transparent" />
                <SolidColorBrush x:Key="RavnMatchEdgeBrush" Color="{ThemeResource SystemColorWindowTextColor}" />
                <SolidColorBrush x:Key="RavnNowBrush" Color="Transparent" />
                <SolidColorBrush x:Key="RavnDoubtBrush" Color="{ThemeResource SystemColorWindowTextColor}" />
                <SolidColorBrush x:Key="RavnCardBrush" Color="{ThemeResource SystemColorWindowColor}" />
                <SolidColorBrush x:Key="RavnCardEdgeBrush" Color="{ThemeResource SystemColorWindowTextColor}" />
                {{string.Concat(Marks.Select(m => $"<SolidColorBrush x:Key=\"{m.Name}\" Color=\"Transparent\" />"))}}
                {{string.Concat(People.Select((_, i) => $"<SolidColorBrush x:Key=\"RavnPerson{i}Brush\" Color=\"{{ThemeResource SystemColorWindowTextColor}}\" />"))}}
            </ResourceDictionary>
            """);
        app.Resources.MergedDictionaries.Add(colours);
        // A brush that is looked up stays as it was when the PC goes from light to dark; one in a style follows.
        app.Resources.MergedDictionaries.Add((ResourceDictionary)XamlReader.Load($$"""
            <ResourceDictionary xmlns="http://schemas.microsoft.com/winfx/2006/xaml/presentation" xmlns:x="http://schemas.microsoft.com/winfx/2006/xaml">
                <Style x:Key="RavnQuiet" TargetType="TextBlock"><Setter Property="Foreground" Value="{ThemeResource RavnMutedBrush}" /></Style>
                <Style x:Key="RavnGround" TargetType="Grid">{{(own ? "<Setter Property=\"Background\" Value=\"{ThemeResource RavnGroundBrush}\" />" : "")}}</Style>
                <Style x:Key="RavnCard" TargetType="Border">
                    <Setter Property="Background" Value="{ThemeResource RavnCardBrush}" />
                    <Setter Property="BorderBrush" Value="{ThemeResource RavnCardEdgeBrush}" />
                    <Setter Property="BorderThickness" Value="1" />
                    <Setter Property="CornerRadius" Value="12" />
                </Style>
                <Style x:Key="RavnDrop" TargetType="Rectangle">
                    <Setter Property="Stroke" Value="{ThemeResource RavnStillBrush}" />
                </Style>
                <Style x:Key="RavnWhole" TargetType="Slider">
                    <Setter Property="Background" Value="{ThemeResource RavnStillBrush}" />
                    <Setter Property="Foreground" Value="{ThemeResource RavnAccentBrush}" />
                    <Setter Property="ManipulationMode" Value="None" />
                    <Setter Property="UseSystemFocusVisuals" Value="True" />
                    <Setter Property="Template">
                        <Setter.Value>
                            <ControlTemplate TargetType="Slider">
                                <Grid x:Name="SliderContainer" Background="Transparent" Height="12">
                                    <Grid x:Name="HorizontalTemplate">
                                        <Grid.ColumnDefinitions>
                                            <ColumnDefinition Width="Auto" />
                                            <ColumnDefinition Width="Auto" />
                                            <ColumnDefinition Width="*" />
                                        </Grid.ColumnDefinitions>
                                        <Rectangle x:Name="HorizontalTrackRect" Fill="{TemplateBinding Background}" Height="3" Grid.ColumnSpan="3" />
                                        <Rectangle x:Name="HorizontalDecreaseRect" Fill="{TemplateBinding Foreground}" Height="3" />
                                        <Thumb x:Name="HorizontalThumb" Grid.Column="1" Width="12" Height="12" Background="{TemplateBinding Foreground}" AutomationProperties.AccessibilityView="Raw">
                                            <Thumb.Template>
                                                <ControlTemplate TargetType="Thumb"><Ellipse Fill="{TemplateBinding Background}" /></ControlTemplate>
                                            </Thumb.Template>
                                        </Thumb>
                                    </Grid>
                                    <Grid x:Name="VerticalTemplate" Visibility="Collapsed" />
                                </Grid>
                            </ControlTemplate>
                        </Setter.Value>
                    </Setter>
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

    private static ResourceDictionary Page(bool own, bool dark, int ground, int raised)
    {
        // Windows' own ink, where its colours are chosen.
        var ink = (own, dark) switch { (true, false) => 0x1E1A2B, (true, true) => 0xF0EEF5, (false, false) => 0x1B1B1B, (false, true) => 0xFFFFFF };
        // The shades WinUI's own accent button has.
        var theirs = new Windows.UI.ViewManagement.UISettings().GetColorValue(dark ? Windows.UI.ViewManagement.UIColorType.AccentLight2 : Windows.UI.ViewManagement.UIColorType.AccentDark1);
        var accent = (own, dark) switch { (true, false) => 0x8A3F74, (true, true) => 0xE0A3CC, _ => theirs.R << 16 | theirs.G << 8 | theirs.B };
        var colours = new ResourceDictionary
        {
            ["RavnAccentBrush"] = Tint(0xFF, accent),
            ["RavnInkBrush"] = Tint(0xFF, ink), ["RavnMutedBrush"] = Tint(0x9E, ink), ["RavnStillBrush"] = Tint(0x61, ink),
            ["RavnSaidBrush"] = Tint(dark ? 0x4D : 0x2E, accent), ["RavnSaidEdgeBrush"] = Tint(0, 0),
            ["RavnBlockBrush"] = Tint(0x73, accent),
            ["RavnMatchBrush"] = Tint(dark ? 0x57 : 0x61, 0xE0AA3C), ["RavnMatchEdgeBrush"] = Tint(0, 0),
            // The one gone to: the field has the keyboard, so the selection is hardly seen.
            ["RavnNowBrush"] = Tint(dark ? 0xB3 : 0xCC, 0xE0961E),
            ["RavnDoubtBrush"] = Tint(0xFF, 0xCC8C26),
            // What floats lies over text that is scrolled, so nothing shines through it: that would be worked out anew for each picture.
            ["RavnCardBrush"] = Tint(0xFF, own ? raised : dark ? 0x2C2C2C : 0xFFFFFF), ["RavnCardEdgeBrush"] = Tint(0x1F, ink),
        };
        for (var i = 0; i < People.Length; i++) colours[$"RavnPerson{i}Brush"] = new SolidColorBrush(Hex(dark ? People[i].Dark : People[i].Light));
        foreach (var m in Marks) colours[m.Name] = dark ? Tint(m.DarkAlpha, m.Dark) : Tint(m.LightAlpha, m.Light);
        if (!own) return colours;
        colours["RavnGroundBrush"] = Tint(0xFF, ground);
        colours["SystemControlFocusVisualPrimaryBrush"] = Tint(0xFF, accent);
        // A dialog has the ground's colour; what opens over the page, and the lists and fields in a dialog, are raised.
        foreach (var name in new[] { "ContentDialogBackground", "ContentDialogTopOverlay" }) colours[name] = Tint(0xFF, ground);
        foreach (var name in new[] { "FlyoutPresenterBackground", "MenuFlyoutPresenterBackground", "ComboBoxDropDownBackground", "ToolTipBackgroundBrush", "ButtonBackground", "ComboBoxBackground", "TextControlBackground" })
            colours[name] = Tint(0xFF, raised);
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
