using Nusa;
using System.Xml.Linq;
using System.IO.Compression;
using System.Globalization;
int count = 0;
void Check(bool ok, string name) { if (!ok) throw new Exception(name); Console.WriteLine($"PASS {++count:00} {name}"); }
var temp = Directory.CreateTempSubdirectory();
string P(string name) => Path.Combine(temp.FullName, name);
try
{
    var date = new DateOnly(2026, 12, 26);
    var at = date.ToDateTime(new TimeOnly(23, 59, 59));
    Check(Logic.FirstCell(date) == new DateOnly(2026, 11, 29), "December calendar first cell");
    Check(Logic.FirstCell(new(2024, 2, 29)) == new DateOnly(2024, 1, 28), "leap month");
    Check(date.ToString("dddd", Logic.Id) == "Sabtu", "Indonesian day");
    Check(ISOWeek.GetWeekOfYear(at) == 52, "ISO week");
    Check(TimeZoneInfo.ConvertTimeFromUtc(new DateTime(2026, 12, 25, 17, 30, 0, DateTimeKind.Utc), TimeZoneInfo.FindSystemTimeZoneById("Singapore Standard Time")).Day == 26, "UTC+8 rollover");
    var s = new State { Notes = "Catatan 🌴\n<> &" };
    foreach (var i in new[] { -8, -7, -6, -1, 0, 1 })
        s.Tasks.Add(new("Task " + i, at, date.AddDays(i)));
    Check(s.Filter(date, 0).Single().Name == "Task 0", "tasks today");
    Check(s.Filter(date, 1).Single().Name == "Task -1", "yesterday");
    Check(s.Filter(date, 2).Count() == 3, "last seven dates");
    s.Tasks[4] = s.Tasks[4] with
    {
        Done = true
    };
    Check(s.Filter(date, 3).Last().Done, "checked sorted");
    s.Sample("Old", at.AddDays(-7), 5);
    s.Sample("Editor", at.AddDays(-6), 5);
    s.Sample("Editor", at, 5);
    Check(!s.Usage.ContainsKey(date.AddDays(-7)), "drop old samples");
    Check(s.Totals(date, 7).First().Value == 10, "foreground totals");
    s.Sample("Browser", at.AddSeconds(3), 5);
    Check(s.Totals(date, 1).Sum(x => x.Value) == 8, "midnight split before");
    Check(s.Totals(date.AddDays(1), 1).Single().Value == 2, "midnight split after");
    Check(s.Totals(date.AddDays(1), 7).Sum(p => p.Value) == 10 && !s.Usage.ContainsKey(date.AddDays(-6)), "7-day retention across midnight");
    s.Sample("Sleep", at, 400);
    Check(!s.Totals(date, 7).Any(x => x.Key == "Sleep"), "skip suspended interval");
    s.Write(P("state.json"));
    s.Write(P("state.json"));
    var s2 = State.Read(P("state.json"));
    Check(s2.Notes == s.Notes && s2.Tasks.SequenceEqual(s.Tasks) && s2.Totals(date, 7).SequenceEqual(s.Totals(date, 7)), "JSON persistence and replace");
    var t = new Countdown();
    var now = DateTimeOffset.UtcNow;
    t.Start(TimeSpan.FromMinutes(2), now);
    t.Pause(now.AddSeconds(17));
    Check(t.Left(now.AddDays(4)).TotalSeconds == 103, "pause countdown");
    t.Start(t.Paused, now);
    Check(t.Left(now.AddSeconds(200)) == TimeSpan.Zero, "timer clamp");
    t.Reset();
    Check(!t.Running && t.Paused == TimeSpan.Zero, "timer reset");
    Check(Logic.Duration(-4) == "00:00" && Logic.Duration(1140) == "19:00" && Logic.Duration(90001) == "25:00:01", "time display");
    var cues = Logic.Cues("[offset:+100]\n[00:03.25][00:05.2]B\n[00:01.100]A\n[02:62.1]bad");
    Check(cues.Count == 3 && cues[0] == new Cue(1, "A") && Math.Abs(cues[1].Time - 3.15) < 1e-6, "LRC multiple stamps offset and order");
    Check(Logic.Cues("plain").Count == 0, "plain text not timed");
    Check(Logic.Weather(0) == "Cerah" && Logic.Weather(63) == "Hujan" && Logic.Weather(99) == "Badai petir", "weather codes");
    Check(Logic.Formats(".PDF").Length == 0 && Logic.Formats("PNG").Contains("svg") && Logic.Formats(".csv").Contains("xlsx"), "supported conversions only");
    File.WriteAllText(P("table.csv"), "A,\"B, C\",&\r\n\"x\"\"y\",=1,001\r\n");
    var rows = Documents.Read(P("table.csv"));
    Check(rows[0][1] == "B, C" && rows[1][0] == "x\"y", "CSV escaping");
    foreach (var ext in new[] { "docx", "xlsx", "csv", "txt", "svg" })
    {
        var file = P("out." + ext);
        using (var f = File.Create(file))
            Documents.Export(rows, ext, f);
        if (args.Length == 1)
            File.Copy(file, Path.Combine(args[0], "out." + ext), true);
        if (ext == "xlsx")
            Check(Documents.Read(file)[1].SequenceEqual(rows[1]), "XLSX literal data");
        if (ext == "docx")
            Check(Documents.Read(file)[0][0] == "A   B, C   &", "DOCX text");
        if (ext == "csv")
            Check(Documents.Read(file)[1][1] == "'=1", "CSV formula guard");
        if (ext == "txt")
            Check(File.ReadAllText(file).Contains("x\"y\t=1\t001"), "TXT values");
        if (ext == "svg")
            Check(XDocument.Load(file).Root!.Value.Contains("B, C"), "SVG XML and text escaping");
    }
    using (var f = File.Create(P("wide.xlsx")))
        Documents.Export([Enumerable.Range(0, 32).Select(i => i.ToString()).ToArray()], "xlsx", f);
    Check(Documents.Read(P("wide.xlsx"))[0][31] == "31", "columns after Z");
    Directory.CreateDirectory(P("child"));
    File.WriteAllText(P("child/Alpha.docx"), "");
    Check(Logic.Search(temp.FullName, "aLPha", default).Count() == 1, "recursive case-insensitive file match");
    Check(!Logic.Search(temp.FullName, " ", default).Any(), "no blank search");
    bool cancelled = false;
    try
    {
        Logic.Search(temp.FullName, "file", new CancellationToken(true)).FirstOrDefault();
    }
    catch (OperationCanceledException) { cancelled = true; }
    Check(cancelled, "search cancellation");
    bool invalid = false;
    try
    {
        Documents.Read(P("child/Alpha.docx"));
    }
    catch (InvalidDataException) { invalid = true; }
    Check(invalid, "reject damaged Office zip");
    Check(Catalog.Assistants.Length == 18 && Catalog.Assistants.Select(x => x.Address).Distinct().Count() == 18, "18 distinct AI destinations");
    Check(Catalog.Assistants.All(x => new Uri(x.Address).Scheme == "https" && File.Exists(Path.Combine(AppContext.BaseDirectory, "../../../../App/Assets", x.Icon + ".png"))), "AI logo files and HTTPS URLs");
    Check(ScreenPolicy.Covers(0, 0, 1920, 1080, 1920, 1080), "full primary display");
    Check(!ScreenPolicy.Covers(0, 0, 1920, 1040, 1920, 1080), "maximized window with taskbar");
    Check(!ScreenPolicy.Covers(1920, 0, 3840, 1080, 1920, 1080), "external screen does not hide main island");
    var options = new State();
    Check(!options.AutoUpdate && !options.Gaming && options.SamplingSeconds == 5 && options.SensorSeconds == 3, "defaults");
    options.Gaming = options.AutoUpdate = options.Eco = true;
    options.Palette = 2;
    options.Alpha = 80;
    options.Zoom = 110;
    options.Write(P("prefs.json"));
    var prefs = State.Read(P("prefs.json"));
    Check(prefs.Gaming && prefs.AutoUpdate && prefs.Eco && prefs.SamplingSeconds == 10 && prefs.SensorSeconds == 9 && prefs.Palette == 2 && prefs.Zoom == 110 && prefs.Alpha == 80, "preference persistence");
    string Example(string tag, string host = "github.com", bool draft = false, string? digest = null, long size = 100) => System.Text.Json.JsonSerializer.Serialize(new[]{new{
        tag_name=tag,draft,assets=new[]{new{name=UpdateOffer.AssetName,browser_download_url=$"https://{host}/{UpdateOffer.Repo}/releases/download/{tag}/{UpdateOffer.AssetName}",size,digest=digest??"sha256:"+new string('1',64)}}}});
    Check(UpdateOffer.Find(Example("v0.2.0-beta.1")) == null, "no duplicate update");
    Check(UpdateOffer.Find(Example("v0.1.0")) == null, "no downgrades");
    Check(UpdateOffer.Find(Example("v0.2.0-beta.2"))?.Tag == "v0.2.0-beta.2", "newer beta");
    Check(UpdateOffer.Find(Example("v0.2.0")) != null, "stable after beta");
    Check(UpdateOffer.Find(Example("v1.1.0", "example.org")) == null, "reject unrelated origin");
    Check(UpdateOffer.Find(Example("v1.1.0", draft: true)) == null, "skip drafts");
    Check(UpdateOffer.Find(Example("v1.1.0", digest: "sha256:invalid")) == null, "reject malformed digest");
    Check(UpdateOffer.Find(Example("v1.1.0", size: 999999999)) == null, "reject oversized update");
    Console.WriteLine($"{count} checks passed.");
}
finally { temp.Delete(true); }
