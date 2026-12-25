using System.Globalization;
using System.Text.Json;
using System.Net.Http;
namespace Nusa;

partial class Island
{
    DateOnly? focus;
    int mode;
    readonly Countdown clock = new();
    TimeZoneInfo Zone
    {
        get
        {
            try
            {
                return string.IsNullOrEmpty(state.Zone) ? TimeZoneInfo.Local : TimeZoneInfo.FindSystemTimeZoneById(state.Zone);
            }
            catch { return TimeZoneInfo.Local; }
        }
    }
    DateTime Now => TimeZoneInfo.ConvertTimeFromUtc(DateTime.UtcNow, Zone);
    void AddTask(TextBox field, DateOnly day, int page)
    {
        var text = field.Text.Trim();
        if (text.Length == 0)
        {
            field.Focus();
            return;
        }
        state.Tasks.Add(new(text, Now, day));
        Changed();
        Navigate(page);
    }
    UIElement CalendarPage()
    {
        var now = Now;
        var today = DateOnly.FromDateTime(now);
        var date = focus ?? today;
        var time = T(now.ToString("HH:mm:ss"), 16, white, true);
        pulse = () => { var next = Now; if (DateOnly.FromDateTime(next) != today) Navigate(3); else time.Text = next.ToString("HH:mm:ss"); };
        var left = Col(Row(T(date.ToString("dd"), 56, white, true),
            Center(T(date.ToString("dddd", Logic.Id), 17, mint, true), T((date == today ? "Hari ini" : "Dipilih") + "  ·  W" + ISOWeek.GetWeekOfYear(date.ToDateTime(TimeOnly.MinValue)), 12, dim), time)));
        var list = Col();
        foreach (var item in state.Filter(date, 0))
            list.Children.Add(T((item.Done ? "✓  " : "•  ") + item.Name, 13, item.Done ? dim : white, false, 225));
        if (list.Children.Count == 0)
            list.Children.Add(T("Belum ada tugas", 14, dim));
        left.Children.Add(Scroll(list, 76));
        var entry = Field("", 182, "Tambah tugas");
        entry.MaxLength = 180;
        void Add() => AddTask(entry, date, 3);
        entry.KeyDown += (_, e) => { if (e.Key == Key.Enter) Add(); };
        left.Children.Add(Row(entry, B("+", Add, true, 41)));
        var z = B("◷  " + (state.Zone == "" ? "Waktu lokal" : state.Zone == "Singapore Standard Time" ? "Makassar · UTC+8" : state.Zone), Zones, false, 230);
        z.ToolTip = Zone.DisplayName;
        left.Children.Add(z);
        void Move(int offset)
        {
            if (date.Year is > 2 and < 9998)
            {
                focus = date.AddMonths(offset);
                Navigate(3);
            }
        }
        var right = Col(Row(T(date.ToString("MMMM yyyy", Logic.Id), 18, white, true, 212), B("Kini", () => { focus = null; Navigate(3); }), B("‹", () => Move(-1)), B("›", () => Move(1))));
        var grid = new UniformGrid { Columns = 7, Rows = 7, Height = 209 };
        foreach (var day in new[] { "Min", "Sen", "Sel", "Rab", "Kam", "Jum", "Sab" })
        {
            var t = T(day, 12, dim, true);
            t.TextAlignment = TextAlignment.Center;
            grid.Children.Add(t);
        }
        for (int i = 0; i < 42; i++)
        {
            var d = Logic.FirstCell(date).AddDays(i);
            var b = B(d.Day.ToString(), () => { focus = d; Navigate(3); }, d == date, 36);
            b.Padding = new(0);
            b.Margin = new(0, 1, 0, 1);
            b.ToolTip = d.ToString("D", Logic.Id);
            if (d != date)
            {
                b.Background = d == today ? Ink("#4554DCCF") : Brushes.Transparent;
                b.Foreground = Ink(state.Tasks.Any(t => t.Day == d && !t.Done) ? mint : d.Month == date.Month ? white : "#807F95");
            }
            grid.Children.Add(b);
        }
        right.Children.Add(grid);
        return Pair(left, right, 265);
    }
    void Zones()
    {
        body.Children.Clear();
        pulse = null;
        var list = Col();
        var input = Field("", 245, "Cari nama kota atau zona waktu");
        void Pick(string id)
        {
            state.Zone = id;
            focus = null;
            Changed();
            Navigate(3);
        }
        var zones = TimeZoneInfo.GetSystemTimeZones().ToArray();
        void Fill()
        {
            list.Children.Clear();
            foreach (var zone in zones.Where(z => (z.DisplayName + " " + z.Id).Contains(input.Text, StringComparison.OrdinalIgnoreCase)))
            {
                var b = B(T(zone.DisplayName, 13, white, false, 560), () => Pick(zone.Id));
                list.Children.Add(b);
            }
        }
        input.TextChanged += (_, _) => Fill();
        Fill();
        body.Children.Add(Col(Row(B("‹", () => Navigate(3)), T("Cari kota", 14, dim), input, B("Lokal", () => Pick("")), B("Makassar", () => Pick("Singapore Standard Time"))), Scroll(list, 201)));
    }
    UIElement TasksPage()
    {
        var day = DateOnly.FromDateTime(Now);
        var tabsRow = Row(T("Tugas", 20, white, true, 158));
        var filters = new[] { "Hari ini", "Kemarin", "7 hari", "Semua" };
        for (int i = 0; i < 4; i++)
        {
            int k = i;
            tabsRow.Children.Add(B(filters[i], () => { mode = k; Navigate(4); }, mode == i, 108));
        }
        var list = Col();
        foreach (var todo in state.Filter(day, mode))
        {
            var check = new CheckBox { IsChecked = todo.Done, VerticalAlignment = VerticalAlignment.Center, Margin = new(11, 0, 10, 0) };
            check.Click += (_, _) => { state.Tasks[state.Tasks.IndexOf(todo)] = todo with { Done = check.IsChecked == true }; Changed(); Navigate(4); };
            var title = T(todo.Name, 14, todo.Done ? dim : white, true, 515);
            title.ToolTip = todo.Name;
            if (todo.Done)
                title.TextDecorations = TextDecorations.Strikethrough;
            var stamp = todo.Day.ToString("dddd, dd MMM yyyy", Logic.Id) + "   ·   Dibuat " + todo.Created.ToString("dd/MM/yyyy  HH:mm");
            list.Children.Add(Box(Row(check, Col(title, T(stamp, 11, dim)), B("×", () => { state.Tasks.Remove(todo); Changed(); Navigate(4); })), 4));
        }
        if (list.Children.Count == 0)
            list.Children.Add(T("Belum ada tugas pada rentang ini.", 14, dim));
        var field = Field("", 480, "Tugas baru untuk hari ini");
        field.MaxLength = 180;
        void Add()
        {
            if (field.Text.Trim().Length > 0)
            {
                mode = 0;
                AddTask(field, DateOnly.FromDateTime(Now), 4);
            }
        }
        field.KeyDown += (_, e) => { if (e.Key == Key.Enter) Add(); };
        return Col(tabsRow, Scroll(list, 165), Row(field, B("+  Hari ini", Add, true, 142)));
    }
    UIElement Notes()
    {
        var box = Field(state.Notes, 630, "Catatan lokal");
        box.Height = 199;
        box.VerticalContentAlignment = VerticalAlignment.Top;
        box.AcceptsReturn = true;
        box.TextWrapping = TextWrapping.Wrap;
        box.MaxLength = 64000;
        box.VerticalScrollBarVisibility = ScrollBarVisibility.Auto;
        box.TextChanged += (_, _) => { state.Notes = box.Text; Changed(); };
        return Col(Row(T("Catatan", 21, white, true, 290), T("Tersimpan otomatis di laptop ini", 13, dim)), box);
    }
    UIElement TimerPage()
    {
        var big = T("", 61, white, true);
        big.TextAlignment = TextAlignment.Center;
        var input = Field("25", 72, "Menit, 1 hingga 1440");
        void Start()
        {
            if (clock.Running)
                clock.Pause(DateTimeOffset.Now);
            else if (clock.Paused > TimeSpan.Zero)
                clock.Start(clock.Paused, DateTimeOffset.Now);
            else if (int.TryParse(input.Text, out int mins) && mins is >= 1 and <= 1440)
                clock.Start(TimeSpan.FromMinutes(mins), DateTimeOffset.Now);
            else
            {
                Tell("Masukkan 1 sampai 1440 menit.");
                return;
            }
            Navigate(13);
        }
        var label = clock.Running ? "Jeda" : clock.Paused > TimeSpan.Zero ? "Lanjut" : "Mulai";
        input.IsEnabled = label == "Mulai";
        pulse = () => big.Text = Logic.Duration(Math.Ceiling(clock.Left(DateTimeOffset.Now).TotalSeconds));
        pulse();
        var times = Row(input, T("menit", 14, dim), B(label, Start, true, 95), B("Reset", () => { clock.Reset(); Navigate(13); }));
        var presets = Row();
        foreach (int mins in new[] { 5, 10, 15, 25, 45, 60 })
        {
            var b = B(mins + " m", () => input.Text = mins.ToString());
            b.IsEnabled = input.IsEnabled;
            presets.Children.Add(b);
        }
        return Center(Center(T("TIMER", 12, mint, true)), Center(big), Center(times), Center(presets));
    }
    static readonly HttpClient http = new() { Timeout = TimeSpan.FromSeconds(12) };
    string? forecast;
    UIElement Weather()
    {
        var city = Field(state.City, 286, "Kota");
        var result = T(forecast ?? "Masukkan nama kota, lalu klik Cek cuaca.", 17, white, true, 600);
        result.Height = 119;
        result.TextWrapping = TextWrapping.Wrap;
        result.TextAlignment = TextAlignment.Center;
        result.Padding = new(0, 19, 0, 0);
        async void Fetch()
        {
            var q = city.Text.Trim();
            if (q.Length is < 2 or > 100)
                return;
            int page = version;
            try
            {
                result.Text = "Mencari kota…";
                using var doc = JsonDocument.Parse(await http.GetStringAsync("https://geocoding-api.open-meteo.com/v1/search?count=1&language=id&name=" + Uri.EscapeDataString(q)));
                var place = doc.RootElement.GetProperty("results")[0];
                string lat = place.GetProperty("latitude").GetRawText(), lon = place.GetProperty("longitude").GetRawText();
                using var weather = JsonDocument.Parse(await http.GetStringAsync($"https://api.open-meteo.com/v1/forecast?latitude={lat}&longitude={lon}&current=weather_code,temperature_2m,apparent_temperature,relative_humidity_2m,wind_speed_10m&timezone=auto"));
                var c = weather.RootElement.GetProperty("current");
                if (page != version)
                    return;
                forecast = result.Text = $"{place.GetProperty("name")}, {place.GetProperty("country")}    ·    {c.GetProperty("temperature_2m")} °C   {Logic.Weather(c.GetProperty("weather_code").GetInt32())}\nTerasa {c.GetProperty("apparent_temperature")} °C    ·    Kelembapan {c.GetProperty("relative_humidity_2m")}%    ·    Angin {c.GetProperty("wind_speed_10m")} km/jam\n{c.GetProperty("time").GetString()?.Replace('T', ' ')}   {weather.RootElement.GetProperty("timezone")}";
                state.City = q;
                Changed();
            }
            catch { result.Text = "Cuaca tidak tersedia. Cek nama kota dan koneksi internet."; }
        }
        city.KeyDown += (_, e) => { if (e.Key == Key.Enter) Fetch(); };
        return Center(Center(Row(Glyph("\uE753", 22, mint), city, B("Cek cuaca", Fetch, true))), Box(result, 4), Center(B("Data cuaca dan geocoding oleh Open-Meteo", () => External("https://open-meteo.com/"))));
    }
}
