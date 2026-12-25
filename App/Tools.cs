using PdfSharp.Drawing;
using PdfSharp.Pdf;
using System.Runtime.InteropServices;
using System.Text;
namespace Nusa;

partial class Island
{
    [DllImport("user32.dll")] static extern void keybd_event(byte key, byte scan, uint flags, nuint extra);
    async void Snip(char letter, bool game = false)
    {
        ClosePanel();
        ignoreUntil = DateTime.Now.AddSeconds(2);
        await Task.Delay(330);
        byte[] keys = [0x5b, game ? (byte)0x12 : (byte)0x10, (byte)letter];
        foreach (var k in keys)
            keybd_event(k, 0, 0, 0);
        foreach (var k in keys.Reverse())
            keybd_event(k, 0, 2, 0);
    }
    UIElement Capture()
    {
        Button Choice(string code, string name, string tip, Action click) => B(Center(Center(Glyph(code, 30, mint)), Center(T(name, 16, white, true)), Center(T(tip, 12, dim))), click, false, 206);
        var choices = Row(Choice("\uE722", "Cuplikan layar", "Win + Shift + S", () => Snip('S')),
            Choice("\uE714", "Rekam area", "Win + Shift + R", () => Snip('R')),
            Choice("\uE768", "Rekam aplikasi", "Win + Alt + R", () => Snip('R', true)));
        choices.Height = 128;
        return Col(T("Tangkap layar", 21, white, true), choices,
            T("Rekam area memerlukan Snipping Tool terbaru di Windows 11.", 13, dim),
            T("Untuk Game Bar, aktifkan jendela target lalu arahkan kursor ke Nusa.", 13, dim),
            T("Tekan Win + Alt + R lagi untuk berhenti. Game Bar tidak merekam desktop.", 13, dim));
    }
    string? source;
    UIElement ConvertPage()
    {
        var picks = new WrapPanel();
        void Choose()
        {
            var dlg = new OpenFileDialog { Filter = "Gambar dan dokumen|*.png;*.bmp;*.jpg;*.jpeg;*.tiff;*.tif;*.gif;*.txt;*.csv;*.tsv;*.md;*.docx;*.xlsx" };
            if (Dialog(dlg))
            {
                source = dlg.FileName;
                Navigate(9);
            }
        }
        var formats = Logic.Formats(Path.GetExtension(source ?? ""));
        foreach (string format in formats.Where(x => "." + x != Path.GetExtension(source!).ToLowerInvariant()))
        {
            var b = B(format.ToUpperInvariant(), () => ConvertTo(format), true, 88);
            picks.Children.Add(b);
        }
        return Col(T("Konversi lokal", 20, white, true),
            Box(Row(B("Pilih file", Choose), T(source == null ? "Atau seret file ke panel ini" : Path.GetFileName(source), 15, white, true, 445))),
            T(source == null ? "Gambar, TXT, CSV, TSV, MD, DOCX, XLSX" : formats.Length == 0 ? "Format masukan belum didukung." : "Simpan salinan sebagai", 14, dim),
            picks, T("Dokumen diproses sebagai teks atau nilai di sheet1. Tata letak dan rumus tidak ikut.", 13, dim),
            T("SVG dari gambar menyematkan PNG. GIF dan TIFF hanya memakai bingkai pertama.", 13, dim));
    }
    async void ConvertTo(string format)
    {
        var path = source!;
        var save = new SaveFileDialog { FileName = Path.GetFileNameWithoutExtension(path) + "-Nusa." + format, DefaultExt = "." + format, Filter = $"{format.ToUpperInvariant()}|*.{format}", OverwritePrompt = true };
        if (!Dialog(save))
            return;
        var dest = save.FileName;
        if (path.Equals(dest, StringComparison.OrdinalIgnoreCase) || !Path.GetExtension(dest).Equals("." + format, StringComparison.OrdinalIgnoreCase))
        {
            Tell("Pilih nama dan ekstensi tujuan yang sesuai.");
            return;
        }
        string tmp = dest + "." + Guid.NewGuid() + ".tmp";
        hold++;
        body.IsEnabled = false;
        try
        {
            Tell("Mengonversi…", 40);
            await Task.Run(() => { using var output = File.Create(tmp); Encode(path, format, output); });
            File.Move(tmp, dest, true);
            Tell("Tersimpan  ·  " + Path.GetFileName(dest));
        }
        catch (Exception e) { Tell("Konversi gagal. " + e.Message); }
        finally { body.IsEnabled = true; hold--; try { File.Delete(tmp); } catch { } }
    }
    static void Encode(string path, string format, Stream output)
    {
        if (Logic.Formats(Path.GetExtension(path)).Contains("docx"))
        {
            var rows = Documents.Read(path);
            if (format != "pdf")
            {
                Documents.Export(rows, format, output);
                return;
            }
            using var pdf = new PdfDocument();
            var font = new XFont("Segoe UI", 11);
            XGraphics? g = null;
            double y = 900;
            void Print(string line)
            {
                if (y > 790)
                {
                    g?.Dispose();
                    var page = pdf.AddPage();
                    page.Size = PdfSharp.PageSize.A4;
                    g = XGraphics.FromPdfPage(page);
                    y = 52;
                }
                g!.DrawString(line, font, XBrushes.Black, new XPoint(42, y));
                y += 16;
            }
            foreach (var row in rows)
            foreach (var raw in string.Join("    ", row).Replace("\r", "").Split('\n'))
            {
                var line = raw;
                while (line.Length > 0)
                {
                    int len = Math.Min(110, line.Length);
                    while (len > 1 && g != null && g.MeasureString(line[..len], font).Width > 507)
                        len--;
                    if (g == null)
                    {
                        var first = pdf.AddPage();
                        first.Size = PdfSharp.PageSize.A4;
                        g = XGraphics.FromPdfPage(first);
                        y = 52;
                        continue;
                    }
                    if (len < line.Length && char.IsHighSurrogate(line[len - 1]))
                        len = len == 1 ? 2 : len - 1;
                    Print(line[..len]);
                    line = line[len..];
                }
                if (raw.Length == 0)
                    Print("");
            }
            g?.Dispose();
            pdf.Save(output, false);
            return;
        }
        if (new FileInfo(path).Length > 40_000_000)
            throw new IOException("Gambar melebihi 40 MB.");
        using var input = File.OpenRead(path);
        var pic = BitmapFrame.Create(input, BitmapCreateOptions.IgnoreColorProfile, BitmapCacheOption.OnDemand);
        if ((long)pic.PixelWidth * pic.PixelHeight > 24000000)
            throw new IOException("Batas gambar 24 megapiksel.");
        BitmapEncoder enc = format switch
        {
            "jpg" => new JpegBitmapEncoder { QualityLevel = 94 },
            "bmp" => new BmpBitmapEncoder(),
            _ => new PngBitmapEncoder()
        };
        enc.Frames.Add(BitmapFrame.Create(pic));
        if (format is "jpg" or "bmp" or "png")
        {
            enc.Save(output);
            return;
        }
        using var png = new MemoryStream();
        enc.Save(png);
        png.Position = 0;
        if (format == "svg")
        {
            using var w = new StreamWriter(output, Encoding.UTF8, leaveOpen: true);
            var size = $"width='{pic.PixelWidth}' height='{pic.PixelHeight}'";
            w.Write($"<svg xmlns='http://www.w3.org/2000/svg' xmlns:xlink='http://www.w3.org/1999/xlink' {size}><image {size} xlink:href='data:image/png;base64,{Convert.ToBase64String(png.ToArray())}'/></svg>");
            return;
        }
        using var doc = new PdfDocument();
        var page2 = doc.AddPage();
        page2.Size = PdfSharp.PageSize.A4;
        if (pic.PixelWidth > pic.PixelHeight)
            page2.Orientation = PdfSharp.PageOrientation.Landscape;
        using (var image = XImage.FromStream(png))
        using (var draw = XGraphics.FromPdfPage(page2))
        {
            double width = page2.Width.Point, height = page2.Height.Point;
            double scale = Math.Min(width / pic.PixelWidth, height / pic.PixelHeight);
            double w = pic.PixelWidth * scale, h = pic.PixelHeight * scale;
            draw.DrawImage(image, (width - w) / 2, (height - h) / 2, w, h);
        }
        doc.Save(output, false);
    }
}
