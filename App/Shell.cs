global using System;
global using System.Collections.Generic;
global using System.Linq;
global using System.IO;
global using System.Windows;
global using System.Windows.Controls;
global using System.Windows.Controls.Primitives;
global using System.Windows.Input;
global using System.Windows.Media;
global using System.Windows.Media.Imaging;
global using System.Threading.Tasks;
global using Microsoft.Win32;
global using static Nusa.Ui;
using System.Diagnostics;
using System.Threading;
using System.Windows.Threading;
using System.Windows.Media.Animation;

namespace Nusa;

public partial class App : Application
{
    Mutex? single;
    protected override void OnStartup(StartupEventArgs e)
    {
        base.OnStartup(e);
        single = new Mutex(true, @"Local\NusaIsland01", out var first);
        if (!first)
        {
            Shutdown(e.Args.Contains("--smoke") ? 2 : 0);
            return;
        }
        try
        {
            new Island(e.Args.Contains("--smoke")).Show();
        }
        catch (Exception ex) { MessageBox.Show(ex.Message, "Nusa"); Shutdown(1); }
    }
}
static class Ui
{
    public static string mint = "#59F3DE";
    public const string dim = "#C5C4D6", white = "#FCFBFF", dark = "#10141C", glass = "#19FFFFFF";
    public static Brush Ink(string color)
    {
        var brush = new SolidColorBrush((Color)ColorConverter.ConvertFromString(color));
        brush.Freeze();
        return brush;
    }
    public static TextBlock T(string text, double size = 14, string color = white, bool bold = false, double width = double.NaN) =>
        new()
        {
            Text = text,
            FontSize = size,
            FontWeight = bold ? FontWeights.SemiBold : FontWeights.Normal,
            Foreground = Ink(color),
            Margin = new Thickness(4, 2, 4, 2),
            VerticalAlignment = VerticalAlignment.Center,
            Width = width,
            TextTrimming = TextTrimming.CharacterEllipsis
        };
    public static Button B(object label, Action action, bool active = false, double width = double.NaN)
    {
        var b = new Button { Content = label, Background = Ink(active ? mint : glass), Foreground = Ink(active ? dark : white), Width = width };
        b.Click += (_, _) => action();
        return b;
    }
    public static StackPanel Col(params UIElement[] items)
    {
        var s = new StackPanel();
        foreach (var item in items)
            s.Children.Add(item);
        return s;
    }
    public static StackPanel Row(params UIElement[] items)
    {
        var s = Col(items);
        s.Orientation = Orientation.Horizontal;
        return s;
    }
    public static StackPanel Center(params UIElement[] items)
    {
        var s = Col(items);
        s.HorizontalAlignment = HorizontalAlignment.Center;
        s.VerticalAlignment = VerticalAlignment.Center;
        return s;
    }
    public static Border Box(UIElement child, int padding = 10, string color = glass) => new()
    {
        Background = Ink(color),
        CornerRadius = new(16),
        Padding = new(padding),
        Margin = new(3),
        Child = child
    };
    public static Grid Pair(UIElement first, UIElement second, double leftWidth)
    {
        var g = new Grid();
        g.ColumnDefinitions.Add(new()
        {
            Width = new(leftWidth)
        });
        g.ColumnDefinitions.Add(new());
        Grid.SetColumn(second, 1);
        g.Children.Add(first);
        g.Children.Add(second);
        return g;
    }
    public static TextBox Field(string value, double width, string hint, Action? enter = null)
    {
        var box = new TextBox { Text = value, Width = width, ToolTip = hint, MaxLength = 2048 };
        System.Windows.Automation.AutomationProperties.SetName(box, hint);
        box.KeyDown += (_, e) => { if (e.Key == Key.Enter && enter != null) { e.Handled = true; enter(); } };
        return box;
    }
    public static ScrollViewer Scroll(UIElement child, double height) => new() { Content = child, Height = height, VerticalScrollBarVisibility = ScrollBarVisibility.Auto, HorizontalScrollBarVisibility = ScrollBarVisibility.Disabled };
    public static TextBlock Glyph(string sign, double size = 18, string color = white)
    {
        var t = T(sign, size, color);
        t.FontFamily = new FontFamily("Segoe Fluent Icons, Segoe MDL2 Assets");
        return t;
    }
    public static string Asset(string name) => Path.Combine(AppContext.BaseDirectory, "Assets", name + ".png");
    public static BitmapImage Picture(string path, int width = 0)
    {
        var b = new BitmapImage();
        b.BeginInit();
        b.CacheOption = BitmapCacheOption.OnLoad;
        b.DecodePixelWidth = width;
        b.UriSource = new Uri(path, UriKind.Absolute);
        b.EndInit();
        b.Freeze();
        return b;
    }
    public static void Launch(string url) => Process.Start(new ProcessStartInfo(url) { UseShellExecute = true });
}
partial class Island : Window
{
    readonly bool smoke;
    readonly State state;
    readonly string folder, config;
    static readonly string[] Titles = ["Media", "Cari file", "Asisten AI", "Kalender", "Tugas", "Catatan", "Rak & clipboard", "Wallpaper", "Tangkap layar", "Konversi", "Sistem", "Waktu layar", "Cuaca", "Timer", "Pengaturan"];
    const string Icons = "\uE8D6\uE721\uE99A\uE787\uE73A\uE70B\uE77F\uEB9F\uE722\uE8AB\uE9D9\uE823\uE753\uE916\uE713";
    readonly Grid body = new() { Height = 250, Margin = new(0, 6, 0, 0) };
    readonly UniformGrid tabs = new() { Rows = 1, Columns = 15, Height = 42 };
    readonly Grid surface = new() { Width = 680, Height = 336 };
    readonly TextBlock toast = T("", 13, white, true);
    readonly Border bubble;
    readonly Border bar = new()
    {
        Background = Ink("#ED12121B"),
        CornerRadius = new(0, 0, 10, 10),
        Child = new Border
        {
            Background = Ink("#BDD5D6E2"),
            Width = 42,
            Height = 3,
            CornerRadius = new(2)
        }
    };
    readonly DispatcherTimer leave = new() { Interval = TimeSpan.FromMilliseconds(470) };
    readonly DispatcherTimer hover = new() { Interval = TimeSpan.FromMilliseconds(155) };
    readonly DispatcherTimer tick = new() { Interval = TimeSpan.FromSeconds(1) };
    readonly DispatcherTimer saver = new() { Interval = TimeSpan.FromMilliseconds(650) };
    int current = 3, hold, beats, version;
    bool expanded, dirty;
    DateTime noticeEnd, ignoreUntil;
    Action? pulse;
    public Island(bool test)
    {
        smoke = test;
        folder = test ? Directory.CreateTempSubdirectory("NusaCheck").FullName : Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "NusaIsland");
        Directory.CreateDirectory(folder);
        config = Path.Combine(folder, "state.json");
        try
        {
            state = State.Read(config);
        }
        catch { File.Move(config, config + "." + DateTime.Now.Ticks + ".bak"); state = new(); }
        Title = "Nusa Island";
        WindowStyle = WindowStyle.None;
        ResizeMode = ResizeMode.NoResize;
        AllowsTransparency = true;
        Background = Brushes.Transparent;
        Topmost = true;
        ShowActivated = false;
        ShowInTaskbar = false;
        FontFamily = new("Segoe UI Variable Text, Segoe UI");
        UseLayoutRounding = true;
        AllowDrop = true;
        WindowStartupLocation = WindowStartupLocation.Manual;
        backdrop = new LinearGradientBrush { StartPoint = new(0, 0), EndPoint = new(.23, 1) };
        backdrop.GradientStops.Add(new((Color)ColorConverter.ConvertFromString("#F248405F"), 0));
        backdrop.GradientStops.Add(new((Color)ColorConverter.ConvertFromString("#F521202F"), .44));
        backdrop.GradientStops.Add(new((Color)ColorConverter.ConvertFromString("#FA101117"), 1));
        surface.Children.Add(new Border
        {
            Background = backdrop,
            CornerRadius = new(0, 0, 30, 30),
            Padding = new(18, 10, 18, 16),
            BorderThickness = new(1, 0, 1, 1),
            BorderBrush = Ink("#32FFFFFF"),
            Child = Col(tabs, body)
        });
        ApplyTheme();
        bubble = Box(toast, 8, "#FC383345");
        bubble.VerticalAlignment = VerticalAlignment.Bottom;
        bubble.HorizontalAlignment = HorizontalAlignment.Center;
        bubble.Margin = new(10, 0, 10, 8);
        bubble.MaxWidth = 640;
        bubble.Visibility = Visibility.Collapsed;
        surface.Children.Add(bubble);
        MouseEnter += (_, _) => { leave.Stop(); if (!expanded && DateTime.Now > ignoreUntil) hover.Start(); };
        MouseLeave += (_, _) => { hover.Stop(); if (expanded) leave.Start(); };
        MouseLeftButtonDown += (_, _) => { if (!expanded) Open(); };
        hover.Tick += (_, _) => { hover.Stop(); if (IsMouseOver) Open(); };
        leave.Tick += (_, _) =>
        {
            if (hold > 0 || smoke || Mouse.Captured != null || IsMouseOver)
                return;
            if (IsActive && Keyboard.FocusedElement is TextBox)
                return;
            ClosePanel();
        };
        PreviewKeyDown += (_, e) =>
        {
            if (e.Key == Key.Escape)
            {
                ClosePanel();
                e.Handled = true;
            }
            else if (e.Key == Key.V && Keyboard.Modifiers == ModifierKeys.Control && Keyboard.FocusedElement is not TextBox)
            {
                Paste();
                e.Handled = true;
            }
        };
        Deactivated += (_, _) => { if (expanded && !IsMouseOver) leave.Start(); };
        WireDrop();
        saver.Tick += (_, _) => { saver.Stop(); Save(); };
        tick.Tick += (_, _) =>
        {
            beats += (int)tick.Interval.TotalSeconds;
            if (Environment.TickCount64 - lastSample >= state.SamplingSeconds * 1000 - 200 && !smoke)
                Track();
            if (beats >= 60)
            {
                Save();
                beats = 0;
                if (!smoke && state.AutoUpdate && DateTimeOffset.UtcNow - state.CheckedAt >= TimeSpan.FromHours(24))
                    _ = CheckUpdates(false);
            }
            if (DateTime.Now > noticeEnd)
                bubble.Visibility = Visibility.Collapsed;
            if (clock.Running && clock.Left(DateTimeOffset.Now) == TimeSpan.Zero)
            {
                clock.Reset();
                System.Media.SystemSounds.Exclamation.Play();
                bool wasClosed = !expanded && !gameHidden;
                if (wasClosed)
                {
                    current = 13;
                    Open();
                }
                Tell("Waktu habis", 6);
                if (wasClosed)
                    HideTimerNotice(version);
            }
            if (expanded)
                pulse?.Invoke();
        };
        Closed += (_, _) => { gameWatch.Stop(); tick.Stop(); Save(); CleanupShelf(); if (smoke) Directory.Delete(folder, true); };
        Loaded += async (_, _) => { tick.Start(); if (test) await Smoke(); else StartOptions(); };
        if (!test)
            Application.Current.DispatcherUnhandledException += (_, e) => { e.Handled = true; Tell(e.Exception.Message); };
        ClosePanel();
    }
    async void HideTimerNotice(int page)
    {
        await Task.Delay(6200);
        if (expanded && version == page && !IsMouseOver && hold == 0 && Keyboard.FocusedElement is not TextBox)
            ClosePanel();
    }
    void Changed()
    {
        dirty = true;
        saver.Stop();
        saver.Start();
    }
    void Save()
    {
        if (dirty)
            try
            {
                state.Write(config);
                dirty = false;
            }
            catch { Tell("Gagal menyimpan data lokal."); }
    }
    void Tell(string msg, int seconds = 4)
    {
        toast.Text = msg.Replace('\n', ' ');
        bubble.Visibility = Visibility.Visible;
        noticeEnd = DateTime.Now.AddSeconds(seconds);
    }
    void Open()
    {
        hover.Stop();
        leave.Stop();
        if (expanded || gameHidden || (!smoke && state.Gaming && Fullscreen()))
            return;
        expanded = true;
        tick.Interval = TimeSpan.FromSeconds(1);
        double scale = Math.Min(Math.Clamp(state.Zoom, 80, 120) / 100d, Math.Min(SystemParameters.PrimaryScreenWidth / 680, SystemParameters.PrimaryScreenHeight / 336));
        Width = 680 * scale;
        Height = 336 * scale;
        Left = (SystemParameters.PrimaryScreenWidth - Width) / 2;
        Top = 0;
        surface.LayoutTransform = new ScaleTransform(scale, scale);
        Content = surface;
        Navigate(current);
        if (SystemParameters.ClientAreaAnimation && !smoke && !state.Eco)
            surface.BeginAnimation(OpacityProperty, new DoubleAnimation(.35, 1, TimeSpan.FromMilliseconds(140)));
    }
    void ClosePanel()
    {
        expanded = false;
        tick.Interval = TimeSpan.FromSeconds(clock.Running ? 1 : state.SamplingSeconds);
        hover.Stop();
        leave.Stop();
        pulse = null;
        version++;
        searchToken?.Cancel();
        body.Children.Clear();
        Width = 90;
        Height = 11;
        Top = 0;
        Left = (SystemParameters.PrimaryScreenWidth - Width) / 2;
        Content = bar;
        bubble.Visibility = Visibility.Collapsed;
        Save();
    }
    void Navigate(int tab)
    {
        current = tab;
        showingOptions = false;
        version++;
        pulse = null;
        searchToken?.Cancel();
        bubble.Visibility = Visibility.Collapsed;
        tabs.Children.Clear();
        body.Children.Clear();
        for (int i = 0; i < Titles.Length; i++)
        {
            int n = i;
            var icon = Glyph(Icons[i].ToString(), 17, i == tab ? mint : "#DBD8E8");
            icon.HorizontalAlignment = HorizontalAlignment.Center;
            var dot = new Border { Background = i == tab ? Ink(mint) : Brushes.Transparent, Width = 5, Height = 5, CornerRadius = new(5), Margin = new(0, 4, 0, 0) };
            var b = B(Col(icon, dot), () => Navigate(n));
            b.Padding = new(0);
            b.Background = Brushes.Transparent;
            b.ToolTip = Titles[i];
            ToolTipService.SetInitialShowDelay(b, 160);
            System.Windows.Automation.AutomationProperties.SetName(b, Titles[i]);
            tabs.Children.Add(b);
        }
        Func<UIElement>[] pages = [MediaPage, SearchPage, AI, CalendarPage, TasksPage, Notes, Shelf, Walls, Capture, ConvertPage, Stats, Usage, Weather, TimerPage, Settings];
        body.Children.Add(pages[tab]());
    }
    bool Dialog(CommonDialog d)
    {
        hold++;
        try
        {
            return d.ShowDialog(this) == true;
        }
        finally { hold--; if (!IsMouseOver) leave.Start(); }
    }
    void External(string address)
    {
        Launch(address);
        ClosePanel();
    }
    async Task Smoke()
    {
        try
        {
            Open();
            for (int i = 0; i < Titles.Length; i++)
            {
                Navigate(i);
                UpdateLayout();
                await Dispatcher.Yield(DispatcherPriority.ApplicationIdle);
                if (body.Children.Count != 1 || tabs.Children.Count != 15 || surface.ActualWidth < 600)
                    throw new InvalidOperationException(Titles[i]);
                var bitmap = new RenderTargetBitmap(680, 336, 96, 96, PixelFormats.Pbgra32);
                bitmap.Render(surface);
                var encoder = new PngBitmapEncoder();
                encoder.Frames.Add(BitmapFrame.Create(bitmap));
                using var png = File.Create($"tab-{i:00}.png");
                encoder.Save(png);
            }
            var doc = Path.Combine(folder, "sample.txt");
            File.WriteAllText(doc, "Nusa | 123 ABC");
            foreach (string file in new[] { doc, Asset("openai") })
            {
                using var bytes = new MemoryStream();
                Encode(file, "pdf", bytes);
                if (bytes.ToArray().Length < 100)
                    throw new InvalidDataException("PDF");
            }
            if (smoke && Environment.GetCommandLineArgs().Contains("--record"))
                await RecordTests();
            ClosePanel();
            Application.Current.Shutdown(0);
        }
        catch (Exception e) { File.WriteAllText("smoke-failure.txt", e.ToString()); Application.Current.Shutdown(1); }
    }
}
