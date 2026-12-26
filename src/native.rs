//! Windows services. Blocking calls run outside the window loop.
use crate::{model::*, ui::assets};
use anyhow::{Context, Result, ensure};
use serde_json::Value;
use std::{
    collections::HashMap,
    ffi::{OsStr, c_void},
    fs,
    os::windows::ffi::OsStrExt,
    path::{Path, PathBuf},
    ptr::{null, null_mut},
};
use windows::{
    Media::{Control::*, MediaPlaybackAutoRepeatMode as Mode},
    Win32::{
        Foundation::{
            BOOL, DRAGDROP_S_CANCEL, DRAGDROP_S_DROP, DRAGDROP_S_USEDEFAULTCURSORS, S_OK,
        },
        Media::Audio::*,
        System::{Com::*, Ole::*, SystemServices::*},
        UI::Shell::*,
    },
    core::{HRESULT, HSTRING, implement},
};
use windows_sys::Win32::{
    Networking::WinHttp::*,
    UI::{Input::KeyboardAndMouse::*, Shell::ShellExecuteW, WindowsAndMessaging::*},
};
use wmi::{COMLibrary, Variant, WMIConnection};
pub fn wide(s: impl AsRef<OsStr>) -> Vec<u16> {
    s.as_ref().encode_wide().chain([0]).collect()
}
pub fn alert(text: &str) {
    unsafe {
        MessageBoxW(
            null_mut(),
            wide(text).as_ptr(),
            wide("Nusa Island").as_ptr(),
            MB_OK,
        );
    }
}
pub fn open(s: impl AsRef<OsStr>) -> Result<()> {
    unsafe {
        ensure!(
            ShellExecuteW(
                null_mut(),
                null(),
                wide(s).as_ptr(),
                null(),
                null(),
                SW_SHOWNORMAL
            ) as usize
                > 32,
            "Windows tidak dapat membuka tujuan"
        );
    }
    Ok(())
}
pub fn capture(k: u8) {
    unsafe {
        let keys = [
            VK_LWIN,
            if k == 2 { VK_MENU } else { VK_SHIFT },
            if k == 0 { VK_S } else { VK_R },
        ];
        for &key in &keys {
            keybd_event(key as u8, 0, 0, 0)
        }
        for &key in keys.iter().rev() {
            keybd_event(key as u8, 0, KEYEVENTF_KEYUP, 0)
        }
    }
}
pub fn startup(set: Option<bool>) -> Result<bool> {
    use winreg::{RegKey, enums::HKEY_CURRENT_USER};
    let (key, _) = RegKey::predef(HKEY_CURRENT_USER)
        .create_subkey(r"Software\Microsoft\Windows\CurrentVersion\Run")?;
    let name = "NusaIsland";
    if let Some(enable) = set {
        if enable {
            key.set_value(name, &format!("\"{}\"", std::env::current_exe()?.display()))?
        } else {
            key.delete_value(name)?
        }
    }
    Ok(key.get_value::<String, _>(name).is_ok())
}
pub fn wall(dir: &Path, k: usize) -> Result<()> {
    let out = dir.join(format!("{}.bmp", WALLS[k]));
    let image = image::open(assets().join("walls.png"))?;
    image
        .crop_imm(3 + k as u32 % 2 * 684, 3 + k as u32 / 2 * 384, 677, 377)
        .to_rgb8()
        .save(&out)?;
    unsafe {
        ensure!(
            SystemParametersInfoW(
                SPI_SETDESKWALLPAPER,
                0,
                wide(out).as_mut_ptr().cast(),
                SPIF_UPDATEINIFILE | SPIF_SENDCHANGE
            ) != 0,
            "Gagal mengganti latar"
        )
    }
    Ok(())
}
pub fn audio(set: Option<u8>) -> Result<u8> {
    unsafe {
        let dev: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let volume: Endpoints::IAudioEndpointVolume = dev
            .GetDefaultAudioEndpoint(eRender, eMultimedia)?
            .Activate(CLSCTX_ALL, None)?;
        if let Some(n) = set {
            volume.SetMasterVolumeLevelScalar(n as f32 / 100., null())?;
            volume.SetMute(n == 0, null())?;
        }
        Ok(if volume.GetMute()?.as_bool() {
            0
        } else {
            (volume.GetMasterVolumeLevelScalar()? * 100.).round() as u8
        })
    }
}
pub fn media(cmd: &str, val: f64) -> Result<Track> {
    let mgr = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()?.get()?;
    let s = mgr.GetCurrentSession()?;
    let repeat = || s.GetPlaybackInfo()?.AutoRepeatMode()?.Value();
    let ok = match cmd {
        "toggle" => s.TryTogglePlayPauseAsync()?.get()?,
        "prev" => s.TrySkipPreviousAsync()?.get()?,
        "next" => s.TrySkipNextAsync()?.get()?,
        "loop" => s
            .TryChangeAutoRepeatModeAsync(if repeat().ok() == Some(Mode::Track) {
                Mode::None
            } else {
                Mode::Track
            })?
            .get()?,
        "seek" => s
            .TryChangePlaybackPositionAsync((val * 1e7) as i64)?
            .get()?,
        _ => true,
    };
    ensure!(ok, "Kontrol ini tidak didukung pemutar");
    let p = s.TryGetMediaPropertiesAsync()?.get()?;
    let mut t = Track {
        title: p.Title()?.to_string(),
        artist: p.Artist()?.to_string(),
        playing: s.GetPlaybackInfo()?.PlaybackStatus()?
            == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing,
        repeat: repeat().ok() == Some(Mode::Track),
        ..Default::default()
    };
    if let Ok(tl) = s.GetTimelineProperties() {
        t.length = (tl.EndTime()?.Duration as f64 / 1e7).max(0.);
        let lag = chrono::Utc::now().timestamp_millis() as f64 / 1000. + 11644473600.
            - tl.LastUpdatedTime()?.UniversalTime as f64 / 1e7;
        t.position = (tl.Position()?.Duration as f64 / 1e7
            + if t.playing && lag >= 0. && lag < 86400. {
                lag
            } else {
                0.
            })
        .clamp(0., t.length);
    }
    Ok(t)
}
pub fn brightness(set: Option<u8>) -> Result<u8> {
    let conn = WMIConnection::with_namespace_path(r"ROOT\WMI", COMLibrary::new()?)?;
    if let Some(n) = set {
        let obj = conn
            .exec_query_native_wrapper(
                "SELECT * FROM WmiMonitorBrightnessMethods WHERE Active=TRUE",
            )?
            .next()
            .context("Layar tidak mendukung WMI")??;
        conn.exec_method_native_wrapper(
            "WmiMonitorBrightnessMethods",
            obj.path()?,
            "WmiSetBrightness",
            HashMap::from([
                ("Timeout".into(), Variant::UI4(1)),
                ("Brightness".into(), Variant::UI1(n)),
            ]),
        )?;
        return Ok(n);
    }
    let row = conn.raw_query::<HashMap<String, Value>>(
        "SELECT CurrentBrightness FROM WmiMonitorBrightness WHERE Active=TRUE",
    )?;
    Ok(row
        .first()
        .and_then(|r| r.get("CurrentBrightness")?.as_u64())
        .context("Kecerahan tidak tersedia")?
        .min(100) as u8)
}
pub fn sensors() -> Result<[String; 6]> {
    let com = COMLibrary::new()?;
    let c = WMIConnection::new(com)?;
    let query = |sql: &str| {
        c.raw_query::<HashMap<String, Value>>(sql)
            .unwrap_or_default()
    };
    let value = |r: &HashMap<String, Value>, k: &str| {
        r.get(k)
            .and_then(|v| v.as_f64().or_else(|| v.as_str()?.parse().ok()))
    };
    let mut data = std::array::from_fn(|_| "—".to_string());
    if let Some(n)=query("SELECT PercentProcessorTime FROM Win32_PerfFormattedData_PerfOS_Processor WHERE Name='_Total'").first().and_then(|r|value(r,"PercentProcessorTime")){data[0]=format!("{n:.0}%")}
    let mut gpu = HashMap::<String, f64>::new();
    for r in query(
        "SELECT Name,UtilizationPercentage FROM Win32_PerfFormattedData_GPUPerformanceCounters_GPUEngine",
    ) {
        if let (Some((_, k)), Some(n)) = (
            r.get("Name")
                .and_then(Value::as_str)
                .and_then(|s| s.split_once("luid_")),
            value(&r, "UtilizationPercentage"),
        ) {
            *gpu.entry(k.into()).or_default() += n
        }
    }
    if let Some(n) = gpu.values().copied().reduce(f64::max) {
        data[1] = format!("{:.0}%", n.min(100.))
    }
    if let Some(r) =
        query("SELECT FreePhysicalMemory,TotalVisibleMemorySize FROM Win32_OperatingSystem").first()
        && let (Some(f), Some(t)) = (
            value(r, "FreePhysicalMemory"),
            value(r, "TotalVisibleMemorySize"),
        )
    {
        data[2] = format!("{:.1} / {:.1} GB", (t - f) / 1048576., t / 1048576.)
    }
    if let Some(n)=query("SELECT DiskBytesPersec FROM Win32_PerfFormattedData_PerfDisk_PhysicalDisk WHERE Name='_Total'").first().and_then(|r|value(r,"DiskBytesPersec")){data[3]=format!("{:.2} MB/s",n/1e6)}
    let net = query("SELECT BytesTotalPersec FROM Win32_PerfFormattedData_Tcpip_NetworkInterface");
    if !net.is_empty() {
        data[4] = format!(
            "{:.2} MB/s",
            net.iter()
                .filter_map(|r| value(r, "BytesTotalPersec"))
                .sum::<f64>()
                / 1e6
        )
    }
    if let Ok(w) = WMIConnection::with_namespace_path(r"ROOT\WMI", com)
        && let Ok(rows) = w.raw_query::<HashMap<String, Value>>(
            "SELECT CurrentTemperature FROM MSAcpi_ThermalZoneTemperature",
        )
        && let Some(n) = rows.first().and_then(|r| value(r, "CurrentTemperature"))
        && (2732.0..4100.).contains(&n)
    {
        data[5] = format!("{:.1} °C", n / 10. - 273.15)
    }
    Ok(data)
}
struct Internet(*mut c_void);
impl Drop for Internet {
    fn drop(&mut self) {
        unsafe {
            WinHttpCloseHandle(self.0);
        }
    }
}
fn http(host: &str, path: &str, max: usize) -> Result<Vec<u8>> {
    let handle = |p: *mut c_void| {
        if p.is_null() {
            Err(std::io::Error::last_os_error())
        } else {
            Ok(Internet(p))
        }
    };
    unsafe {
        let s = handle(WinHttpOpen(
            wide("NusaIsland/0.3").as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            null(),
            null(),
            0,
        ))?;
        WinHttpSetTimeouts(s.0, 5000, 5000, 10000, 15000);
        let c = handle(WinHttpConnect(s.0, wide(host).as_ptr(), 443, 0))?;
        let r = handle(WinHttpOpenRequest(
            c.0,
            null(),
            wide(path).as_ptr(),
            null(),
            null(),
            null(),
            WINHTTP_FLAG_SECURE,
        ))?;
        ensure!(
            WinHttpSendRequest(r.0, null(), 0, null(), 0, 0, 0) != 0
                && WinHttpReceiveResponse(r.0, null_mut()) != 0,
            "Koneksi gagal. Cek internet."
        );
        let mut status = 0u32;
        ensure!(
            WinHttpQueryHeaders(
                r.0,
                WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
                null(),
                (&mut status as *mut u32).cast(),
                &mut 4,
                null_mut()
            ) != 0
                && status == 200,
            "HTTP {status}"
        );
        let mut out = vec![];
        let mut buf = [0u8; 32768];
        loop {
            let mut count = 0;
            ensure!(
                WinHttpReadData(r.0, buf.as_mut_ptr().cast(), 32768, &mut count) != 0,
                "Unduhan terputus"
            );
            if count == 0 {
                break;
            }
            ensure!(out.len() + count as usize <= max, "Respons terlalu besar");
            out.extend_from_slice(&buf[..count as usize]);
        }
        Ok(out)
    }
}
pub fn forecast(city: &str) -> Result<Vec<String>> {
    let loc: Value = serde_json::from_slice(&http(
        "geocoding-api.open-meteo.com",
        &format!(
            "/v1/search?count=1&language=id&name={}",
            urlencoding::encode(city.trim())
        ),
        256000,
    )?)?;
    let r = &loc["results"][0];
    let name = r["name"].as_str().context("Kota tidak ditemukan")?;
    let v: Value = serde_json::from_slice(&http(
        "api.open-meteo.com",
        &format!(
            "/v1/forecast?latitude={}&longitude={}&current=temperature_2m,weather_code,relative_humidity_2m,wind_speed_10m&timezone=auto",
            r["latitude"], r["longitude"]
        ),
        256000,
    )?)?;
    let c = &v["current"];
    Ok(vec![
        format!("{} °C", c["temperature_2m"]),
        format!(
            "{name}  •  {}",
            weather(c["weather_code"].as_i64().context("Cuaca tidak tersedia")?)
        ),
        format!(
            "Kelembapan {}%    Angin {} km/j",
            c["relative_humidity_2m"], c["wind_speed_10m"]
        ),
    ])
}
pub fn updates() -> Result<Option<Offer>> {
    Offer::latest(&String::from_utf8(http(
        "api.github.com",
        &format!("/repos/{REPO}/releases?per_page=20"),
        2_000_000,
    )?)?)
}
pub fn download(o: Offer, dir: &Path) -> Result<PathBuf> {
    let b = http(
        "github.com",
        o.url
            .strip_prefix("https://github.com")
            .context("URL tidak sah")?,
        o.size as usize,
    )?;
    o.verify(&b)?;
    let out = dir.join(format!(
        "Nusa-{}-{}.exe",
        o.tag,
        chrono::Utc::now().timestamp_millis()
    ));
    use std::io::Write;
    fs::File::create_new(&out)?.write_all(&b)?;
    Ok(out)
}
pub fn paste(dir: &Path) -> Result<Vec<Item>> {
    let mut cb = arboard::Clipboard::new()?;
    if let Ok(f) = cb.get().file_list()
        && !f.is_empty()
    {
        return Ok(f.into_iter().map(Item::File).collect());
    }
    if let Ok(img) = cb.get_image() {
        let path = dir.join(format!(
            "Tempel-{}.png",
            chrono::Utc::now().timestamp_millis()
        ));
        image::save_buffer(
            &path,
            &img.bytes,
            img.width as u32,
            img.height as u32,
            image::ColorType::Rgba8,
        )?;
        return Ok(vec![Item::Image(path)]);
    }
    Ok(vec![Item::Text(cb.get_text()?)])
}
#[implement(IDropSource)]
struct Source;
impl IDropSource_Impl for Source_Impl {
    fn QueryContinueDrag(&self, esc: BOOL, keys: MODIFIERKEYS_FLAGS) -> HRESULT {
        if esc.as_bool() {
            DRAGDROP_S_CANCEL
        } else if keys.0 & 1 == 0 {
            DRAGDROP_S_DROP
        } else {
            S_OK
        }
    }
    fn GiveFeedback(&self, _: DROPEFFECT) -> HRESULT {
        DRAGDROP_S_USEDEFAULTCURSORS
    }
}
pub fn export(items: Vec<Item>, drag: bool, dir: &Path) -> Result<()> {
    ensure!(!items.is_empty(), "Pilih setidaknya satu item");
    let mut paths: Vec<_> = items.iter().filter_map(Item::path).collect();
    let text = items
        .iter()
        .filter_map(|t| {
            if let Item::Text(v) = t {
                Some(v.clone())
            } else {
                None
            }
        })
        .collect::<Vec<_>>()
        .join("\r\n");
    if !text.is_empty() && !paths.is_empty() {
        let p = dir.join(format!(
            "Teks-{}.txt",
            chrono::Utc::now().timestamp_millis()
        ));
        fs::write(&p, &text)?;
        paths.push(p)
    }
    if !drag || paths.is_empty() {
        let mut cb = arboard::Clipboard::new()?;
        if paths.is_empty() {
            cb.set_text(text)?
        } else if let [Item::Image(p)] = items.as_slice() {
            let img = image::open(p)?.to_rgba8();
            cb.set_image(arboard::ImageData {
                width: img.width() as usize,
                height: img.height() as usize,
                bytes: img.into_raw().into(),
            })?
        } else {
            cb.set().file_list(&paths)?
        }
    }
    if drag {
        unsafe {
            let data: IDataObject = if paths.is_empty() {
                OleGetClipboard()?
            } else {
                let p: Vec<*const Common::ITEMIDLIST> = paths
                    .iter()
                    .map(|f| ILCreateFromPathW(&HSTRING::from(f.as_os_str())) as *const _)
                    .collect();
                let arr = if p.iter().any(|f| f.is_null()) {
                    None
                } else {
                    SHCreateShellItemArrayFromIDLists(&p).ok()
                };
                for ptr in p {
                    ILFree(Some(ptr));
                }
                arr.context("File tidak ditemukan")?
                    .BindToHandler(None, &BHID_DataObject)?
            };
            let source: IDropSource = Source.into();
            DoDragDrop(
                &data,
                &source,
                DROPEFFECT_COPY,
                &mut DROPEFFECT_NONE.clone(),
            )
            .ok()?;
        }
    }
    Ok(())
}
