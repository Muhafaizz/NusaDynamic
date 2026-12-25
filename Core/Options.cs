using System.Text.Json;
using System.Text.RegularExpressions;

namespace Nusa;

public record AssistantLink(string Label, string Icon, string Address);
public static class Catalog
{
    public static readonly AssistantLink[] Assistants =
    [
        new("ChatGPT","openai","https://chatgpt.com/"),
        new("Gemini","gemini-color","https://gemini.google.com/"),
        new("Claude","claude-color","https://claude.ai/"),
        new("Meta AI","meta-color","https://www.meta.ai/"),
        new("Perplexity","perplexity-color","https://www.perplexity.ai/"),
        new("Grok","grok","https://grok.com/"),
        new("Copilot","copilot-color","https://copilot.microsoft.com/"),
        new("DeepSeek","deepseek-color","https://chat.deepseek.com/"),
        new("Le Chat","mistral-color","https://chat.mistral.ai/"),
        new("Qwen","qwen-color","https://chat.qwen.ai/"),
        new("Kimi","kimi-color","https://www.kimi.com/"),
        new("Poe","poe-color","https://poe.com/"),
        new("NotebookLM","notebooklm","https://notebooklm.google.com/"),
        new("GitHub Copilot","githubcopilot","https://github.com/copilot"),
        new("Manus","manus","https://manus.im/"),
        new("MiniMax","minimax-color","https://agent.minimax.io/"),
        new("v0","v0","https://v0.app/"),
        new("Z.ai","zhipu-color","https://chat.z.ai/")
    ];
}
public record UpdateOffer(string Tag, string Url, string Hash, long Size)
{
    public const string Repo = "Muhafaizz/NusaDynamic";
    public const string AssetName = "Nusa-Setup-x64.exe";
    public static readonly Version Current = new(0, 2, 0);
    public const string VersionLabel = "0.2.0-beta.1";

    // Only accept release assets belonging to this repository. GitHub supplies the digest.
    public static UpdateOffer? Find(string listings)
    {
        using var json = JsonDocument.Parse(listings);
        UpdateOffer? best = null;
        Version highest = Current;
        int revision = 1;
        foreach (var release in json.RootElement.EnumerateArray())
        {
            if (release.GetProperty("draft").GetBoolean())
                continue;
            string tag = release.GetProperty("tag_name").GetString() ?? "";
            var m = Regex.Match(tag, @"^v(\d{1,6}\.\d{1,6}\.\d{1,6})(?:-beta\.(\d{1,6}))?\z");
            if (!m.Success || !Version.TryParse(m.Groups[1].Value, out var version))
                continue;
            int beta = m.Groups[2].Success ? int.Parse(m.Groups[2].Value) : int.MaxValue;
            if (version < highest || (version == highest && beta <= revision))
                continue;
            string expected = $"https://github.com/{Repo}/releases/download/{tag}/{AssetName}";
            foreach (var a in release.GetProperty("assets").EnumerateArray())
            {
                if (a.GetProperty("name").GetString() != AssetName ||
                    a.GetProperty("browser_download_url").GetString() != expected ||
                    !a.TryGetProperty("digest", out var digest) ||
                    digest.GetString() is not string value ||
                    !Regex.IsMatch(value, @"^sha256:[a-fA-F0-9]{64}\z"))
                    continue;
                var size = a.GetProperty("size").GetInt64();
                if (size is <= 0 or > 180_000_000)
                    continue;
                best = new(tag, expected, value[7..], size);
                highest = version;
                revision = beta;
            }
        }
        return best;
    }
}

public static class ScreenPolicy
{
    public static bool Covers(int left, int top, int right, int bottom, int width, int height)
        => width > 0 && height > 0 && left <= 0 && top <= 0 && right >= width && bottom >= height;
}
