using System.Windows.Threading;
using System.Diagnostics;
namespace Nusa;

// Interactive test against a fresh, private State. Never reads desktop pixels or the OS clipboard.
partial class Island
{
    static IEnumerable<T> Descendants<T>(DependencyObject root) where T : DependencyObject
    {
        for (int i = 0; i < VisualTreeHelper.GetChildrenCount(root); i++)
        {
            var child = VisualTreeHelper.GetChild(root, i);
            if (child is T control)
                yield return control;
            foreach (var item in Descendants<T>(child))
                yield return item;
        }
    }
    async Task RecordTests()
    {
        if (!smoke)
            return;
        Directory.CreateDirectory("frames");
        int frame = 0;
        var checks = new List<string>();
        void Require(bool result, string test)
        {
            if (!result)
                throw new InvalidOperationException(test);
            checks.Add("PASS " + test);
        }
        void Click(ButtonBase b) => b.RaiseEvent(new RoutedEventArgs(ButtonBase.ClickEvent, b));
        void Tab(int n)
        {
            Click((Button)tabs.Children[n]);
            UpdateLayout();
        }
        void ButtonNamed(string name)
        {
            UpdateLayout();
            var b = Descendants<Button>(body).FirstOrDefault(b => b.Content as string == name);
            if (b == null)
                throw new InvalidOperationException($"Button not found: {name}");
            Click(b);
        }
        async Task Frames(int count, string? snapshot = null)
        {
            for (int i = 0; i < count; i++)
            {
                var start = Stopwatch.GetTimestamp();
                UpdateLayout();
                await Dispatcher.Yield(DispatcherPriority.Background);
                var img = new RenderTargetBitmap(680, 336, 96, 96, PixelFormats.Pbgra32);
                img.Render(surface);
                var enc = new PngBitmapEncoder();
                enc.Frames.Add(BitmapFrame.Create(img));
                string path = $"frames/{frame++:0000}.png";
                using (var f = File.Create(path))
                    enc.Save(f);
                if (i == count - 1 && snapshot != null)
                    File.Copy(path, snapshot + ".png", true);
                var spare = 125 - (int)Stopwatch.GetElapsedTime(start).TotalMilliseconds;
                if (spare > 0)
                    await Task.Delay(spare);
            }
        }
        async Task Type(string value)
        {
            UpdateLayout();
            var box = Descendants<TextBox>(body).First();
            box.Focus();
            foreach (char ch in value)
            {
                box.AppendText(ch.ToString());
                box.CaretIndex = box.Text.Length;
                await Frames(1);
            }
        }
        state.Zone = "Singapore Standard Time";
        Tab(3);
        await Frames(8);
        await Type("Uji Nusa Island");
        await Frames(3);
        ButtonNamed("+");
        await Frames(9, "calendar");
        Require(state.Tasks.Count == 1 && state.Tasks[0].Name == "Uji Nusa Island", "Calendar adds task");
        Tab(4);
        await Frames(6);
        var check = Descendants<CheckBox>(body).First();
        check.IsChecked = true;
        Click(check);
        await Frames(9, "tasks");
        Require(state.Tasks[0].Done, "Task completed");
        Tab(5);
        await Type("Cek installer Windows");
        await Frames(8, "notes");
        Save();
        Require(State.Read(config).Notes == "Cek installer Windows", "Saved notes");
        Tab(6);
        await Frames(4);
        var data = new DataObject();
        data.SetText("https://github.com/Muhafaizz/NusaDynamic");
        Accept(data);
        await Frames(4);
        var file = new DataObject();
        file.SetFileDropList(new System.Collections.Specialized.StringCollection { Path.Combine(folder, "sample.txt") });
        Accept(file);
        await Frames(5);
        ButtonNamed("Pilih semua");
        await Frames(9, "shelf");
        Require(selected.Count == 2 && Package(selected.ToArray()).ContainsFileDropList(), "Shelf multi-select and export");
        Tab(2);
        await Frames(10, "ai-1");
        ButtonNamed("07–12");
        await Frames(10, "ai-2");
        ButtonNamed("13–18");
        await Frames(10, "ai-3");
        Require(aiPage == 2 && Descendants<Button>(body).Count(b => b.ToolTip is string u && u.StartsWith("https://")) == 6, "AI page navigation");
        Tab(7);
        await Frames(10);
        Tab(13);
        ButtonNamed("Mulai");
        await Frames(19);
        ButtonNamed("Jeda");
        await Frames(6, "timer");
        Require(!clock.Running && clock.Paused.TotalMinutes > 24, "Countdown pauses");
        Tab(14);
        await Frames(7);
        ButtonNamed("Preferensi Nusa");
        await Frames(6);
        ButtonNamed("Eco  ·  Mati");
        await Frames(5);
        ButtonNamed("Gaming  ·  Mati");
        await Frames(7, "options");
        ButtonNamed("Senja");
        await Frames(9, "sunset");
        ButtonNamed("Angkasa");
        await Frames(8, "sky");
        ButtonNamed("Lumut");
        await Frames(9, "forest");
        Save();
        var saved = State.Read(config);
        Require(saved.Eco && saved.Gaming && saved.Palette == 3, "Theme and modes persist");
        Tab(3);
        await Frames(9, "calendar-green");
        File.WriteAllLines("interactions.txt", checks);
    }
}
