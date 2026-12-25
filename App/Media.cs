using Windows.Media;
using Windows.Media.Control;
using Session = Windows.Media.Control.GlobalSystemMediaTransportControlsSession;
using Manager = Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager;
using RepeatMode = Windows.Media.MediaPlaybackAutoRepeatMode;
namespace Nusa;

partial class Island
{
    Manager? manager;
    string lyricsKey = "";
    List<Cue> cues = [];
    UIElement MediaPage()
    {
        int page = version;
        Session? session = null;
        string track = "";
        bool reading = false;
        var title = T("Menunggu media", 19, white, true, 245);
        var artist = T("Putar media dari aplikasi Windows", 13, dim, false, 245);
        var cover = Box(Center(Glyph("\uE8D6", 31, mint)), 0, "#353154");
        cover.Width = 80;
        cover.Height = 80;
        var seek = SliderFor(481, 0, 1);
        seek.IsEnabled = false;
        var elapsed = T("00:00", 12, dim, false, 60);
        var remain = T("−00:00", 12, dim, false, 62);
        var line = T("Lirik berjalan dari file .lrc milik Anda", 15, white, true, 487);
        var next = T("", 13, dim, false, 487);
        line.TextAlignment = next.TextAlignment = TextAlignment.Center;
        async void Request(Func<Session, Windows.Foundation.IAsyncOperation<bool>> action)
        {
            try
            {
                if (session == null || !await action(session))
                    Tell("Kontrol ini tidak tersedia pada pemutar aktif.");
            }
            catch { Tell("Pemutar tidak merespons."); }
        }
        Button Control(string glyph, string help, Action act)
        {
            var b = B(Glyph(glyph, 18), act, false, 50);
            b.Padding = new(5, 9, 5, 9);
            b.ToolTip = help;
            return b;
        }
        var play = Control("\uE768", "Putar / jeda", () => Request(s => s.TryTogglePlayPauseAsync()));
        var repeat = Control("\uE8EE", "Ulangi satu lagu", () => Request(s => s.TryChangeAutoRepeatModeAsync(
            s.GetPlaybackInfo().AutoRepeatMode == RepeatMode.Track ? RepeatMode.None : RepeatMode.Track)));
        var transport = Row(Control("\uE892", "Sebelumnya", () => Request(s => s.TrySkipPreviousAsync())), play,
            Control("\uE893", "Berikutnya", () => Request(s => s.TrySkipNextAsync())), repeat);
        Commit(seek, v => Request(s => s.TryChangePlaybackPositionAsync(TimeSpan.FromSeconds(v).Ticks)));
        void Import()
        {
            if (track == "")
            {
                Tell("Putar media terlebih dahulu.");
                return;
            }
            var d = new OpenFileDialog { Filter = "Lirik berwaktu|*.lrc" };
            if (!Dialog(d))
                return;
            if (new FileInfo(d.FileName).Length > 512000)
            {
                Tell("Maksimum 512 KB.");
                return;
            }
            cues = Logic.Cues(File.ReadAllText(d.FileName));
            lyricsKey = track;
            Tell(cues.Count > 0 ? "Lirik dipasangkan dengan media ini." : "Tidak ada penanda waktu LRC.");
        }
        async void Refresh()
        {
            if (reading || smoke)
                return;
            reading = true;
            try
            {
                manager ??= await Manager.RequestAsync();
                if (page != version)
                    return;
                session = manager.GetCurrentSession();
                if (session == null)
                {
                    title.Text = "Menunggu media";
                    artist.Text = "Putar media dari aplikasi Windows";
                    track = "";
                    seek.Value = 0;
                    seek.IsEnabled = false;
                    elapsed.Text = "00:00";
                    remain.Text = "−00:00";
                    line.Text = "Belum ada sesi media";
                    next.Text = "";
                    cover.Background = Ink("#353154");
                    cover.Child = Center(Glyph("\uE8D6", 31, mint));
                    transport.IsEnabled = false;
                    return;
                }
                var meta = await session.TryGetMediaPropertiesAsync();
                if (page != version)
                    return;
                string key = session.SourceAppUserModelId + "\n" + meta.Title + "\n" + meta.Artist;
                if (track != key)
                {
                    track = key;
                    title.Text = meta.Title;
                    title.ToolTip = meta.Title;
                    artist.Text = meta.Artist;
                    cover.Background = Ink("#353154");
                    cover.Child = Center(Glyph("\uE8D6", 31, mint));
                    if (meta.Thumbnail != null)
                        try
                        {
                            using var data = await meta.Thumbnail.OpenReadAsync();
                            if (data.Size <= 8_000_000)
                            {
                                using var stream = data.AsStreamForRead();
                                var pic = new BitmapImage();
                                pic.BeginInit();
                                pic.StreamSource = stream;
                                pic.CacheOption = BitmapCacheOption.OnLoad;
                                pic.DecodePixelWidth = 155;
                                pic.EndInit();
                                cover.Background = new ImageBrush(pic) { Stretch = Stretch.UniformToFill };
                                cover.Child = null;
                            }
                        }
                        catch { }
                }
                var info = session.GetPlaybackInfo();
                var tl = session.GetTimelineProperties();
                var playing = info.PlaybackStatus == GlobalSystemMediaTransportControlsSessionPlaybackStatus.Playing;
                transport.IsEnabled = true;
                play.Content = Glyph(playing ? "\uE769" : "\uE768", 18, mint);
                repeat.Background = Ink(info.AutoRepeatMode == RepeatMode.Track ? "#5082E9CB" : glass);
                var total = Math.Max(0, tl.EndTime.TotalSeconds);
                double position = tl.Position.TotalSeconds;
                if (playing && tl.LastUpdatedTime.Year > 2000)
                    position += (DateTimeOffset.UtcNow - tl.LastUpdatedTime).TotalSeconds * (info.PlaybackRate ?? 1);
                position = Math.Clamp(position, 0, total > 0 ? total : TimeSpan.FromDays(7).TotalSeconds);
                seek.IsEnabled = total > 0 && info.Controls.IsPlaybackPositionEnabled;
                if (!seek.IsMouseCaptureWithin)
                {
                    seek.Maximum = Math.Max(total, 1);
                    seek.Value = position;
                }
                elapsed.Text = Logic.Duration(position);
                remain.Text = total > 0 ? "−" + Logic.Duration(total - position) : "LIVE";
                if (lyricsKey == track && cues.Count > 0)
                {
                    int index = cues.FindLastIndex(c => c.Time <= position);
                    line.Text = index >= 0 ? cues[index].Words : "…";
                    next.Text = index + 1 < cues.Count ? cues[index + 1].Words : "";
                }
                else
                {
                    line.Text = "Lirik berjalan dari file .lrc milik Anda";
                    next.Text = "";
                }
            }
            catch { title.Text = "Sesi tidak tersedia"; manager = null; session = null; }
            finally { reading = false; }
        }
        pulse = Refresh;
        Refresh();
        var controls = Col(transport, Volume(140));
        controls.VerticalAlignment = VerticalAlignment.Center;
        return Col(Row(cover, Box(Center(title, artist), 8, "#00FFFFFF"), controls),
            Row(elapsed, seek, remain), Box(Row(Col(line, next), B("Buka LRC", Import)), 10),
            T("Kontrol dan posisi bergantung pada sesi media yang dibagikan pemutar ke Windows.", 12, dim));
    }
}
