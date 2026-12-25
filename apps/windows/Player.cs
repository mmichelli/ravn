// Playing the recording: from any moment, at any speed, with the voices at their own pitch.
using System.Diagnostics;
using Microsoft.UI.Dispatching;
using Windows.Media.Core;
using Windows.Media.Playback;
using Windows.Storage;

namespace Ravn;

public sealed class Player
{
    private readonly MediaPlayer media = new() { AutoPlay = false, AudioCategory = MediaPlayerAudioCategory.Speech };
    private readonly Stopwatch since = new(), asked = new();
    private double speed = 1, seen;
    private double? going;   // where a seek that is not there yet is going
    private bool ready;

    public bool Playing { get; private set; }
    /// Played to the end (true), or it cannot be played (false).
    public event Action<bool>? Ended;

    /// Throws on a Windows without its media parts.
    public Player(DispatcherQueue ui)
    {
        // The keyboard's own media keys would stop it without stepping back.
        media.CommandManager.IsEnabled = false;
        // All of these come on threads of their own.
        media.MediaOpened += (_, _) => ui.TryEnqueue(() => { ready = true; media.PlaybackSession.PlaybackRate = speed; if (going is { } to) Seek(to); if (Playing) media.Play(); });
        media.MediaEnded += (_, _) => ui.TryEnqueue(() => { Playing = false; Ended?.Invoke(true); });
        media.MediaFailed += (_, _) => ui.TryEnqueue(() => { Playing = ready = false; Ended?.Invoke(false); });
        media.PlaybackSession.SeekCompleted += (_, _) => ui.TryEnqueue(() => { if (ready) going = null; });
    }

    public async Task Open(string path, double time)
    {
        (Playing, ready, going) = (false, false, time);
        try { media.Source = MediaSource.CreateFromStorageFile(await StorageFile.GetFileFromPathAsync(path)); }
        catch (Exception) { Ended?.Invoke(false); }
    }

    /// Windows says where it is only a few times a second, and the word being said is wanted more often.
    public double Time
    {
        get
        {
            // A seek to where it is already may never be said to be done.
            if (going is { } to && (!ready || asked.Elapsed.TotalSeconds < 1)) return to;
            var now = media.PlaybackSession.Position.TotalSeconds;
            if (now != seen) { seen = now; since.Restart(); }
            return Playing ? now + Math.Min(0.3, since.Elapsed.TotalSeconds * speed) : now;
        }
    }

    public double Speed
    {
        get => speed;
        set { speed = Math.Round(Math.Clamp(value, 0.5, 2), 1); if (ready) media.PlaybackSession.PlaybackRate = speed; }
    }

    public void Seek(double to)
    {
        going = Math.Max(0, to);
        asked.Restart();
        if (ready) media.PlaybackSession.Position = TimeSpan.FromSeconds(going.Value);
    }
    public void Play() { Playing = true; since.Restart(); if (ready) media.Play(); }
    public void Pause() { Playing = false; media.Pause(); }
    public void Close() => media.Dispose();
}
