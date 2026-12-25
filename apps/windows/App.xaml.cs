using System.Diagnostics;
using Microsoft.UI.Xaml;

namespace Ravn;

public partial class App : Application
{
    private MainWindow? window;

    /// Where Ravn keeps its own things: settings, earlier versions, speech models.
    public static readonly string Data = Environment.GetEnvironmentVariable("RAVN_DATA")
        ?? Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "Ravn");

    public App()
    {
        InitializeComponent();
        UnhandledException += (_, e) => Note(e.Exception);
    }

    /// One window and one core for each transcript, and each in a process of its own: what goes wrong in one does not touch another.
    protected override void OnLaunched(LaunchActivatedEventArgs args)
    {
        try
        {
            Theme.Wear(this);
            var files = Environment.GetCommandLineArgs().Skip(1).ToArray();
            window = new MainWindow(files.FirstOrDefault());
            window.Activate();
            foreach (var more in files.Skip(1)) Another(more);
        }
        catch (Exception e) { Note(e); throw; }
    }

    /// Open a file in a window of its own.
    public static void Another(string path)
    {
        var start = new ProcessStartInfo(Environment.ProcessPath!) { UseShellExecute = false };
        start.ArgumentList.Add(path);
        try { Process.Start(start)?.Dispose(); } catch (System.ComponentModel.Win32Exception e) { Note(e); }
    }

    /// What went wrong, in a file the user can send: %LOCALAPPDATA%\Ravn\crash.txt.  Only what kind of thing it
    /// was and where in Ravn: a message can carry the name of a file, or words from it.
    public static void Note(Exception e)
    {
        try
        {
            Directory.CreateDirectory(Data);
            File.AppendAllText(Path.Combine(Data, "crash.txt"), $"{DateTime.Now:s}\n{e.GetType()} 0x{e.HResult:X8}\n{e.StackTrace}\n\n");
        }
        catch (Exception) { }
    }
}
