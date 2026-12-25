using System.Collections.Specialized;
using System.Threading;
using System.Diagnostics;
using System.Runtime.InteropServices;
namespace Nusa;

partial class Island
{
    record Piece(string Name, string? Path, string? Text, bool Image = false);
    readonly List<Piece> shelf = [];
    readonly HashSet<Piece> selected = [];
    readonly List<string> temps = [];
    bool dragging;
    CancellationTokenSource? searchToken;
    string root = Environment.GetFolderPath(Environment.SpecialFolder.UserProfile);
    void WireDrop()
    {
        DragOver += (_, e) =>
        {
            if (dragging)
            {
                e.Effects = DragDropEffects.None;
                e.Handled = true;
                return;
            }
            if (!expanded)
                Open();
            if (current != 6 && current != 9)
                Navigate(6);
            leave.Stop();
            e.Effects = e.AllowedEffects & DragDropEffects.Copy;
            e.Handled = true;
        };
        DragLeave += (_, _) => { if (expanded) leave.Start(); };
        Drop += (_, e) =>
        {
            e.Handled = true;
            e.Effects = DragDropEffects.None;
            if (dragging)
                return;
            if (!expanded)
                Open();
            if (current == 9 && e.Data.GetData(DataFormats.FileDrop) is string[] files && files.Length > 0)
            {
                source = files[0];
                Navigate(9);
            }
            else
                Accept(e.Data);
            e.Effects = e.AllowedEffects & DragDropEffects.Copy;
        };
    }
    void Paste()
    {
        if (Clipboard.ContainsFileDropList() && Clipboard.GetDataObject() is { } files)
            Accept(files);
        else if (Clipboard.ContainsImage() && Clipboard.GetImage() is { } bitmap)
        {
            var img = new DataObject();
            img.SetImage(bitmap);
            Accept(img);
        }
        else if (Clipboard.GetDataObject() is { } data)
            Accept(data);
    }
    void Accept(IDataObject data)
    {
        if (data.GetDataPresent(DataFormats.FileDrop) && data.GetData(DataFormats.FileDrop) is string[] paths)
        {
            foreach (var path in paths.Take(150))
                if (File.Exists(path) || Directory.Exists(path))
                {
                    var entry = new Piece(Path.GetFileName(path), path, null);
                    if (!shelf.Contains(entry))
                        shelf.Insert(0, entry);
                }
        }
        else if (data.GetData(DataFormats.Bitmap) is BitmapSource pic)
        {
            if ((long)pic.PixelWidth * pic.PixelHeight > 32_000_000)
            {
                Tell("Gambar terlalu besar.");
                return;
            }
            var path = Path.Combine(folder, "paste-" + Guid.NewGuid() + ".png");
            using (var stream = File.Create(path))
            {
                var encoder = new PngBitmapEncoder();
                encoder.Frames.Add(BitmapFrame.Create(pic));
                encoder.Save(stream);
            }
            temps.Add(path);
            shelf.Insert(0, new("Gambar " + DateTime.Now.ToString("HH.mm.ss"), path, null, true));
        }
        else if ((data.GetData(DataFormats.UnicodeText) ?? data.GetData(DataFormats.Text)) is string text && text.Trim().Length > 0)
            shelf.Insert(0, new(text.Trim().Replace('\n', ' '), null, text));
        else
        {
            Tell("Tempel gambar, teks, tautan, folder atau file.");
            return;
        }
        Navigate(6);
    }
    void CleanupShelf()
    {
        foreach (var tmp in temps)
            try
            {
                File.Delete(tmp);
            }
            catch (IOException) { }
            catch (UnauthorizedAccessException) { }
    }
    DataObject Package(Piece[] pieces)
    {
        var obj = new DataObject();
        var paths = new StringCollection();
        foreach (var p in pieces)
            if (p.Path is { } path)
            {
                if (!File.Exists(path) && !Directory.Exists(path))
                    throw new IOException("Item sudah berpindah atau dihapus.");
                paths.Add(path);
            }
        if (paths.Count > 0)
            obj.SetFileDropList(paths);
        if (pieces.Any(p => p.Text != null))
            obj.SetText(string.Join(Environment.NewLine, pieces.Where(p => p.Text != null).Select(p => p.Text)));
        if (pieces.Length == 1 && pieces[0].Image)
            obj.SetImage(Picture(pieces[0].Path!));
        return obj;
    }
    void Draggable(FrameworkElement element, Piece piece)
    {
        Point? start = null;
        element.PreviewMouseLeftButtonDown += (_, e) => start = e.GetPosition(this);
        element.PreviewMouseLeftButtonUp += (_, _) => start = null;
        element.PreviewMouseMove += (_, e) =>
        {
            if (start == null || e.LeftButton != MouseButtonState.Pressed || dragging || (e.GetPosition(this) - start.Value).Length < 6)
                return;
            start = null;
            var items = selected.Contains(piece) ? shelf.Where(selected.Contains).ToArray() : [piece];
            var data = Package(items);
            dragging = true;
            hold++;
            try
            {
                DragDrop.DoDragDrop(element, data, DragDropEffects.Copy);
            }
            finally { dragging = false; hold--; if (!IsMouseOver) leave.Start(); }
        };
    }
    UIElement Shelf()
    {
        var items = new WrapPanel();
        foreach (var p in shelf)
        {
            string label = p.Path == null ? (Uri.TryCreate(p.Text, UriKind.Absolute, out var u) && u.Scheme is "http" or "https" ? "TAUTAN" : "TEKS") :
                Directory.Exists(p.Path) ? "FOLDER" : Path.GetExtension(p.Path).ToUpperInvariant().TrimStart('.');
            UIElement icon = T(label, 12, mint, true, 78);
            if (p.Image)
                try
                {
                    icon = new Image { Source = Picture(p.Path!, 75), Height = 26, Width = 75 };
                }
                catch (IOException) { }
            var title = T(p.Name, 12, white, false, 100);
            title.TextAlignment = TextAlignment.Center;
            var card = Box(Col(Row(icon, T(selected.Contains(p) ? "✓" : "○", 13, mint)), title), 5, selected.Contains(p) ? "#405DE8D5" : glass);
            card.Width = 117;
            card.Height = 77;
            card.Cursor = Cursors.Hand;
            card.ToolTip = p.Path ?? p.Text;
            Draggable(card, p);
            card.MouseLeftButtonUp += (_, _) => { if (!selected.Add(p)) selected.Remove(p); Navigate(6); };
            items.Children.Add(card);
        }
        var header = Row(T($"Rak  ·  {shelf.Count}", 18, white, true, 130), B("Tempel", Paste, true),
            B("Pilih semua", () => { selected.UnionWith(shelf); Navigate(6); }),
            B("Salin", () => { if (selected.Count > 0) { Clipboard.SetDataObject(Package(shelf.Where(selected.Contains).ToArray()), true); Tell("Disalin."); } }),
            B("Lepas dari rak", () => { shelf.RemoveAll(selected.Contains); selected.Clear(); Navigate(6); }));
        return Col(header, T("Ctrl + V atau lepas di sini. Klik untuk memilih, lalu seret keluar. Rak kosong saat aplikasi ditutup.", 12, dim),
            shelf.Count < 1 ? Box(Center(Center(Glyph("\uE77F", 32, mint)), T("File, gambar, teks, atau tautan", 15, dim)), 38) : Scroll(items, 179));
    }
    static void Reveal(string path)
    {
        var psi = new ProcessStartInfo(Path.Combine(Environment.SystemDirectory, "..", "explorer.exe")) { UseShellExecute = false };
        psi.Arguments = "/select,\"" + path + "\"";
        Process.Start(psi);
    }
    UIElement SearchPage()
    {
        var results = Col();
        var info = T(root, 12, dim, false, 615);
        var field = Field("", 380, "Nama file atau folder");
        async void Search()
        {
            searchToken?.Cancel();
            if (string.IsNullOrWhiteSpace(field.Text))
                return;
            searchToken?.Dispose();
            var token = (searchToken = new()).Token;
            string query = field.Text.Trim(), dir = root;
            info.Text = "Mencari di " + dir;
            results.Children.Clear();
            try
            {
                var paths = await Task.Run(() => Logic.Search(dir, query, token).Take(60).ToList(), token);
                if (token.IsCancellationRequested)
                    return;
                info.Text = $"{paths.Count} hasil (maks. 60)  ·  {dir}";
                foreach (string path in paths)
                {
                    var item = B(Col(T(Path.GetFileName(path), 14, white, true, 568), T(path, 11, dim, false, 568)), () => { Reveal(path); ClosePanel(); });
                    item.ToolTip = "Tampilkan di File Explorer";
                    Draggable(item, new(Path.GetFileName(path), path, null));
                    results.Children.Add(item);
                }
            }
            catch (OperationCanceledException) { }
            catch (Exception ex) { if (!token.IsCancellationRequested) info.Text = ex.Message; }
        }
        field.KeyDown += (_, e) => { if (e.Key == Key.Enter) Search(); };
        void Folder()
        {
            var d = new OpenFolderDialog { InitialDirectory = root };
            if (Dialog(d))
            {
                root = d.FolderName;
                Navigate(1);
            }
        }
        return Col(Row(field, B("Cari", Search, true, 90), B("Pilih folder", Folder, false, 129)), info, Scroll(results, 180));
    }
    int aiPage;
    UIElement AI()
    {
        var panel = new UniformGrid { Columns = 3, Rows = 2, Height = 197 };
        var select = Row(T("Asisten AI", 20, white, true, 206), T("18 pintasan", 13, dim, false, 174));
        for (int i = 0; i < 3; i++)
        {
            int page = i;
            select.Children.Add(B($"{i * 6 + 1:00}–{i * 6 + 6:00}", () => { aiPage = page; Navigate(2); }, i == aiPage, 76));
        }
        foreach (var (name, file, url) in Catalog.Assistants.Skip(aiPage * 6).Take(6))
        {
            UIElement logo;
            try
            {
                logo = Box(new Image { Source = Picture(Asset(file), 64), Width = 30, Height = 30 }, 8, "#FFF8FAFF");
            }
            catch when (!smoke) { logo = T(name[..1], 28, mint, true); }
            var b = B(Row(logo, T(name, 15, white, true)), () => External(url));
            b.ToolTip = url;
            panel.Children.Add(b);
        }
        return Col(select, panel);
    }
    [DllImport("user32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern bool SystemParametersInfo(uint action, uint param, string value, uint flags);
    UIElement Walls()
    {
        var grid = new UniformGrid { Rows = 2, Columns = 3 };
        var src = Picture(Asset("walls"));
        int i = 0;
        foreach (string name in new[] { "Anime", "Kuliner", "Kucing", "Kota", "Fiksi", "Alam" })
        {
            int idx = i++;
            var crop = new CroppedBitmap(src, new Int32Rect(3 + idx % 2 * 684, 3 + idx / 2 * 384, 677, 377));
            crop.Freeze();
            var cover = new Border
            {
                CornerRadius = new(14),
                Background = new ImageBrush(crop) { Stretch = Stretch.UniformToFill },
                Width = 202,
                Height = 109,
                Child = new Border
                {
                    HorizontalAlignment = HorizontalAlignment.Left,
                    VerticalAlignment = VerticalAlignment.Bottom,
                    CornerRadius = new(8),
                    Margin = new(7),
                    Padding = new(5, 2, 5, 2),
                    Background = Ink("#CE161423"),
                    Child = T(name, 12, white, true)
                }
            };
            var b = B(cover, () =>
            {
                hold++;
                try
                {
                    if (MessageBox.Show(this, "Terapkan wallpaper " + name + "?", "Nusa", MessageBoxButton.YesNo) != MessageBoxResult.Yes)
                        return;
                    string target = Path.Combine(folder, "wall-" + idx + ".bmp");
                    using (var f = File.Create(target))
                    {
                        var enc = new BmpBitmapEncoder();
                        enc.Frames.Add(BitmapFrame.Create(crop));
                        enc.Save(f);
                    }
                    Tell(SystemParametersInfo(20, 0, target, 3) ? "Wallpaper diterapkan." : "Windows menolak perubahan wallpaper.");
                }
                finally { hold--; }
            });
            b.Padding = new(0);
            b.Background = Brushes.Transparent;
            grid.Children.Add(b);
        }
        return grid;
    }
}
