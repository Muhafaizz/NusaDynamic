//! Win32 window and dispatch. Only the UI thread touches the window and egui.
#![allow(unsafe_op_in_unsafe_fn)]
use crate::{files, model::*, native::*, ui::*};
use anyhow::{Context, Result, ensure};
use chrono::{Local, Utc};
use egui::{Event, Key, Modifiers, PointerButton, pos2};
use rfd::FileDialog;
use std::{
    fs,
    mem::{size_of, zeroed},
    path::{Path, PathBuf},
    ptr::{null, null_mut},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{Sender, channel},
    },
    thread,
    time::Instant,
};
use windows::Win32::System::Ole::{OleInitialize, OleUninitialize};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    System::{LibraryLoader::GetModuleHandleW, SystemInformation::GetTickCount64, Threading::*},
    UI::{
        HiDpi::*,
        Input::KeyboardAndMouse::*,
        Shell::{DragAcceptFiles, DragFinish, DragQueryFileW},
        WindowsAndMessaging::*,
    },
};

unsafe extern "system" fn wnd(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        WM_CLOSE => {
            PostQuitMessage(0);
            0
        }
        WM_ERASEBKGND => 1,
        _ => DefWindowProcW(hwnd, msg, w, l),
    }
}
unsafe fn screen() -> (i32, i32) {
    (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN))
}
unsafe fn process(hwnd: HWND) -> Option<String> {
    let mut li = LASTINPUTINFO {
        cbSize: size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    if GetLastInputInfo(&mut li) == 0 || (GetTickCount64() as u32).wrapping_sub(li.dwTime) > 60000 {
        return None;
    }
    let mut pid = 0;
    GetWindowThreadProcessId(hwnd, &mut pid);
    if pid == GetCurrentProcessId() || pid == 0 {
        return None;
    }
    let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
    if h.is_null() {
        return None;
    }
    let mut buf = [0u16; 1024];
    let mut len = 1024;
    let ok = QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut len);
    CloseHandle(h);
    if ok == 0 {
        return None;
    }
    let s = String::from_utf16_lossy(&buf[..len as usize]);
    let name = Path::new(&s).file_stem()?.to_string_lossy().to_string();
    if matches!(
        name.to_ascii_lowercase().as_str(),
        "lockapp" | "logonui" | "screensaver"
    ) {
        None
    } else {
        Some(name)
    }
}
unsafe fn full(hwnd: HWND) -> bool {
    let win = GetForegroundWindow();
    if win.is_null() || win == hwnd || win == GetShellWindow() {
        return false;
    }
    let mut class = [0; 64];
    let len = GetClassNameW(win, class.as_mut_ptr(), 64);
    if matches!(
        String::from_utf16_lossy(&class[..len as usize]).as_str(),
        "WorkerW" | "Progman" | "Shell_TrayWnd"
    ) {
        return false;
    }
    let mut r: RECT = zeroed();
    let (w, h) = screen();
    GetWindowRect(win, &mut r) != 0 && covers([r.left, r.top, r.right, r.bottom], w, h)
}
unsafe fn paint(hwnd: HWND, a: &App, open: bool) -> Result<()> {
    let scale = a.scale;
    let (sw, _) = screen();
    let (w, h) = if open { (680., 340.) } else { (94., 12.) };
    let size = SIZE {
        cx: (w * scale).round() as i32,
        cy: (h * scale).round() as i32,
    };
    let pos = POINT {
        x: (sw - size.cx) / 2,
        y: 0,
    };
    let mut bmi: BITMAPINFO = zeroed();
    bmi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
    bmi.bmiHeader.biWidth = size.cx;
    bmi.bmiHeader.biHeight = -size.cy;
    bmi.bmiHeader.biPlanes = 1;
    bmi.bmiHeader.biBitCount = 32;
    let dc = CreateCompatibleDC(null_mut());
    ensure!(!dc.is_null(), "GDI DC");
    let mut buffer = null_mut();
    let bmp = CreateDIBSection(dc, &bmi, DIB_RGB_COLORS, &mut buffer, null_mut(), 0);
    if bmp.is_null() {
        DeleteDC(dc);
        anyhow::bail!("GDI bitmap")
    }
    let old = SelectObject(dc, bmp);
    let dest =
        std::slice::from_raw_parts_mut(buffer.cast::<[u8; 4]>(), (size.cx * size.cy) as usize);
    if open {
        for (p, &[r, g, b, alpha]) in dest.iter_mut().zip(&a.pixels) {
            *p = [b, g, r, alpha]
        }
    } else {
        for (i, p) in dest.iter_mut().enumerate() {
            let x = (i as i32 % size.cx) as f32 / scale;
            let y = (i as i32 / size.cx) as f32 / scale;
            let d = ((x - x.clamp(6., 88.)).powi(2) + (y - 4.).powi(2)).sqrt();
            *p = if (30.0..64.).contains(&x) && (4.0..7.).contains(&y) {
                [212, 208, 202, 255]
            } else if d <= 6. {
                [28, 21, 19, 250]
            } else {
                [0; 4]
            }
        }
    }
    let blend = BLENDFUNCTION {
        BlendOp: 0,
        BlendFlags: 0,
        SourceConstantAlpha: (a.state.alpha as u16 * 255 / 100) as u8,
        AlphaFormat: 1,
    };
    let ok = UpdateLayeredWindow(
        hwnd,
        null_mut(),
        &pos,
        &size,
        dc,
        &POINT { x: 0, y: 0 },
        0,
        &blend,
        ULW_ALPHA,
    );
    SelectObject(dc, old);
    DeleteObject(bmp);
    DeleteDC(dc);
    ensure!(ok != 0, "UpdateLayeredWindow gagal");
    ShowWindow(hwnd, SW_SHOWNOACTIVATE);
    Ok(())
}
unsafe fn mods() -> Modifiers {
    let ctrl = GetKeyState(VK_CONTROL as i32) < 0;
    Modifiers {
        ctrl,
        command: ctrl,
        shift: GetKeyState(VK_SHIFT as i32) < 0,
        alt: GetKeyState(VK_MENU as i32) < 0,
        ..Default::default()
    }
}
unsafe fn pointer(hwnd: HWND, scale: f32) -> egui::Pos2 {
    let mut p: POINT = zeroed();
    GetCursorPos(&mut p);
    ScreenToClient(hwnd, &mut p);
    pos2(p.x as f32 / scale, p.y as f32 / scale)
}
fn key(n: u16) -> Option<Key> {
    Some(match n {
        VK_BACK => Key::Backspace,
        VK_DELETE => Key::Delete,
        VK_LEFT => Key::ArrowLeft,
        VK_RIGHT => Key::ArrowRight,
        VK_UP => Key::ArrowUp,
        VK_DOWN => Key::ArrowDown,
        VK_HOME => Key::Home,
        VK_END => Key::End,
        VK_RETURN => Key::Enter,
        VK_TAB => Key::Tab,
        VK_A => Key::A,
        VK_Z => Key::Z,
        VK_Y => Key::Y,
        _ => return None,
    })
}
enum Update {
    Text(String),
    Weather(Vec<String>),
    Stats([String; 6]),
    Player(Track),
    Light(u8),
    Version(Option<Offer>),
    Ready(PathBuf),
    Files(Vec<PathBuf>, Arc<AtomicBool>),
}
type Bus = Sender<(&'static str, Result<Update>)>;
fn job(tx: &Bus, name: &'static str, task: impl FnOnce() -> Result<Update> + Send + 'static) {
    let tx = tx.clone();
    thread::spawn(move || {
        let _ = tx.send((name, task()));
    });
}
fn action(
    a: &mut App,
    cmd: Action,
    tx: &Bus,
    dir: &Path,
    stop: &mut Arc<AtomicBool>,
) -> Result<()> {
    let temp = dir.join("Rak");
    let dialog = FileDialog::new;
    match cmd {
        Action::Open(url) => open(url)?,
        Action::Quit => unsafe { PostQuitMessage(0) },
        Action::Pick => {
            if let Some(list) = dialog().pick_files() {
                a.accept(list.into_iter().map(Item::File).collect())
            }
        }
        Action::Root => {
            if let Some(p) = dialog().pick_folder() {
                a.root = p;
                a.results.clear()
            }
        }
        Action::Search => {
            ensure!(!a.query.trim().is_empty(), "Ketik kata kunci");
            stop.store(true, Ordering::Relaxed);
            *stop = Arc::new(AtomicBool::new(false));
            let flag = stop.clone();
            let root = a.root.clone();
            let q = a.query.clone();
            a.status = "Mencari…".into();
            a.page = 0;
            job(tx, "search", move || {
                Ok(Update::Files(files::search(root, &q, flag.clone()), flag))
            })
        }
        Action::Reveal(p) => {
            std::process::Command::new("explorer.exe")
                .arg(format!("/select,{}", p.display()))
                .spawn()?;
        }
        Action::Copy(list) => {
            export(list, false, &temp)?;
            a.status = "Disalin".into()
        }
        Action::Drag(list) => {
            unsafe {
                ReleaseCapture();
            }
            export(list, true, &temp)?
        }
        Action::Paste => a.accept(paste(&temp)?),
        Action::Source => {
            if let Some(p) = dialog()
                .add_filter(
                    "Dokumen atau gambar",
                    &[
                        "txt", "md", "csv", "tsv", "docx", "xlsx", "png", "jpg", "jpeg", "bmp",
                        "gif", "tif", "tiff",
                    ],
                )
                .pick_file()
            {
                a.source = p
            }
        }
        Action::Save(f) => {
            let input = a.source.clone();
            if let Some(out) = dialog()
                .add_filter(f, &[f])
                .set_file_name(format!("Nusa.{f}"))
                .save_file()
            {
                ensure!(
                    out.extension().is_some_and(|s| s.eq_ignore_ascii_case(f)),
                    "Ekstensi tujuan tidak cocok"
                );
                a.status = "Mengonversi…".into();
                job(tx, "convert", move || {
                    use std::io::Write;
                    let bytes = files::convert(&input, f)?;
                    fs::File::create_new(out)
                        .context("Pilih nama file baru")?
                        .write_all(&bytes)?;
                    Ok(Update::Text("Konversi selesai".into()))
                })
            }
        }
        Action::Wall(k) => {
            let d = dir.to_owned();
            job(tx, "wall", move || {
                wall(&d, k)?;
                Ok(Update::Text("Wallpaper diterapkan".into()))
            })
        }
        Action::Brightness(n) => job(tx, "light", move || Ok(Update::Light(brightness(Some(n))?))),
        Action::Volume(n) => a.volume = audio(Some(n))?,
        Action::Media(c, v) => job(tx, "control", move || {
            let _com = wmi::COMLibrary::new()?;
            Ok(Update::Player(media(c, v)?))
        }),
        Action::Lyrics => {
            if let Some(p) = dialog().add_filter("LRC", &["lrc"]).pick_file() {
                ensure!(fs::metadata(&p)?.len() < 1000000, "LRC terlalu besar");
                a.lrc = lyrics(&fs::read_to_string(p)?);
                a.status = format!("{} baris bertanda waktu", a.lrc.len())
            }
        }
        Action::Weather => {
            let city = a.state.city.clone();
            ensure!(city.trim().chars().count() >= 2, "Masukkan kota");
            a.forecast.clear();
            a.status = "Memuat cuaca…".into();
            job(tx, "weather", move || Ok(Update::Weather(forecast(&city)?)))
        }
        Action::Startup => a.startup = startup(Some(!a.startup))?,
        Action::Check => {
            a.state.last_check = Utc::now().timestamp();
            a.dirty = true;
            job(tx, "check", || Ok(Update::Version(updates()?)))
        }
        Action::Install(o) => {
            let d = dir.to_owned();
            a.status = "Mengunduh dan memeriksa SHA-256…".into();
            job(tx, "installer", move || Ok(Update::Ready(download(o, &d)?)))
        }
        Action::Shot(_) => unreachable!(),
    }
    Ok(())
}
pub fn run(test: bool) -> Result<()> {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let mutex = CreateMutexW(
            null(),
            0,
            wide(if test {
                "Local\\NusaQA"
            } else {
                "Local\\NusaIslandRust"
            })
            .as_ptr(),
        );
        if GetLastError() == ERROR_ALREADY_EXISTS {
            return Ok(());
        }
        OleInitialize(None)?;
        let dir = if test {
            std::env::temp_dir().join("NusaHostCheck")
        } else {
            PathBuf::from(std::env::var_os("LOCALAPPDATA").context("LOCALAPPDATA")?)
                .join("NusaIsland")
        };
        fs::create_dir_all(dir.join("Rak"))?;
        let mut a =
            App::new(State::load(&dir).context(
                "Data tidak terbaca. Periksa berkas JSON di %LOCALAPPDATA%\\NusaIsland.",
            )?);
        let instance = GetModuleHandleW(null());
        let class = wide("NusaIslandRust");
        let wc = WNDCLASSW {
            lpfnWndProc: Some(wnd),
            hInstance: instance,
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            lpszClassName: class.as_ptr(),
            ..zeroed()
        };
        ensure!(RegisterClassW(&wc) != 0, "Kelas jendela gagal");
        let hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            class.as_ptr(),
            wide("Nusa Island").as_ptr(),
            WS_POPUP,
            0,
            0,
            94,
            12,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        ensure!(!hwnd.is_null(), "Gagal membuat jendela");
        DragAcceptFiles(hwnd, 1);
        let scale = |zoom: u8| {
            let (w, h) = screen();
            (GetDpiForSystem() as f32 / 96. * zoom as f32 / 100.)
                .min(w as f32 / 680.)
                .min(h as f32 / 340.)
                .clamp(0.5, 3.)
        };
        a.scale = scale(a.state.zoom);
        paint(hwnd, &a, false)?;
        if test {
            a.frame(vec![], Modifiers::NONE);
            paint(hwnd, &a, true)?;
            ensure!(IsWindowVisible(hwnd) != 0);
            paint(hwnd, &a, false)?;
            DestroyWindow(hwnd);
            OleUninitialize();
            CloseHandle(mutex);
            return Ok(());
        }
        a.startup = startup(None).unwrap_or_default();
        let start = Instant::now();
        let (tx, rx) = channel();
        let mut stop = Arc::new(AtomicBool::new(false));
        let (mut expanded, mut hidden, mut pressed) = (false, false, false);
        let (
            mut last,
            mut outside,
            mut sample,
            mut saved,
            mut sensors_at,
            mut media_at,
            mut light_at,
        ) = (
            0i64,
            None::<i64>,
            0i64,
            0i64,
            -10000i64,
            -10000i64,
            -10000i64,
        );
        let (mut measuring, mut playing, mut lighting) = (false, false, false);
        let mut previous = GetForegroundWindow();
        let mut msg: MSG = zeroed();
        let mut surrogate = 0u16;
        let mut date = a.state.now().date();
        let mut zoom = a.state.zoom;
        SetTimer(hwnd, 1, 1000, None);
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
            if msg.hwnd != hwnd {
                continue;
            }
            let now = start.elapsed().as_millis() as i64;
            a.clock = now;
            let m = mods();
            let pos = pointer(hwnd, a.scale);
            let mut events = vec![];
            let mut draw = false;
            let mut collapse = false;
            match msg.message {
                WM_TIMER => {
                    if now - sample >= a.state.sample_period() as i64 * 1000 {
                        if let Some(name) = process(GetForegroundWindow()) {
                            a.state.sample(
                                &name,
                                Local::now().naive_local(),
                                (now - sample + 500) / 1000,
                            );
                            a.dirty = true
                        }
                        sample = now;
                    }
                    if a.dirty && now - saved >= 1000 {
                        match a.state.write(&dir) {
                            Ok(()) => a.dirty = false,
                            Err(e) => a.status = e.to_string(),
                        }
                        saved = now
                    }
                    if a.state.auto_update && Utc::now().timestamp() - a.state.last_check >= 86400 {
                        a.actions.push(Action::Check)
                    }
                    let hide = a.state.gaming && full(hwnd);
                    if hide != hidden {
                        hidden = hide;
                        if hidden {
                            ShowWindow(hwnd, SW_HIDE);
                            collapse = true
                        } else {
                            paint(hwnd, &a, false)?
                        }
                    }
                    if a.timer.end.is_some() && a.timer.left(now) == 0 {
                        a.timer = Timer::default();
                        a.status = "Waktu habis".into();
                        if !hidden {
                            thread::spawn(|| alert("Waktu habis."));
                        }
                    }
                    if expanded {
                        if !pressed && !(0.0..680.).contains(&pos.x)
                            || !pressed && !(0.0..340.).contains(&pos.y)
                        {
                            collapse = now - *outside.get_or_insert(now) > 500
                        } else {
                            outside = None
                        }
                        if now - last >= 1000 {
                            let today = a.state.now().date();
                            if today != date && date == a.day {
                                a.day = today;
                                a.month = chrono::Datelike::with_day(&today, 1).unwrap()
                            }
                            date = today;
                            draw = matches!(a.tab, 0 | 3 | 5 | 11 | 13)
                                || a.ctx.wants_keyboard_input();
                            last = now;
                            if matches!(a.tab, 0 | 14) {
                                if let Ok(v) = audio(None) {
                                    draw |= a.volume != v;
                                    a.volume = v
                                }
                            }
                        }
                        if a.tab == 10
                            && !measuring
                            && now - sensors_at >= a.state.sensor_period() as i64 * 1000
                        {
                            measuring = true;
                            sensors_at = now;
                            job(&tx, "sensors", || Ok(Update::Stats(sensors()?)))
                        }
                        if a.tab == 14 && !lighting && now - light_at >= 5000 {
                            lighting = true;
                            light_at = now;
                            job(&tx, "monitor", || Ok(Update::Light(brightness(None)?)))
                        }
                        if a.tab == 0 && !playing && now - media_at >= 1000 {
                            playing = true;
                            media_at = now;
                            job(&tx, "player", || {
                                let _com = wmi::COMLibrary::new()?;
                                Ok(Update::Player(media("", 0.).unwrap_or_default()))
                            })
                        }
                    }
                }
                WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_LBUTTONUP if !hidden => {
                    if !expanded {
                        expanded = true;
                        previous = GetForegroundWindow();
                        outside = None;
                        SetTimer(hwnd, 1, 160, None);
                        a.scale = scale(a.state.zoom);
                        a.frame(vec![], m);
                        paint(hwnd, &a, true)?;
                        draw = true
                    } else {
                        events.push(Event::PointerMoved(pos));
                        if msg.message != WM_MOUSEMOVE {
                            pressed = msg.message == WM_LBUTTONDOWN;
                            if pressed {
                                SetCapture(hwnd);
                                SetForegroundWindow(hwnd);
                                SetFocus(hwnd);
                            } else {
                                ReleaseCapture();
                            }
                            events.push(Event::PointerButton {
                                pos,
                                button: PointerButton::Primary,
                                pressed,
                                modifiers: m,
                            })
                        }
                    }
                }
                WM_MOUSEWHEEL => events.push(Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(0., (msg.wParam >> 16) as i16 as f32 / 3.),
                    modifiers: m,
                }),
                WM_DROPFILES => {
                    let drop = msg.wParam as *mut _;
                    let mut items = vec![];
                    for i in 0..DragQueryFileW(drop, u32::MAX, null_mut(), 0) {
                        let n = DragQueryFileW(drop, i, null_mut(), 0);
                        let mut v = vec![0; n as usize + 1];
                        DragQueryFileW(drop, i, v.as_mut_ptr(), n + 1);
                        items.push(Item::File(PathBuf::from(String::from_utf16_lossy(
                            &v[..n as usize],
                        ))))
                    }
                    DragFinish(drop);
                    a.accept(items);
                    expanded = true;
                    SetTimer(hwnd, 1, 160, None);
                    draw = true
                }
                WM_CHAR if !m.ctrl => {
                    let ch = msg.wParam as u16;
                    if (0xd800..=0xdbff).contains(&ch) {
                        surrogate = ch;
                    } else if ch >= 32 {
                        let s = if surrogate != 0 {
                            String::from_utf16_lossy(&[std::mem::take(&mut surrogate), ch])
                        } else {
                            String::from_utf16_lossy(&[ch])
                        };
                        events.push(Event::Text(s))
                    }
                }
                WM_KEYDOWN | WM_KEYUP => {
                    let down = msg.message == WM_KEYDOWN;
                    match msg.wParam as u16 {
                        VK_ESCAPE => collapse = true,
                        VK_C if m.ctrl && down => events.push(Event::Copy),
                        VK_X if m.ctrl && down => events.push(Event::Cut),
                        VK_V if m.ctrl && down => {
                            if a.tab == 6 || !a.ctx.wants_keyboard_input() {
                                a.actions.push(Action::Paste)
                            } else if let Ok(t) =
                                arboard::Clipboard::new().and_then(|mut c| c.get_text())
                            {
                                events.push(Event::Paste(t))
                            }
                        }
                        k => {
                            if let Some(key) = key(k) {
                                events.push(Event::Key {
                                    key,
                                    physical_key: None,
                                    pressed: down,
                                    repeat: false,
                                    modifiers: m,
                                })
                            }
                        }
                    }
                }
                WM_DISPLAYCHANGE | WM_DPICHANGED => {
                    a.scale = scale(a.state.zoom);
                    if !expanded && !hidden {
                        paint(hwnd, &a, false)?
                    }
                    draw = true
                }
                WM_ENDSESSION => {
                    if a.dirty {
                        let _ = a.state.write(&dir);
                    }
                    break;
                }
                _ => continue,
            }
            while let Ok((name, reply)) = rx.try_recv() {
                match name {
                    "sensors" => measuring = false,
                    "player" => playing = false,
                    "monitor" => lighting = false,
                    _ => (),
                }
                draw = true;
                match reply {
                    Ok(Update::Text(t)) => a.status = t,
                    Ok(Update::Stats(s)) => a.stats = s,
                    Ok(Update::Player(t)) => {
                        if a.track.title != t.title || a.track.artist != t.artist {
                            a.lrc.clear()
                        }
                        a.track = t
                    }
                    Ok(Update::Light(n)) => a.brightness = Some(n),
                    Ok(Update::Files(v, f)) => {
                        if !f.load(Ordering::Relaxed) {
                            a.status = format!("{} hasil  •  Maksimal 60", v.len());
                            a.results = v
                        }
                    }
                    Ok(Update::Version(o)) => {
                        a.status = if o.is_some() {
                            "Versi baru tersedia".into()
                        } else {
                            "Tidak ada rilis lebih baru yang terverifikasi".into()
                        };
                        a.offer = o
                    }
                    Ok(Update::Ready(p)) => match open(p) {
                        Ok(()) => PostQuitMessage(0),
                        Err(e) => a.status = e.to_string(),
                    },
                    Ok(Update::Weather(w)) => {
                        a.status.clear();
                        a.forecast = w
                    }
                    Err(_) if name == "monitor" => a.brightness = None,
                    Err(e) => a.status = e.to_string(),
                }
            }
            if collapse && expanded {
                expanded = false;
                pressed = false;
                outside = None;
                ReleaseCapture();
                a.frame(vec![Event::PointerGone], m);
                SetTimer(hwnd, 1, 1000, None);
                if !hidden {
                    paint(hwnd, &a, false)?
                }
            }
            if expanded && (draw || !events.is_empty()) {
                let redraw = events.iter().any(|e| !matches!(e, Event::PointerMoved(_)));
                a.frame(events, m);
                if let Some(t) = a.copied.take() {
                    let _ = arboard::Clipboard::new().and_then(|mut c| c.set_text(t));
                }
                if !pressed && zoom != a.state.zoom {
                    zoom = a.state.zoom;
                    a.scale = scale(zoom);
                }
                if redraw {
                    a.frame(vec![], m)
                }
                paint(hwnd, &a, true)?;
            }
            for cmd in std::mem::take(&mut a.actions) {
                if let Action::Shot(k) = cmd {
                    expanded = false;
                    ShowWindow(hwnd, SW_HIDE);
                    SetForegroundWindow(previous);
                    thread::sleep(std::time::Duration::from_millis(180));
                    capture(k);
                    paint(hwnd, &a, false)?;
                    SetTimer(hwnd, 1, 1000, None);
                    continue;
                }
                let dragging = matches!(cmd, Action::Drag(_));
                if let Err(e) = action(&mut a, cmd, &tx, &dir, &mut stop) {
                    a.status = e.to_string()
                }
                if dragging {
                    pressed = false;
                    a.frame(
                        vec![
                            Event::PointerButton {
                                pos,
                                button: PointerButton::Primary,
                                pressed: false,
                                modifiers: m,
                            },
                            Event::PointerGone,
                        ],
                        m,
                    );
                }
                if expanded {
                    a.frame(vec![], m);
                    paint(hwnd, &a, true)?
                }
            }
        }
        if a.dirty {
            a.state.write(&dir)?
        }
        DestroyWindow(hwnd);
        OleUninitialize();
        CloseHandle(mutex);
        Ok(())
    }
}
