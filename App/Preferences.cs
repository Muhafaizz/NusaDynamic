using System.Net.Http;
using System.Runtime.InteropServices;
using System.Security.Cryptography;
using System.Windows.Threading;
using System.Diagnostics;

namespace Nusa;

partial class Island
{
    readonly LinearGradientBrush backdrop;
    static readonly (string name, string accent, string top, string middle, string bottom)[] Schemes =
    [
        ("Laguna","#59F3DE","#48405F","#21202F","#101117"),
        ("Senja","#FFC095","#703F56","#3F2533","#19141A"),
        ("Angkasa","#B9CAFF","#354E81","#1C2843","#0D1220"),
        ("Lumut","#C0EF8E","#435640","#202E29","#0D1714")
    ];
    void ApplyTheme()
    {
        state.Palette = Math.Clamp(state.Palette, 0, Schemes.Length - 1);
        var colors = Schemes[state.Palette];
        mint = colors.accent;
        backdrop.GradientStops[0].Color = ((SolidColorBrush)Ink(colors.top)).Color;
        backdrop.GradientStops[1].Color = ((SolidColorBrush)Ink(colors.middle)).Color;
        backdrop.GradientStops[2].Color = ((SolidColorBrush)Ink(colors.bottom)).Color;
        backdrop.Opacity = Math.Clamp(state.Alpha, 72, 100) * .01;
        if (bar.Child is Border dash)
            dash.Background = Ink(mint);
    }

    const string RunPath = @"Software\Microsoft\Windows\CurrentVersion\Run";
    const string StartupName = "NusaIsland";
    string LaunchCommand => "\"" + Environment.ProcessPath + "\"";
    bool StartupEnabled()
    {
        if (smoke)
            return false;
        try
        {
            using var key = Registry.CurrentUser.OpenSubKey(RunPath);
            return string.Equals(key?.GetValue(StartupName) as string, LaunchCommand, StringComparison.OrdinalIgnoreCase);
        }
        catch { return false; }
    }
    void ToggleStartup()
    {
        if (smoke)
            return;
        bool enable = !StartupEnabled();
        using var key = Registry.CurrentUser.CreateSubKey(RunPath);
        if (enable)
            key.SetValue(StartupName, LaunchCommand, RegistryValueKind.String);
        else
            key.DeleteValue(StartupName, false);
        Preferences();
        Tell(enable ? "Nusa akan berjalan saat Anda masuk ke Windows." : "Mulai otomatis dimatikan.");
    }

    [StructLayout(LayoutKind.Sequential)]
    struct Bounds
    {
        public int Left, Top, Right, Bottom;
    }
    [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr handle, out Bounds rect);
    [DllImport("user32.dll")] static extern bool IsIconic(IntPtr handle);
    [DllImport("user32.dll")] static extern IntPtr GetShellWindow();
    [DllImport("user32.dll")] static extern IntPtr GetDesktopWindow();
    [DllImport("user32.dll")] static extern int GetSystemMetrics(int metric);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr handle, System.Text.StringBuilder text, int length);
    [DllImport("dwmapi.dll")] static extern int DwmGetWindowAttribute(IntPtr handle, int attr, out Bounds rect, int size);
    static bool Fullscreen()
    {
        var h = GetForegroundWindow();
        if (h == IntPtr.Zero || h == GetShellWindow() || h == GetDesktopWindow() || IsIconic(h))
            return false;
        GetWindowThreadProcessId(h, out uint id);
        if (id == Environment.ProcessId)
            return false;
        var name = new System.Text.StringBuilder(128);
        GetClassName(h, name, 128);
        if (name.ToString() is "Progman" or "WorkerW" or "Shell_TrayWnd" or "Shell_SecondaryTrayWnd")
            return false;
        if (DwmGetWindowAttribute(h, 9, out var r, Marshal.SizeOf<Bounds>()) != 0 && !GetWindowRect(h, out r))
            return false;
        return ScreenPolicy.Covers(r.Left, r.Top, r.Right, r.Bottom, GetSystemMetrics(0), GetSystemMetrics(1));
    }
    readonly DispatcherTimer gameWatch = new() { Interval = TimeSpan.FromSeconds(1) };
    bool gameHidden;
    void StartOptions()
    {
        gameWatch.Tick += (_, _) => CheckGame();
        if (state.Gaming)
        {
            gameWatch.Start();
            CheckGame();
        }
        if (state.AutoUpdate)
            _ = CheckUpdates(false);
    }
    void CheckGame()
    {
        if (hold > 0 || smoke)
            return;
        var hide = state.Gaming && Fullscreen();
        if (hide == gameHidden)
            return;
        gameHidden = hide;
        if (hide)
        {
            ClosePanel();
            Hide();
        }
        else
            Show();
    }
    void Preferences()
    {
        showingOptions = true;
        pulse = null;
        body.Children.Clear();
        bubble.Visibility = Visibility.Collapsed;
        void Refresh()
        {
            Changed();
            Preferences();
        }
        Button Toggle(string name, bool on, Action action) => B(name + (on ? "  ·  Aktif" : "  ·  Mati"), action, on, 151);
        var toggles = Row(
            Toggle("Eco", state.Eco, () => { state.Eco = !state.Eco; Refresh(); }),
            Toggle("Gaming", state.Gaming, () => { state.Gaming = !state.Gaming; if (!smoke) gameWatch.IsEnabled = state.Gaming; Refresh(); }),
            Toggle("Saat masuk", StartupEnabled(), ToggleStartup),
            Toggle("Auto Update", state.AutoUpdate, () => { state.AutoUpdate = !state.AutoUpdate; Refresh(); if (state.AutoUpdate && !smoke) _ = CheckUpdates(true); }));
        var palette = Row(T("Tema", 14, dim, true, 70));
        for (int i = 0; i < Schemes.Length; i++)
        {
            var k = i;
            var b = B(Schemes[i].name, () => { state.Palette = k; ApplyTheme(); Navigate(14); Refresh(); }, k == state.Palette, 128);
            if (k != state.Palette)
                b.Foreground = Ink(Schemes[k].accent);
            palette.Children.Add(b);
        }
        var opacity = SliderFor(129, state.Alpha, 100);
        opacity.Minimum = 72;
        var alpha = T(state.Alpha + "%", 13, mint, false, 43);
        opacity.ValueChanged += (_, _) => { state.Alpha = (int)Math.Round(opacity.Value); alpha.Text = state.Alpha + "%"; ApplyTheme(); Changed(); };
        var zoom = SliderFor(130, state.Zoom, 120);
        zoom.Minimum = 80;
        zoom.TickFrequency = 5;
        zoom.IsSnapToTickEnabled = true;
        var percent = T(state.Zoom + "%", 13, mint, false, 50);
        zoom.ValueChanged += (_, _) => { state.Zoom = (int)zoom.Value; percent.Text = state.Zoom + "%"; Changed(); };
        var change = Row(T("Opasitas", 13, dim, true, 90), opacity, alpha, T("Ukuran", 13, dim, true, 116), zoom, percent);
        var action = B(working ? "Memeriksa…" : pending == null ? "Cek pembaruan" : "Pasang " + pending.Tag, async () =>
        {
            if (pending == null)
                await CheckUpdates(true);
            else
                await InstallUpdate(pending);
        }, false, 184);
        action.IsEnabled = !working;
        body.Children.Add(Col(Row(B("‹  Kembali", () => Navigate(14)), T("Preferensi Nusa", 18, white, true, 273), action),
            toggles, T("Gaming menyembunyikan panel saat layar penuh. Saat masuk menjalankan Nusa setelah login.", 12, dim),
            palette, change, T($"Ukuran berlaku saat panel dibuka lagi. Sampel aplikasi {state.SamplingSeconds} dtk, sensor {state.SensorSeconds} dtk.", 12, dim),
            T(updateText, 12, mint, false, 620)));
    }

    UpdateOffer? pending;
    bool working;
    string updateText = "Auto Update memeriksa GitHub setiap 24 jam. Instalasi perlu persetujuan.";
    static readonly HttpClient releases = new() { Timeout = TimeSpan.FromMinutes(4) };
    async Task CheckUpdates(bool manual)
    {
        if (working || smoke || (!manual && DateTimeOffset.UtcNow - state.CheckedAt < TimeSpan.FromHours(24)))
            return;
        working = true;
        state.CheckedAt = DateTimeOffset.UtcNow;
        Changed();
        if (manual)
            Preferences();
        try
        {
            using var request = new HttpRequestMessage(HttpMethod.Get, $"https://api.github.com/repos/{UpdateOffer.Repo}/releases?per_page=20");
            request.Headers.UserAgent.ParseAdd("NusaIsland/0.2.0");
            using var timeout = new System.Threading.CancellationTokenSource(TimeSpan.FromSeconds(15));
            using var response = await releases.SendAsync(request, timeout.Token);
            response.EnsureSuccessStatusCode();
            pending = UpdateOffer.Find(await response.Content.ReadAsStringAsync(timeout.Token));
            updateText = pending == null ? "Belum ada installer lebih baru yang dapat diverifikasi." : "Tersedia " + pending.Tag + ". Pilih Pasang untuk mengunduh dan memeriksa installer.";
        }
        catch { updateText = "GitHub tidak dapat dihubungi. Coba lagi lewat Cek pembaruan."; }
        finally
        {
            working = false;
            if (expanded && current == 14 && body.Children.Count != 0 && showingOptions)
                Preferences();
            if (pending != null && !manual && expanded)
                Tell("Versi baru tersedia di Preferensi Nusa.");
        }
    }
    bool showingOptions;
    async Task InstallUpdate(UpdateOffer offer)
    {
        if (smoke || working)
            return;
        hold++;
        working = true;
        try
        {
            if (MessageBox.Show(this, "Unduh dan jalankan installer " + offer.Tag + " dari GitHub setelah pengecekan SHA-256? Nusa akan ditutup. Simpan isi rak dan selesaikan timer dahulu. Installer beta belum ditandatangani.", "Pembaruan Nusa", MessageBoxButton.YesNo, MessageBoxImage.Question, MessageBoxResult.No) != MessageBoxResult.Yes)
                return;
            Tell("Mengunduh pembaruan…", 240);
            string dir = Directory.CreateTempSubdirectory("NusaUpdate-").FullName;
            string path = Path.Combine(dir, UpdateOffer.AssetName);
            try
            {
                using var timeout = new System.Threading.CancellationTokenSource(TimeSpan.FromMinutes(4));
                var token = timeout.Token;
                using var response = await releases.GetAsync(offer.Url, HttpCompletionOption.ResponseHeadersRead, token);
                response.EnsureSuccessStatusCode();
                if (response.RequestMessage?.RequestUri?.Scheme != "https")
                    throw new InvalidDataException();
                await using (var dst = new FileStream(path, FileMode.CreateNew, FileAccess.Write, FileShare.None, 65536, true))
                {
                    using var src = await response.Content.ReadAsStreamAsync(token);
                    var buffer = new byte[65536];
                    for (int n; (n = await src.ReadAsync(buffer, token)) > 0;)
                    {
                        if (dst.Length + n > offer.Size)
                            throw new InvalidDataException();
                        await dst.WriteAsync(buffer.AsMemory(0, n), token);
                    }
                    if (dst.Length != offer.Size)
                        throw new InvalidDataException();
                }
                await File.WriteAllTextAsync(path + ":Zone.Identifier", "[ZoneTransfer]\r\nZoneId=3\r\n", token);
                using var file = File.OpenRead(path);
                if (!Convert.ToHexString(await System.Security.Cryptography.SHA256.HashDataAsync(file, token)).Equals(offer.Hash, StringComparison.OrdinalIgnoreCase))
                    throw new InvalidDataException();
                Save();
                if (dirty)
                    throw new IOException();
                Process.Start(new ProcessStartInfo(path) { UseShellExecute = true, WorkingDirectory = dir });
                Close();
            }
            catch { try { File.Delete(path); Directory.Delete(dir); } catch { } throw; }
        }
        catch { Tell("Pembaruan dibatalkan atau verifikasi gagal. Versi saat ini tetap digunakan."); }
        finally { working = false; hold--; }
    }
}
