// The Rust core runs as a helper process, one for each window, and is spoken to over its standard
// input and output, a line of JSON each way (crates/service/src/main.rs).  No network is involved.
using System.Diagnostics;
using System.Text;
using System.Text.Json;
using System.Text.Json.Nodes;

namespace Ravn;

public sealed class Service
{
    private readonly Process process;
    private readonly Dictionary<int, Action<JsonNode>> waiting = new();
    private int last;
    private bool closing;

    /// Start it.  Everything it says comes to `take`, in the order it was said, and `gone` is called
    /// if it stops by itself; `post` puts both on the window's own thread.  Throws when it cannot start.
    public Service(string exe, Action<Action> post, Action<JsonNode> take, Action gone)
    {
        process = Process.Start(new ProcessStartInfo(exe)
        {
            RedirectStandardInput = true, RedirectStandardOutput = true, UseShellExecute = false, CreateNoWindow = true,
            StandardOutputEncoding = Encoding.UTF8, StandardInputEncoding = new UTF8Encoding(false),
        }) ?? throw new IOException(exe);
        var from = process.StandardOutput;
        Task.Run(async () =>
        {
            try
            {
                while (await from.ReadLineAsync() is { } line)
                {
                    JsonNode? said;
                    try { said = JsonNode.Parse(line); } catch (JsonException) { continue; }
                    if (said is null) continue;
                    // There may be 70 000 of these, and the window has other things to do.
                    if (said["places"] is JsonArray places) said["places"] = JsonValue.Create(places.Select(p => (p![0]!.GetValue<int>(), p[1]!.GetValue<int>())).ToArray());
                    post(() => take(said));
                }
            }
            catch (Exception e) when (e is IOException or ObjectDisposedException) { }
            post(() => { if (!closing) gone(); });
        });
    }

    /// Ask for something; `then` is for whoever takes the answer to call, with `Answered`.  Returns the number of the request.
    public int Ask(string cmd, JsonObject? with = null, Action<JsonNode>? then = null)
    {
        var ask = with ?? new JsonObject();
        (ask["cmd"], ask["id"]) = (cmd, ++last);
        if (then is not null) waiting[last] = then;
        // Written with "\n" and not Windows' line end.  If it has gone, `gone` says so.
        try { process.StandardInput.Write(ask.ToJsonString() + "\n"); process.StandardInput.Flush(); }
        catch (Exception e) when (e is IOException or ObjectDisposedException) { }
        return last;
    }

    /// Let whoever asked have the answer.
    public void Answered(JsonNode said) { if (said["id"] is { } id && waiting.Remove(id.GetValue<int>(), out var then)) then(said); }

    /// The window closes.  What is not saved yet, it saves when nobody speaks to it any more.
    public void Close()
    {
        closing = true;
        try { process.StandardInput.Close(); process.WaitForExit(3000); } catch (Exception e) when (e is IOException or InvalidOperationException) { }
    }
}
