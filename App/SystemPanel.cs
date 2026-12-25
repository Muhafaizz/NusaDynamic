using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Management;
using System.Net.NetworkInformation;
using NAudio.CoreAudioApi;
namespace Nusa;

partial class Island
{
    [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr hwnd, out uint pid);
    [StructLayout(LayoutKind.Sequential)]
    struct InputInfo
    {
        public uint Size, Time;
    }
    [DllImport("user32.dll")] static extern bool GetLastInputInfo(ref InputInfo input);
    int period = 1;
    long lastSample = Environment.TickCount64;
    void Track()
    {
        long now = Environment.TickCount64;
        int seconds = (int)Math.Round((now - lastSample) / 1000.0);
        lastSample = now;
        var input = new InputInfo { Size = 8 };
        if (!GetLastInputInfo(ref input) || unchecked((uint)now - input.Time) > 60000)
            return;
        GetWindowThreadProcessId(GetForegroundWindow(), out uint id);
        if (id == 0 || id == Environment.ProcessId)
            return;
        try
        {
            using var proc = Process.GetProcessById((int)id);
            var name = proc.ProcessName;
            if (name is "LockApp" or "LogonUI" or "dwm")
                return;
            state.Sample(name, DateTime.Now, seconds);
            dirty = true;
            if (expanded && current == 11 && !IsMouseOver)
                Navigate(11);
        }
        catch (ArgumentException) { }
        catch (InvalidOperationException) { }
        catch (System.ComponentModel.Win32Exception) { }
    }
    UIElement Usage()
    {
        var day = DateOnly.FromDateTime(DateTime.Now);
        var summary = state.Totals(day, period).ToList();
        var days = Enumerable.Range(-6, 7).Select(d => day.AddDays(d)).ToArray();
        var times = days.Select(d => state.Usage.TryGetValue(d, out var a) ? a.Values.Sum() : 0).ToArray();
        var chart = Row();
        for (int i = 0; i < 7; i++)
        {
            var bar = new Border { Background = Ink(i == 6 ? mint : "#74829A"), Width = 21, Height = 3 + 75.0 * times[i] / Math.Max(1, times.Max()), CornerRadius = new(7), VerticalAlignment = VerticalAlignment.Bottom };
            var col = Col(bar, T(days[i].ToString("ddd", Logic.Id), 11, dim));
            col.Width = 36;
            col.VerticalAlignment = VerticalAlignment.Bottom;
            col.ToolTip = days[i].ToString("dd/MM") + "  " + Logic.Duration(times[i]);
            chart.Children.Add(col);
        }
        var left = Col(Row(B("Hari ini", () => { period = 1; Navigate(11); }, period == 1, 110), B("7 hari", () => { period = 7; Navigate(11); }, period == 7, 110)),
           T(Logic.Duration(summary.Sum(p => p.Value)), 36, white, true), T("Aktif  ·  waktu lokal perangkat", 12, dim), chart);
        var right = Col();
        foreach (var a in summary)
        {
            var row = Col(Row(T(a.Key, 14, white, true, 198), T(Logic.Duration(a.Value), 13, mint)),
                new Border { Background = Ink(mint), Height = 3, Width = 300.0 * a.Value / summary[0].Value, HorizontalAlignment = HorizontalAlignment.Left, Margin = new(4, 4, 0, 7) });
            right.Children.Add(row);
        }
        if (summary.Count == 0)
            right.Children.Add(T("Belum ada penggunaan tercatat.", 14, dim));
        return Col(Pair(left, Scroll(right, 212), 284), T($"Sampel tiap {state.SamplingSeconds} detik sejak Nusa berjalan. Berhenti setelah 1 menit tanpa input.", 12, dim));
    }
    static TVal? Wmi<TVal>(string scope, string query, Func<ManagementObjectCollection, TVal> read)
    {
        try
        {
            using var s = new ManagementObjectSearcher(scope, query);
            s.Options.Timeout = TimeSpan.FromSeconds(4);
            using var rows = s.Get();
            return read(rows);
        }
        catch { return default; }
    }
    static string? Value(string query, string field, string scope = @"root\cimv2") =>
        Wmi(scope, query, rows => rows.Cast<ManagementObject>().FirstOrDefault()?[field]?.ToString());
    static int? Brightness() => int.TryParse(Value("SELECT CurrentBrightness FROM WmiMonitorBrightness WHERE Active=TRUE", "CurrentBrightness", @"root\wmi"), out var b) ? b : null;
    static bool Bright(int value) => Wmi(@"root\wmi", "SELECT * FROM WmiMonitorBrightnessMethods WHERE Active=TRUE", rows =>
    {
        foreach (ManagementObject item in rows)
            return Convert.ToUInt32(item.InvokeMethod("WmiSetBrightness", new object[] { 0u, (byte)value })) == 0;
        return false;
    });
    static int? Audio(int? change = null)
    {
        try
        {
            using var unit = new MMDeviceEnumerator();
            using var device = unit.GetDefaultAudioEndpoint(DataFlow.Render, Role.Multimedia);
            var vol = device.AudioEndpointVolume;
            if (change.HasValue)
            {
                vol.MasterVolumeLevelScalar = change.Value / 100f;
                vol.Mute = change == 0;
            }
            return vol.Mute ? 0 : (int)Math.Round(vol.MasterVolumeLevelScalar * 100);
        }
        catch { return null; }
    }
    static Slider SliderFor(double width, double value, double max = 100) => new() { Width = width, Maximum = max, Value = value, IsMoveToPointEnabled = true, VerticalAlignment = VerticalAlignment.Center, Margin = new(5, 7, 5, 7) };
    static void Commit(Slider slider, Action<double> apply)
    {
        slider.AddHandler(Mouse.PreviewMouseUpEvent, new MouseButtonEventHandler((_, _) => apply(slider.Value)), true);
        slider.PreviewKeyUp += (_, _) => apply(slider.Value);
    }
    UIElement Volume(double width)
    {
        var v = smoke ? null : Audio();
        var slider = SliderFor(width, v ?? 0);
        slider.IsEnabled = v.HasValue;
        var level = T(v.HasValue ? v + "%" : "—", 13, dim, false, 43);
        slider.ValueChanged += (_, _) => level.Text = Math.Round(slider.Value) + "%";
        Commit(slider, x => { if (Audio((int)x) == null) Tell("Perangkat audio tidak tersedia."); });
        return Row(Glyph("\uE767", 17, mint), slider, level);
    }
    UIElement Settings()
    {
        var slider = SliderFor(203, 0);
        slider.IsEnabled = false;
        var level = T("…", 13, dim, false, 48);
        async void Init()
        {
            if (smoke)
                return;
            var v = await Task.Run(Brightness);
            slider.Value = v ?? 0;
            slider.IsEnabled = v.HasValue;
            level.Text = v.HasValue ? v + "%" : "—";
        }
        slider.ValueChanged += (_, _) => level.Text = Math.Round(slider.Value) + "%";
        Commit(slider, async x => { if (!await Task.Run(() => Bright((int)x))) Tell("Gunakan Tampilan di Pengaturan Windows."); });
        Init();
        var controls = new UniformGrid { Columns = 3, Rows = 2, Height = 166 };
        foreach (var (name, code, page) in new[] { ("Wi-Fi", "\uE701", "network-wifi"), ("Bluetooth", "\uE702", "bluetooth"), ("Pesawat", "\uE709", "network-airplanemode"), ("Tampilan", "\uE7F4", "display"), ("Suara", "\uE767", "sound"), ("Baterai", "\uE83A", "powersleep") })
        {
            var b = B(Center(Center(Glyph(code, 20, mint)), T(name, 13)), () => External("ms-settings:" + page));
            b.Padding = new(4);
            controls.Children.Add(b);
        }
        return Col(Pair(Col(Box(Col(T("Volume sistem", 14, white, true), Volume(203)), 8),
            Box(Col(T("Kecerahan layar", 14, white, true), Row(Glyph("\uE706", 17, mint), slider, level)), 8)), controls, 312),
            T("Tombol membuka pengaturan Windows. Kecerahan bergantung pada driver layar.", 12, dim),
            Row(T("Nusa   /   0.2 beta", 13, mint, true, 156), B(pending==null?"Preferensi Nusa":"Preferensi  •  Baru", Preferences, true, 151), B("Semua setelan", () => External("ms-settings:")), B("Keluar Nusa", Close)));
    }
    static string Percent(string? n) => n == null ? "—" : n + "%";
    static string Speed(double n) => n > 1048576 ? $"{n / 1048576:0.0} MB/s" : $"{n / 1024:0} KB/s";
    static string[] Metrics()
    {
        string cpu = Percent(Value("SELECT PercentProcessorTime FROM Win32_PerfFormattedData_PerfOS_Processor WHERE Name='_Total'", "PercentProcessorTime"));
        var ram = Wmi(@"root\cimv2", "SELECT FreePhysicalMemory,TotalVisibleMemorySize FROM Win32_OperatingSystem", r =>
        {
            var m = r.Cast<ManagementObject>().First();
            double total = Convert.ToDouble(m["TotalVisibleMemorySize"]);
            return $"{100 * (1 - Convert.ToDouble(m["FreePhysicalMemory"]) / total):0}%  /  {total / 1048576:0.#} GB";
        });
        var gpu = Wmi(@"root\cimv2", "SELECT Name,UtilizationPercentage FROM Win32_PerfFormattedData_GPUPerformanceCounters_GPUEngine", r =>
        {
            var engines = r.Cast<ManagementObject>().Select(x => (name: x["Name"].ToString()!.Split("_luid_").Last(), load: Convert.ToDouble(x["UtilizationPercentage"])));
            return $"{Math.Min(100, engines.GroupBy(x => x.name).Max(g => g.Sum(x => x.load))):0}%";
        });
        var disk = Wmi(@"root\cimv2", "SELECT DiskBytesPersec FROM Win32_PerfFormattedData_PerfDisk_PhysicalDisk WHERE Name='_Total'", r => Speed(Convert.ToDouble(r.Cast<ManagementObject>().First()["DiskBytesPersec"])));
        var net = Wmi(@"root\cimv2", "SELECT BytesReceivedPersec,BytesSentPersec FROM Win32_PerfFormattedData_Tcpip_NetworkInterface", r =>
        {
            var all = r.Cast<ManagementObject>().ToList();
            if (all.Count == 0)
                return "—";
            return "↓ " + Speed(all.Sum(n => Convert.ToDouble(n["BytesReceivedPersec"]))) + "   ↑ " + Speed(all.Sum(n => Convert.ToDouble(n["BytesSentPersec"])));
        });
        var zone = Value("SELECT CurrentTemperature FROM MSAcpi_ThermalZoneTemperature", "CurrentTemperature", @"root\wmi");
        var temp = double.TryParse(zone, out double t) && t > 2731 && t < 4100 ? $"{t / 10 - 273.15:0.#} °C" : "—";
        return [cpu, gpu ?? "—", ram ?? "—", disk ?? "—", net ?? "—", temp];
    }
    bool polling;
    UIElement Stats()
    {
        var grid = new UniformGrid { Columns = 3, Rows = 2, Height = 173 };
        var values = new List<TextBlock>();
        foreach (var name in new[] { "CPU", "GPU  ·  mesin tersibuk", "RAM", "Disk  ·  baca + tulis", "Jaringan", "Suhu  ·  zona ACPI" })
        {
            var value = T("…", name == "Jaringan" ? 13 : 19, white, true);
            values.Add(value);
            grid.Children.Add(Box(Col(T(name, 12, mint, true), value), 9));
        }
        async void Update()
        {
            if (smoke || polling)
                return;
            polling = true;
            try
            {
                var data = await Task.Run(Metrics);
                for (int i = 0; i < values.Count; i++)
                    values[i].Text = data[i];
            }
            catch { foreach (var v in values) v.Text = "—"; }
            finally { polling = false; }
        }
        pulse = () => { if (beats % state.SensorSeconds == 0) Update(); };
        Update();
        return Col(T("Aktivitas sistem", 21, white, true), grid, T($"Setiap {state.SensorSeconds} detik  ·  — berarti data tidak tersedia. Suhu zona ACPI bisa berbeda dari suhu CPU.", 12, dim));
    }
}
