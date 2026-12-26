use anyhow::{Result, ensure};
use chrono::{Datelike, Duration, Local, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const REPO: &str = "Muhafaizz/NusaDynamic";
pub const SETUP: &str = "Nusa-Setup-x64.exe";
pub const ASSISTANTS: [(&str, &str, &str); 18] = [
    ("ChatGPT", "openai", "https://chatgpt.com/"),
    ("Gemini", "gemini-color", "https://gemini.google.com/"),
    ("Claude", "claude-color", "https://claude.ai/"),
    ("Meta AI", "meta-color", "https://www.meta.ai/"),
    (
        "Perplexity",
        "perplexity-color",
        "https://www.perplexity.ai/",
    ),
    ("Grok", "grok", "https://grok.com/"),
    ("Copilot", "copilot-color", "https://copilot.microsoft.com/"),
    ("DeepSeek", "deepseek-color", "https://chat.deepseek.com/"),
    ("Le Chat", "mistral-color", "https://chat.mistral.ai/"),
    ("Qwen", "qwen-color", "https://chat.qwen.ai/"),
    ("Kimi", "kimi-color", "https://www.kimi.com/"),
    ("Poe", "poe-color", "https://poe.com/"),
    ("NotebookLM", "notebooklm", "https://notebooklm.google.com/"),
    (
        "GitHub Copilot",
        "githubcopilot",
        "https://github.com/copilot",
    ),
    ("Manus", "manus", "https://manus.im/"),
    ("MiniMax", "minimax-color", "https://agent.minimax.io/"),
    ("v0", "v0", "https://v0.app/"),
    ("Z.ai", "zhipu-color", "https://chat.z.ai/"),
];
pub const DAYS: [&str; 7] = [
    "Minggu", "Senin", "Selasa", "Rabu", "Kamis", "Jumat", "Sabtu",
];
pub const MONTHS: [&str; 12] = [
    "Januari",
    "Februari",
    "Maret",
    "April",
    "Mei",
    "Juni",
    "Juli",
    "Agustus",
    "September",
    "Oktober",
    "November",
    "Desember",
];
pub const WALLS: [&str; 6] = ["Anime", "Kuliner", "Kucing", "Kota", "Fiksi", "Alam"];
pub type Stats = BTreeMap<NaiveDate, BTreeMap<String, u64>>;
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "PascalCase")]
pub struct Todo {
    pub name: String,
    #[serde(deserialize_with = "parse_created")]
    pub created: chrono::NaiveDateTime,
    pub day: NaiveDate,
    pub done: bool,
}
#[derive(Serialize, Deserialize, Debug)]
#[serde(default, rename_all = "PascalCase")]
pub struct State {
    pub notes: String,
    pub city: String,
    pub zone: String,
    pub tasks: Vec<Todo>,
    pub usage: Stats,
    pub palette: usize,
    pub alpha: u8,
    pub zoom: u8,
    pub gaming: bool,
    pub eco: bool,
    pub auto_update: bool,
    pub last_check: i64,
}
impl Default for State {
    fn default() -> Self {
        Self {
            notes: String::new(),
            city: "Makassar".into(),
            zone: String::new(),
            tasks: vec![],
            usage: Stats::new(),
            palette: 0,
            alpha: 96,
            zoom: 100,
            gaming: false,
            eco: false,
            auto_update: false,
            last_check: 0,
        }
    }
}
impl State {
    pub fn now(&self) -> chrono::NaiveDateTime {
        self.zone
            .parse::<chrono_tz::Tz>()
            .map(|tz| Utc::now().with_timezone(&tz).naive_local())
            .unwrap_or_else(|_| Local::now().naive_local())
    }
    pub fn load(dir: &Path) -> Result<Self> {
        let mut path = dir.join("island.json");
        if !path.exists() {
            path = dir.join("state.json");
        }
        if !path.exists() {
            return Ok(Self::default());
        }
        let mut data: Self = serde_json::from_slice(&fs::read(path)?)?;
        data.palette = data.palette.min(3);
        data.zoom = data.zoom.clamp(80, 120);
        data.alpha = data.alpha.clamp(72, 100);
        if data.zone == "Singapore Standard Time" {
            data.zone = "Asia/Makassar".into()
        }
        if data.zone.parse::<chrono_tz::Tz>().is_err() {
            data.zone.clear()
        }
        data.prune(Local::now().date_naive());
        Ok(data)
    }
    pub fn write(&self, dir: &Path) -> Result<()> {
        let tmp = dir.join("island.tmp");
        fs::write(&tmp, serde_json::to_vec(self)?)?;
        fs::rename(tmp, dir.join("island.json"))?;
        Ok(())
    }
    pub fn prune(&mut self, today: NaiveDate) {
        self.usage
            .retain(|d, _| *d >= today - Duration::days(6) && *d <= today)
    }
    pub fn sample(&mut self, app: &str, now: chrono::NaiveDateTime, secs: i64) {
        if !(1..=12).contains(&secs) || app.is_empty() {
            return;
        }
        for i in 1..=secs {
            *self
                .usage
                .entry((now - Duration::seconds(i)).date())
                .or_default()
                .entry(app.into())
                .or_default() += 1;
        }
        self.prune(now.date());
    }
    pub fn totals(&self, today: NaiveDate, days: i64) -> Vec<(String, u64)> {
        let mut all: BTreeMap<String, u64> = BTreeMap::new();
        for (d, v) in &self.usage {
            if (0..days).contains(&(today - *d).num_days()) {
                for (name, secs) in v {
                    *all.entry(name.clone()).or_default() += secs;
                }
            }
        }
        let mut out: Vec<_> = all.into_iter().collect();
        out.sort_by_key(|x| std::cmp::Reverse(x.1));
        out
    }
    pub fn sample_period(&self) -> u64 {
        if self.eco { 10 } else { 5 }
    }
    pub fn sensor_period(&self) -> u64 {
        if self.eco { 9 } else { 3 }
    }
    pub fn add(&mut self, text: &str, day: NaiveDate) {
        if !text.trim().is_empty() {
            self.tasks.insert(
                0,
                Todo {
                    name: text.trim().into(),
                    created: self.now(),
                    day,
                    done: false,
                },
            )
        }
    }
}
pub fn includes(d: NaiveDate, today: NaiveDate, filter: usize) -> bool {
    let n = (today - d).num_days();
    match filter {
        0 => n == 0,
        1 => n == 1,
        2 => (0..7).contains(&n),
        _ => true,
    }
}
pub fn first_cell(d: NaiveDate) -> NaiveDate {
    let f = d.with_day(1).unwrap();
    f - Duration::days(f.weekday().num_days_from_sunday() as i64)
}
pub fn duration(s: u64) -> String {
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, s % 3600 / 60, s % 60)
    } else {
        format!("{:02}:{:02}", s / 60, s % 60)
    }
}
pub fn weather(code: i64) -> &'static str {
    match code {
        0 => "Cerah",
        1 => "Cerah berawan",
        2 => "Berawan",
        3 => "Mendung",
        45 | 48 => "Kabut",
        51..=57 => "Gerimis",
        61..=67 | 80..=82 => "Hujan",
        71..=77 | 85 | 86 => "Salju",
        95..=99 => "Badai petir",
        _ => "Tidak diketahui",
    }
}
pub fn covers(rect: [i32; 4], w: i32, h: i32) -> bool {
    w > 0 && h > 0 && rect[0] <= 0 && rect[1] <= 0 && rect[2] >= w && rect[3] >= h
}
#[derive(Default)]
pub struct Timer {
    pub end: Option<i64>,
    pub paused: i64,
}
impl Timer {
    pub fn start(&mut self, mins: i64, now: i64) {
        let span = if self.paused > 0 {
            self.paused
        } else {
            mins.clamp(1, 86400) * 1000
        };
        self.end = Some(now + span);
        self.paused = 0;
    }
    pub fn left(&self, now: i64) -> i64 {
        self.end.map_or(self.paused, |n| (n - now).max(0))
    }
    pub fn pause(&mut self, now: i64) {
        self.paused = self.left(now);
        self.end = None;
    }
}
#[derive(Clone, Debug)]
pub enum Item {
    File(PathBuf),
    Text(String),
    Image(PathBuf),
}
impl Item {
    pub fn path(&self) -> Option<PathBuf> {
        match self {
            Item::File(p) | Item::Image(p) => Some(p.clone()),
            _ => None,
        }
    }
    pub fn title(&self) -> String {
        match self {
            Item::Text(t) => t.clone(),
            Item::File(p) | Item::Image(p) => p
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string(),
        }
    }
}
#[derive(Default, Debug, Clone)]
pub struct Track {
    pub title: String,
    pub artist: String,
    pub playing: bool,
    pub repeat: bool,
    pub position: f64,
    pub length: f64,
}
pub fn lyrics(s: &str) -> Vec<(f64, String)> {
    let mut out = Vec::new();
    let mut offset = 0.;
    for raw in s.lines() {
        let mut line = raw.trim_start_matches('\u{feff}').trim();
        let mut stamps = vec![];
        while let Some((tag, rest)) = line.strip_prefix('[').and_then(|t| t.split_once(']')) {
            line = rest;
            if let Some((a, b)) = tag.split_once(':') {
                if a == "offset" {
                    offset = b.parse::<i32>().unwrap_or(0) as f64 / 1000.;
                } else if let (Ok(m), Ok(sec)) =
                    (a.parse::<u16>(), b.replace(':', ".").parse::<f64>())
                {
                    if (0.0..60.).contains(&sec) {
                        stamps.push(m as f64 * 60. + sec)
                    }
                }
            }
        }
        for stamp in stamps {
            out.push((stamp, line.trim().to_owned()));
        }
    }
    for (t, _) in &mut out {
        *t -= offset
    }
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out
}
#[derive(Clone, Debug)]
pub struct Offer {
    pub tag: String,
    pub url: String,
    pub digest: String,
    pub size: u64,
}
impl Offer {
    pub fn latest(json: &str) -> Result<Option<Self>> {
        let data: serde_json::Value = serde_json::from_str(json)?;
        let mut best = None;
        let mut highest = semver::Version::parse(VERSION)?;
        for r in data
            .as_array()
            .ok_or_else(|| anyhow::anyhow!("Format rilis tidak dikenal"))?
        {
            if r["draft"] != false {
                continue;
            }
            let Some(tag) = r["tag_name"].as_str() else {
                continue;
            };
            let Some(v) = tag
                .strip_prefix('v')
                .and_then(|v| semver::Version::parse(v).ok())
            else {
                continue;
            };
            if v <= highest || !v.build.is_empty() {
                continue;
            }
            let url = format!("https://github.com/{REPO}/releases/download/{tag}/{SETUP}");
            for a in r["assets"].as_array().into_iter().flatten() {
                let Some(digest) = a["digest"].as_str().and_then(|d| d.strip_prefix("sha256:"))
                else {
                    continue;
                };
                let size = a["size"].as_u64().unwrap_or(0);
                if a["browser_download_url"] == url
                    && a["name"] == SETUP
                    && digest.len() == 64
                    && digest.bytes().all(|b| b.is_ascii_hexdigit())
                    && (1..=100_000_000).contains(&size)
                {
                    highest = v.clone();
                    best = Some(Self {
                        url: url.clone(),
                        tag: tag.into(),
                        digest: digest.to_ascii_lowercase(),
                        size,
                    });
                }
            }
        }
        Ok(best)
    }
    pub fn verify(&self, b: &[u8]) -> Result<()> {
        ensure!(
            self.size == b.len() as u64 && format!("{:x}", Sha256::digest(b)) == self.digest,
            "Verifikasi SHA-256 gagal"
        );
        Ok(())
    }
}
fn parse_created<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<chrono::NaiveDateTime, D::Error> {
    let s = String::deserialize(d)?;
    s.parse::<chrono::NaiveDateTime>()
        .or_else(|_| chrono::DateTime::parse_from_rfc3339(&s).map(|t| t.naive_local()))
        .map_err(serde::de::Error::custom)
}
