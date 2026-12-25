using System.Globalization;
using System.Text.Json;
using System.Text.RegularExpressions;
namespace Nusa;

public record Todo(string Name, DateTime Created, DateOnly Day, bool Done = false);
public record Cue(double Time, string Words);
public class State
{
    public bool Eco { get; set; }
    public bool Gaming { get; set; }
    public bool AutoUpdate { get; set; }
    public DateTimeOffset CheckedAt { get; set; }
    public int Palette { get; set; }
    public int Alpha { get; set; } = 96;
    public int Zoom { get; set; } = 100;
    public int SamplingSeconds => Eco ? 10 : 5;
    public int SensorSeconds => Eco ? 9 : 3;
    public string Zone { get; set; } = "";
    public string City { get; set; } = "Makassar";
    public string Notes { get; set; } = "";
    public List<Todo> Tasks { get; set; } = [];
    public Dictionary<DateOnly, Dictionary<string, int>> Usage { get; set; } = [];
    public void Sample(string process, DateTime end, int seconds)
    {
        if (seconds is <= 0 or > 12 || string.IsNullOrEmpty(process))
            return;
        for (int i = 1; i <= seconds; i++)
        {
            var day = DateOnly.FromDateTime(end.AddSeconds(-i));
            if (!Usage.TryGetValue(day, out var apps))
                Usage[day] = apps = [];
            apps[process] = apps.GetValueOrDefault(process) + 1;
        }
        var first = DateOnly.FromDateTime(end).AddDays(-6);
        foreach (var d in Usage.Keys.Where(d => d < first).ToArray())
            Usage.Remove(d);
    }
    public IEnumerable<KeyValuePair<string, int>> Totals(DateOnly today, int days) =>
        Usage.Where(p => p.Key <= today && p.Key > today.AddDays(-days)).SelectMany(p => p.Value)
        .GroupBy(p => p.Key).Select(g => KeyValuePair.Create(g.Key, g.Sum(x => x.Value))).OrderByDescending(p => p.Value);
    public IEnumerable<Todo> Filter(DateOnly day, int mode) => Tasks.Where(t => mode switch
    {
        1 => t.Day == day.AddDays(-1),
        2 => t.Day <= day && t.Day >= day.AddDays(-6),
        3 => true,
        _ => t.Day == day
    }).OrderBy(t => t.Done).ThenByDescending(t => t.Created);
    public void Write(string path)
    {
        File.WriteAllText(path + ".tmp", JsonSerializer.Serialize(this));
        File.Move(path + ".tmp", path, true);
    }
    public static State Read(string path) => File.Exists(path) ? JsonSerializer.Deserialize<State>(File.ReadAllText(path)) ?? new() : new();
}
public static class Logic
{
    public static readonly CultureInfo Id = CultureInfo.GetCultureInfo("id-ID");
    public static DateOnly FirstCell(DateOnly month)
    {
        var start = new DateOnly(month.Year, month.Month, 1);
        return start.AddDays(-(int)start.DayOfWeek);
    }
    public static string Duration(double seconds)
    {
        var t = TimeSpan.FromSeconds(Math.Max(0, Math.Floor(seconds)));
        return t.TotalHours >= 1 ? $"{(int)t.TotalHours}:{t.Minutes:00}:{t.Seconds:00}" : $"{t.Minutes:00}:{t.Seconds:00}";
    }
    public static List<Cue> Cues(string text)
    {
        var result = new List<Cue>();
        var re = new Regex(@"\[(\d{1,4}):([0-5]\d)(?:[.:](\d{1,3}))?\]");
        int.TryParse(Regex.Match(text, @"\[offset:([+-]?\d+)\]", RegexOptions.IgnoreCase).Groups[1].Value, out int offset);
        foreach (var line in text.Split('\n'))
        {
            var words = re.Replace(line, "").Trim();
            foreach (Match m in re.Matches(line))
            {
                var g = m.Groups;
                result.Add(new(int.Parse(g[1].Value) * 60 + int.Parse(g[2].Value) + (int.Parse(g[3].Value.PadRight(3, '0')) - (double)offset) / 1000, words));
            }
        }
        return result.OrderBy(c => c.Time).ToList();
    }
    public static string Weather(int code) => code switch
    {
        0 => "Cerah",
        1 => "Cerah berawan",
        2 => "Berawan",
        3 => "Mendung",
        45 or 48 => "Berkabut",
        >= 51 and <= 57 => "Gerimis",
        >= 61 and <= 67 or >= 80 and <= 82 => "Hujan",
        >= 71 and <= 77 or 85 or 86 => "Salju",
        95 or 96 or 99 => "Badai petir",
        _ => "Tidak diketahui"
    };
    public static string[] Formats(string ext) => ext.TrimStart('.').ToLowerInvariant() switch
    {
        "png" or "bmp" or "jpg" or "jpeg" or "tif" or "tiff" or "gif" => ["png", "jpg", "bmp", "pdf", "svg"],
        "txt" or "csv" or "tsv" or "md" or "docx" or "xlsx" => ["docx", "xlsx", "pdf", "txt", "csv", "svg"],
        _ => []
    };
    public static IEnumerable<string> Search(string root, string query, CancellationToken cancel)
    {
        if (string.IsNullOrWhiteSpace(query))
            yield break;
        var opts = new EnumerationOptions
        {
            IgnoreInaccessible = true,
            RecurseSubdirectories = true,
            MaxRecursionDepth = 24,
            AttributesToSkip = FileAttributes.ReparsePoint | FileAttributes.System | FileAttributes.Hidden
        };
        foreach (var path in Directory.EnumerateFileSystemEntries(root, "*", opts))
        {
            cancel.ThrowIfCancellationRequested();
            if (Path.GetFileName(path).Contains(query, StringComparison.OrdinalIgnoreCase))
                yield return path;
        }
    }
}
public class Countdown
{
    public DateTimeOffset? End
    {
        get; private set;
    }
    public TimeSpan Paused
    {
        get; private set;
    }
    public bool Running => End.HasValue;
    public void Start(TimeSpan length, DateTimeOffset now)
    {
        End = now + length;
        Paused = TimeSpan.Zero;
    }
    public TimeSpan Left(DateTimeOffset now) => End is { } stop ? (stop > now ? stop - now : TimeSpan.Zero) : Paused;
    public void Pause(DateTimeOffset now)
    {
        Paused = Left(now);
        End = null;
    }
    public void Reset()
    {
        Paused = TimeSpan.Zero;
        End = null;
    }
}
