use crate::{files, model::*};
use chrono::{Datelike, Duration, Local, Months, NaiveDate};
use egui::{Color32 as C, *};
use egui_software_backend::{BufferMutRef, ColorFieldOrder, EguiSoftwareRender};
use std::{collections::HashMap, path::PathBuf};
pub const TABS: [&str; 15] = [
    "Media",
    "Cari file",
    "Asisten AI",
    "Kalender",
    "Tugas",
    "Catatan",
    "Rak file",
    "Wallpaper",
    "Tangkap layar",
    "Konversi",
    "Sistem",
    "Waktu layar",
    "Cuaca",
    "Timer",
    "Pengaturan",
];
pub const COLORS: [C; 4] = [
    C::from_rgb(97, 241, 212),
    C::from_rgb(255, 171, 136),
    C::from_rgb(128, 200, 255),
    C::from_rgb(182, 237, 139),
];
const WHITE: C = C::from_rgb(248, 248, 255);
const MUTE: C = C::from_rgb(185, 186, 207);
const FAINT: C = C::from_rgba_premultiplied(15, 15, 15, 15);
const DARK: C = C::from_rgb(14, 20, 26);
pub fn assets() -> PathBuf {
    let path = std::env::current_exe()
        .unwrap_or_default()
        .with_file_name("assets");
    if path.exists() {
        path
    } else {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets")
    }
}
#[derive(Debug)]
pub enum Action {
    Open(&'static str),
    Pick,
    Root,
    Search,
    Reveal(PathBuf),
    Paste,
    Drag(Vec<Item>),
    Copy(Vec<Item>),
    Wall(usize),
    Shot(u8),
    Source,
    Save(&'static str),
    Volume(u8),
    Brightness(u8),
    Weather,
    Media(&'static str, f64),
    Lyrics,
    Startup,
    Check,
    Install(Offer),
    Quit,
}
pub struct App {
    pub state: State,
    pub tab: usize,
    pub day: NaiveDate,
    pub month: NaiveDate,
    pub task: String,
    pub filter: usize,
    pub page: usize,
    pub ai: usize,
    pub zones: bool,
    pub zone_query: String,
    pub shelf: Vec<(Item, bool)>,
    pub root: PathBuf,
    pub query: String,
    pub results: Vec<PathBuf>,
    pub source: PathBuf,
    pub wall: usize,
    pub track: Track,
    pub lrc: Vec<(f64, String)>,
    pub volume: u8,
    pub brightness: Option<u8>,
    pub stats: [String; 6],
    pub week: bool,
    pub forecast: Vec<String>,
    pub minutes: i64,
    pub timer: Timer,
    pub startup: bool,
    pub prefs: bool,
    pub offer: Option<Offer>,
    pub status: String,
    pub dirty: bool,
    pub actions: Vec<Action>,
    pub clock: i64,
    images: HashMap<String, TextureHandle>,
    pub ctx: Context,
    render: EguiSoftwareRender,
    pub pixels: Vec<[u8; 4]>,
    pub copied: Option<String>,
    pub scale: f32,
}
fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}
fn fill(u: &Ui, r: Rect, c: C) {
    u.painter().rect_filled(r, 10., c);
}
fn label(u: &Ui, x: f32, y: f32, t: impl ToString, size: f32, c: C) {
    u.painter().text(
        pos2(x, y),
        Align2::LEFT_CENTER,
        t.to_string(),
        FontId::proportional(size),
        c,
    );
}
fn center(u: &Ui, r: Rect, t: impl ToString, size: f32, c: C) {
    u.painter().text(
        r.center(),
        Align2::CENTER_CENTER,
        t.to_string(),
        FontId::proportional(size),
        c,
    );
}
fn trim(t: &str, n: usize) -> String {
    let mut v = t.replace(['\r', '\n'], " ");
    if v.chars().count() > n {
        v = v.chars().take(n).collect::<String>() + "…"
    }
    v
}
fn hit(u: &Ui, r: Rect) -> Response {
    u.interact(
        r,
        u.make_persistent_id((r.min.x as i32, r.min.y as i32)),
        Sense::click(),
    )
    .on_hover_cursor(CursorIcon::PointingHand)
}
fn btn(u: &Ui, r: Rect, t: impl ToString, on: bool, a: C) -> bool {
    let resp = hit(u, r);
    fill(
        u,
        r,
        if on {
            a
        } else if resp.hovered() {
            C::from_white_alpha(39)
        } else {
            FAINT
        },
    );
    center(u, r, t, 15., if on { DARK } else { WHITE });
    resp.clicked()
}
fn edit(u: &mut Ui, r: Rect, s: &mut String, hint: &str) -> Response {
    fill(u, r, FAINT);
    u.put(
        r.shrink2(vec2(10., 5.)),
        TextEdit::singleline(s)
            .frame(false)
            .hint_text(hint)
            .font(FontId::proportional(16.))
            .desired_width(r.width())
            .vertical_align(Align::Center),
    )
}
fn icon(u: &Ui, p: Pos2, i: usize, c: C) {
    let b = u.painter();
    let s = Stroke::new(1.6f32, c);
    let line = |v: &[(i32, i32)]| {
        b.add(Shape::line(
            v.iter()
                .map(|&(x, y)| p + vec2(x as f32, y as f32))
                .collect(),
            s,
        ));
    };
    let ring = |x: f32, y: f32, r: f32| {
        b.circle_stroke(p + vec2(x, y), r, s);
    };
    let boxy = |x: f32, y: f32, w: f32, h: f32| {
        b.rect_stroke(rect(p.x + x, p.y + y, w, h), 3., s, StrokeKind::Middle);
    };
    match i {
        0 => {
            line(&[(-4, 5), (-4, -6), (7, -9), (7, 3)]);
            ring(-6., 5., 2.5);
            ring(5., 3., 2.5)
        }
        1 => {
            ring(-2., -2., 6.);
            line(&[(3, 3), (8, 8)])
        }
        2 => {
            boxy(-9., -5., 18., 13.);
            line(&[(0, -5), (0, -9)]);
            line(&[(-4, 0), (-4, 2)]);
            line(&[(4, 0), (4, 2)])
        }
        3 => {
            boxy(-8., -7., 16., 16.);
            line(&[(-8, -2), (8, -2)]);
            for j in [-4, 4] {
                line(&[(j, -9), (j, -5)]);
                line(&[(j, 3), (j + 1, 3)])
            }
        }
        4 => {
            boxy(-8., -8., 16., 16.);
            line(&[(-4, 0), (-1, 3), (5, -3)])
        }
        5 => {
            line(&[(-8, -8), (8, -8), (8, 3), (3, 8), (-8, 8), (-8, -8)]);
            line(&[(3, 8), (3, 3), (8, 3)]);
            line(&[(-4, -3), (4, -3)])
        }
        6 => {
            boxy(-9., -5., 18., 13.);
            line(&[(-9, 0), (-4, 0), (-2, 3), (2, 3), (4, 0), (9, 0)]);
            line(&[(-7, -9), (7, -9)])
        }
        7 => {
            boxy(-9., -8., 18., 16.);
            ring(-3., -3., 1.4);
            line(&[(-8, 5), (-3, 1), (0, 4), (4, -1), (9, 4)])
        }
        8 => {
            boxy(-9., -5., 18., 12.);
            ring(0., 1., 3.);
            line(&[(-5, -5), (-3, -8), (3, -8), (5, -5)])
        }
        9 => {
            line(&[(-8, -4), (8, -4), (4, -8)]);
            line(&[(8, 4), (-8, 4), (-4, 8)])
        }
        10 => {
            boxy(-10., -8., 20., 16.);
            line(&[(-9, 1), (-5, 1), (-2, -4), (1, 4), (4, 0), (10, 0)])
        }
        11 => {
            ring(0., 0., 8.5);
            line(&[(0, -5), (0, 0), (5, 2)])
        }
        12 => {
            ring(0., 0., 4.);
            for k in 0..8 {
                let d = Vec2::angled(k as f32 * std::f32::consts::FRAC_PI_4);
                b.line_segment([p + d * 7., p + d * 9.], s);
            }
        }
        13 => {
            ring(0., 1., 7.5);
            line(&[(-2, -9), (2, -9)]);
            line(&[(0, 1), (3, -3)])
        }
        _ => {
            for (x, y) in [(-3, -5), (3, 5)] {
                line(&[(-9, y), (x - 3, y)]);
                line(&[(x + 3, y), (9, y)]);
                ring(x as f32, y as f32, 2.6)
            }
        }
    }
}
impl App {
    pub fn new(state: State) -> Self {
        let day = state.now().date();
        let ctx = Context::default();
        ctx.style_mut(|s| {
            s.visuals.override_text_color = Some(WHITE);
            s.animation_time = 0.;
        });
        Self {
            state,
            tab: 3,
            day,
            month: day.with_day(1).unwrap(),
            task: String::new(),
            filter: 0,
            page: 0,
            ai: 0,
            zones: false,
            zone_query: String::new(),
            shelf: vec![],
            root: std::env::var_os("USERPROFILE")
                .map(PathBuf::from)
                .unwrap_or_default(),
            query: String::new(),
            results: vec![],
            source: PathBuf::new(),
            wall: 0,
            track: Track::default(),
            lrc: vec![],
            volume: 0,
            brightness: None,
            stats: Default::default(),
            week: false,
            forecast: vec![],
            minutes: 25,
            timer: Timer::default(),
            startup: false,
            prefs: false,
            offer: None,
            status: String::new(),
            dirty: false,
            actions: vec![],
            clock: 0,
            images: HashMap::new(),
            ctx,
            render: EguiSoftwareRender::new(ColorFieldOrder::Rgba).with_caching(false),
            pixels: vec![],
            copied: None,
            scale: 1.,
        }
    }
    pub fn frame(&mut self, events: Vec<Event>, modifiers: Modifiers) {
        let ctx = self.ctx.clone();
        let mut raw = RawInput {
            screen_rect: Some(rect(0., 0., 680., 340.)),
            events,
            modifiers,
            ..Default::default()
        };
        raw.viewports
            .get_mut(&ViewportId::ROOT)
            .unwrap()
            .native_pixels_per_point = Some(self.scale);
        let out = ctx.run(raw, |c| {
            CentralPanel::default()
                .frame(Frame::NONE)
                .show(c, |u| self.panel(u));
        });
        for cmd in out.platform_output.commands {
            if let OutputCommand::CopyText(t) = cmd {
                self.copied = Some(t)
            }
        }
        let prim = ctx.tessellate(out.shapes, out.pixels_per_point);
        let w = (680. * self.scale).round() as usize;
        let h = (340. * self.scale).round() as usize;
        self.pixels.resize(w * h, [0; 4]);
        self.pixels.fill([0; 4]);
        self.render.render(
            &mut BufferMutRef::new(&mut self.pixels, w, h),
            &prim,
            &out.textures_delta,
            out.pixels_per_point,
        );
    }
    fn picture(&mut self, u: &Ui, r: Rect, name: &str, index: Option<usize>) {
        let key = format!("{name}{index:?}");
        if !self.images.contains_key(&key) {
            if let Ok(mut img) = image::open(assets().join(format!("{name}.png"))) {
                if let Some(i) = index {
                    img = img
                        .crop_imm(3 + i as u32 % 2 * 684, 3 + i as u32 / 2 * 384, 677, 377)
                        .thumbnail(208, 116)
                }
                let rgba = img.to_rgba8();
                self.images.insert(
                    key.clone(),
                    self.ctx.load_texture(
                        &key,
                        ColorImage::from_rgba_unmultiplied(
                            [rgba.width() as usize, rgba.height() as usize],
                            &rgba,
                        ),
                        TextureOptions::LINEAR,
                    ),
                );
            }
        }
        if let Some(t) = self.images.get(&key) {
            u.painter().image(t.id(), r, rect(0., 0., 1., 1.), C::WHITE);
        }
    }
    fn panel(&mut self, u: &mut Ui) {
        let a = COLORS[self.state.palette];
        let p = u.painter().clone();
        p.rect_filled(rect(0., -22., 680., 362.), 24., C::from_rgb(16, 17, 25));
        let mut mesh = Mesh::default();
        for (x, y, c) in [
            (0., 0., C::from_rgb(56, 53, 78)),
            (680., 0., C::from_rgb(41, 45, 62)),
            (0., 160., C::TRANSPARENT),
            (680., 160., C::TRANSPARENT),
        ] {
            mesh.colored_vertex(pos2(x, y), c)
        }
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(1, 2, 3);
        p.add(Shape::mesh(mesh));
        let mut hover = None;
        for (i, name) in TABS.iter().enumerate() {
            let r = rect(20. + 43. * i as f32, 9., 38., 36.);
            let h = hit(u, r);
            if h.clicked() {
                self.tab = i;
                self.page = 0;
                self.zones = false;
                self.status.clear();
                self.prefs = false;
            }
            if h.hovered() {
                hover = Some(*name);
                fill(u, r, FAINT)
            }
            icon(u, r.center(), i, if self.tab == i { a } else { WHITE });
            if self.tab == i {
                p.rect_filled(rect(r.center().x - 6., 47., 12., 3.), 2., a);
            }
        }
        p.hline(22.0..=658., 58., Stroke::new(1f32, C::from_white_alpha(23)));
        match self.tab {
            3 => self.calendar(u, a),
            4 | 5 | 6 | 1 | 11 => self.lists(u, a),
            2 => {
                label(u, 24., 87., "Asisten AI", 22., WHITE);
                label(u, 148., 88., "Buka di browser utama", 14., MUTE);
                for k in 0..3 {
                    if btn(
                        u,
                        rect(526. + k as f32 * 46., 72., 40., 30.),
                        k + 1,
                        k == self.ai,
                        a,
                    ) {
                        self.ai = k;
                    }
                }
                for k in 0..6 {
                    let (name, logo, url) = ASSISTANTS[self.ai * 6 + k];
                    let x = 24. + k as f32 % 3. * 214.;
                    let y = 116. + (k / 3) as f32 * 90.;
                    let r = rect(x, y, 204., 80.);
                    let h = hit(u, r);
                    fill(
                        u,
                        r,
                        if h.hovered() {
                            C::from_white_alpha(33)
                        } else {
                            FAINT
                        },
                    );
                    fill(u, rect(x + 12., y + 17., 46., 46.), WHITE);
                    self.picture(u, rect(x + 19., y + 24., 32., 32.), logo, None);
                    label(u, x + 71., y + 32., name, 17., WHITE);
                    label(
                        u,
                        x + 71.,
                        y + 53.,
                        url[8..].split('/').next().unwrap(),
                        12.,
                        MUTE,
                    );
                    if h.clicked() {
                        self.actions.push(Action::Open(url))
                    }
                }
            }
            7 => {
                for (i, name) in WALLS.iter().enumerate() {
                    let x = 24. + 214. * (i % 3) as f32;
                    let y = 68. + 116. * (i / 3) as f32;
                    let r = rect(x, y, 204., 108.);
                    self.picture(u, r, "walls", Some(i));
                    p.rect_filled(rect(x, y + 80., 204., 28.), 0., C::from_black_alpha(174));
                    label(u, x + 10., y + 94., name, 15., WHITE);
                    if hit(u, r).clicked() {
                        self.wall = i
                    }
                    if self.wall == i {
                        p.rect_stroke(r, 0., Stroke::new(2f32, a), StrokeKind::Inside);
                    }
                }
                if btn(
                    u,
                    rect(478., 303., 178., 28.),
                    format!("Terapkan • {}", WALLS[self.wall]),
                    true,
                    a,
                ) {
                    self.actions.push(Action::Wall(self.wall))
                }
            }
            _ => self.tools(u, a),
        }
        let status = if let Some(n) = hover {
            n
        } else if self.status.is_empty() {
            match self.tab {
                3 => "Pilih tanggal untuk melihat atau menambah tugas",
                5 => "Tersimpan otomatis di perangkat ini",
                6 => "Pilih beberapa item, lalu seret salah satunya keluar",
                7 => "Koleksi lokal  •  6 latar",
                11 => "Perkiraan waktu aktif sejak Nusa berjalan",
                _ => "Nusa Island",
            }
        } else {
            &self.status
        };
        p.with_clip_rect(rect(
            20.,
            300.,
            if self.tab == 7 { 450. } else { 595. },
            37.,
        ))
        .text(
            pos2(25., 317.),
            Align2::LEFT_CENTER,
            status,
            FontId::proportional(13.),
            MUTE,
        );
        if self.tab != 7 {
            label(u, 615., 317., format!("{:02} / 15", self.tab + 1), 12., a)
        }
    }

    fn calendar(&mut self, u: &mut Ui, a: C) {
        let now = self.state.now();
        let today = now.date();
        if self.zones {
            if btn(u, rect(24., 75., 145., 34.), "Zona Windows", false, a) {
                self.state.zone.clear();
                self.zones = false;
                self.dirty = true;
            }
            edit(
                u,
                rect(181., 75., 350., 34.),
                &mut self.zone_query,
                "Ketik kota, misalnya Tokyo",
            );
            if btn(u, rect(540., 75., 115., 34.), "Kembali", false, a) {
                self.zones = false
            }
            let query = self.zone_query.to_lowercase().replace(' ', "_");
            u.scope_builder(
                UiBuilder::new().max_rect(rect(24., 120., 632., 176.)),
                |u| {
                    ScrollArea::vertical().show(u, |u| {
                        for tz in chrono_tz::TZ_VARIANTS
                            .iter()
                            .filter(|z| z.name().to_lowercase().contains(&query))
                        {
                            if u.selectable_label(
                                self.state.zone == tz.name(),
                                format!(
                                    "{}    {}",
                                    chrono::Utc::now().with_timezone(tz).format("%H:%M"),
                                    tz.name()
                                ),
                            )
                            .clicked()
                            {
                                self.state.zone = tz.name().into();
                                self.zones = false;
                                self.dirty = true;
                            }
                        }
                    });
                },
            );
            if !self.zones {
                self.day = self.state.now().date();
                self.month = self.day.with_day(1).unwrap()
            }
            return;
        }
        let d = self.day;
        label(u, 21., 112., format!("{:02}", d.day()), 67., WHITE);
        label(
            u,
            113.,
            88.,
            DAYS[d.weekday().num_days_from_sunday() as usize],
            20.,
            a,
        );
        label(
            u,
            113.,
            114.,
            format!(
                "{}  •  W{}",
                if d == today { "Hari ini" } else { "Pilihan" },
                d.iso_week().week()
            ),
            14.,
            MUTE,
        );
        label(u, 113., 137., now.format("%H:%M:%S"), 17., WHITE);
        if btn(
            u,
            rect(24., 160., 222., 31.),
            if self.state.zone.is_empty() {
                "Zona Windows".into()
            } else {
                trim(&self.state.zone, 22)
            },
            false,
            a,
        ) {
            self.zones = true
        }
        let mut tasks = self.state.tasks.iter().filter(|t| t.day == d);
        for i in 0..2 {
            if let Some(t) = tasks.next() {
                label(
                    u,
                    25.,
                    212. + 21. * i as f32,
                    format!("{}  {}", if t.done { "✓" } else { "•" }, trim(&t.name, 23)),
                    15.,
                    WHITE,
                )
            } else if i == 0 {
                label(u, 25., 219., "Belum ada tugas", 15., MUTE)
            }
        }
        let input = edit(
            u,
            rect(24., 257., 181., 36.),
            &mut self.task,
            "Tulis tugas…",
        );
        if btn(u, rect(211., 257., 36., 36.), "+", true, a) || enter(u, &input) {
            self.state.add(&self.task, d);
            self.task.clear();
            self.dirty = true
        }
        let m = self.month;
        label(
            u,
            276.,
            84.,
            format!("{} {}", MONTHS[m.month0() as usize], m.year()),
            20.,
            WHITE,
        );
        if btn(u, rect(480., 70., 81., 28.), "Hari ini", false, a) {
            self.day = today;
            self.month = today.with_day(1).unwrap()
        }
        for k in 0..2 {
            if btn(
                u,
                rect(572. + 44. * k as f32, 70., 36., 28.),
                ["‹", "›"][k],
                false,
                a,
            ) {
                self.month = if k == 0 {
                    m - Months::new(1)
                } else {
                    m + Months::new(1)
                }
            }
        }
        for (i, title) in ["Min", "Sen", "Sel", "Rab", "Kam", "Jum", "Sab"]
            .iter()
            .enumerate()
        {
            center(
                u,
                rect(268. + 56. * i as f32, 104., 52., 22.),
                title,
                14.,
                MUTE,
            )
        }
        for i in 0..42 {
            let day = first_cell(m) + Duration::days(i);
            let r = rect(
                268. + 56. * (i % 7) as f32,
                128. + 28. * (i / 7) as f32,
                52.,
                27.,
            );
            let h = hit(u, r);
            if h.clicked() {
                self.day = day;
                self.month = day.with_day(1).unwrap()
            }
            if d == day {
                u.painter().circle_filled(r.center(), 13.5, a);
            } else if h.hovered() {
                fill(u, r, FAINT)
            }
            center(
                u,
                r,
                day.day(),
                15.,
                if d == day {
                    DARK
                } else if day == today {
                    a
                } else if day.month() == m.month() {
                    WHITE
                } else {
                    C::from_gray(105)
                },
            );
            if self.state.tasks.iter().any(|t| t.day == day) {
                u.painter().circle_filled(r.center() + vec2(17., 0.), 2., a);
            }
        }
    }
    fn lists(&mut self, u: &mut Ui, a: C) {
        let today = self.state.now().date();
        let mut rows = vec![];
        let mut ids = vec![];
        match self.tab {
            1 => {
                edit(
                    u,
                    rect(24., 73., 342., 35.),
                    &mut self.query,
                    "Cari berdasarkan nama file…",
                );
                if btn(u, rect(374., 73., 170., 35.), "Pilih folder", false, a) {
                    self.actions.push(Action::Root)
                }
                if btn(u, rect(552., 73., 104., 35.), "Cari", true, a)
                    || u.input(|i| i.key_pressed(Key::Enter))
                {
                    self.actions.push(Action::Search)
                }
                label(
                    u,
                    24.,
                    127.,
                    trim(&self.root.display().to_string(), 69),
                    14.,
                    MUTE,
                );
                for f in &self.results {
                    rows.push((
                        f.file_name()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .to_string(),
                        "Explorer  →".into(),
                        false,
                    ))
                }
            }
            4 => {
                for (k, t) in ["Hari ini", "Kemarin", "7 hari terakhir", "Semua"]
                    .iter()
                    .enumerate()
                {
                    if btn(
                        u,
                        rect(24. + 130. * k as f32, 71., 123., 30.),
                        t,
                        self.filter == k,
                        a,
                    ) {
                        self.page = 0;
                        self.filter = k
                    }
                }
                let r = edit(
                    u,
                    rect(24., 109., 492., 34.),
                    &mut self.task,
                    "Tambah tugas untuk hari ini",
                );
                if btn(u, rect(524., 109., 132., 34.), "+ Tambah", true, a) || enter(u, &r) {
                    self.state.add(&self.task, today);
                    self.task.clear();
                    self.filter = 0;
                    self.page = 0;
                    self.dirty = true
                }
                for (i, t) in self
                    .state
                    .tasks
                    .iter()
                    .enumerate()
                    .filter(|(_, t)| includes(t.day, today, self.filter))
                {
                    rows.push((
                        t.name.clone(),
                        format!(
                            "{}   {}",
                            t.day.format("%d %b %Y"),
                            t.created.format("%H:%M")
                        ),
                        t.done,
                    ));
                    ids.push(i)
                }
            }
            5 => {
                label(u, 24., 87., "Catatan cepat", 22., WHITE);
                label(
                    u,
                    512.,
                    88.,
                    format!("{} karakter", self.state.notes.chars().count()),
                    14.,
                    MUTE,
                );
                fill(u, rect(24., 112., 632., 183.), FAINT);
                u.scope_builder(
                    UiBuilder::new().max_rect(rect(38., 124., 604., 160.)),
                    |u| {
                        ScrollArea::vertical().show(u, |u| {
                            if u.add(
                                TextEdit::multiline(&mut self.state.notes)
                                    .frame(false)
                                    .font(FontId::proportional(17.))
                                    .desired_width(590.)
                                    .desired_rows(8)
                                    .hint_text("Tulis ide atau tempel teks di sini…"),
                            )
                            .changed()
                            {
                                self.dirty = true
                            }
                        });
                    },
                );
                return;
            }
            6 => {
                let selected = self.selected();
                for (k, t) in ["Tempel", "Pilih file", "Salin pilihan", "Lepas pilihan"]
                    .iter()
                    .enumerate()
                {
                    if btn(u, rect(24. + 158. * k as f32, 72., 150., 35.), t, k == 0, a) {
                        match k {
                            0 => self.actions.push(Action::Paste),
                            1 => self.actions.push(Action::Pick),
                            2 => self.actions.push(Action::Copy(selected.clone())),
                            _ => self.shelf.retain(|x| !x.1),
                        }
                    }
                }
                label(
                    u,
                    24.,
                    128.,
                    format!(
                        "{} dipilih   •   Jatuhkan file di sini atau tempel dengan Ctrl + V",
                        selected.len()
                    ),
                    14.,
                    MUTE,
                );
                for (item, on) in &self.shelf {
                    rows.push((
                        item.title(),
                        match item {
                            Item::Text(s) if s.starts_with("http") => "Tautan",
                            Item::Text(_) => "Teks",
                            Item::Image(_) => "Gambar",
                            _ => "File",
                        }
                        .into(),
                        *on,
                    ))
                }
            }
            _ => {
                let all = self
                    .state
                    .totals(Local::now().date_naive(), if self.week { 7 } else { 1 });
                label(
                    u,
                    24.,
                    99.,
                    duration(all.iter().map(|x| x.1).sum()),
                    36.,
                    WHITE,
                );
                for k in 0..2 {
                    if btn(
                        u,
                        rect(397. + 130. * k as f32, 83., 124., 36.),
                        ["Hari ini", "7 hari terakhir"][k],
                        self.week == (k == 1),
                        a,
                    ) {
                        self.week = k == 1;
                        self.page = 0
                    }
                }
                label(
                    u,
                    24.,
                    131.,
                    "Aplikasi aktif  •  Jam lokal Windows",
                    14.,
                    MUTE,
                );
                for (name, n) in all {
                    rows.push((name, duration(n), false))
                }
            }
        }
        if rows.is_empty() {
            center(
                u,
                rect(24., 164., 632., 98.),
                match self.tab {
                    1 => "Hasil pencarian akan muncul di sini",
                    4 => "Belum ada tugas untuk periode ini",
                    6 => "Rak kosong  •  Gambar, teks, tautan atau dokumen",
                    _ => "Belum ada aktivitas yang tercatat",
                },
                16.,
                MUTE,
            )
        }
        let last = rows.len().saturating_sub(1) / 3;
        self.page = self.page.min(last);
        for (j, (t, sub, on)) in rows.iter().enumerate().skip(self.page * 3).take(3) {
            let y = 151. + (j % 3) as f32 * 39.;
            let r = rect(24., y, if self.tab == 4 { 588. } else { 632. }, 35.);
            let h = u.interact(
                r,
                u.make_persistent_id(("row", j)),
                if self.tab == 6 {
                    Sense::click_and_drag()
                } else {
                    Sense::click()
                },
            );
            fill(u, r, if *on { a.gamma_multiply(0.15) } else { FAINT });
            if matches!(self.tab, 4 | 6) {
                center(
                    u,
                    rect(28., y, 31., 35.),
                    if *on { "✓" } else { "○" },
                    18.,
                    a,
                )
            }
            u.painter().with_clip_rect(rect(60., y, 365., 35.)).text(
                pos2(60., y + 17.),
                Align2::LEFT_CENTER,
                trim(t, 60),
                FontId::proportional(15.),
                WHITE,
            );
            label(u, 450., y + 17., sub, 14., if *on { a } else { MUTE });
            if h.clicked() {
                match self.tab {
                    1 => self.actions.push(Action::Reveal(self.results[j].clone())),
                    4 => {
                        self.state.tasks[ids[j]].done = !*on;
                        self.dirty = true
                    }
                    6 => self.shelf[j].1 = !*on,
                    _ => (),
                }
            }
            if h.drag_started() && self.tab == 6 {
                if !on {
                    self.shelf.iter_mut().for_each(|x| x.1 = false);
                    self.shelf[j].1 = true;
                }
                self.actions.push(Action::Drag(self.selected()))
            }
            if self.tab == 4 && btn(u, rect(620., y, 36., 35.), "×", false, a) {
                self.state.tasks.remove(ids[j]);
                self.dirty = true;
                break;
            }
        }
        if last > 0 {
            if btn(u, rect(489., 269., 35., 29.), "‹", false, a) {
                self.page = self.page.saturating_sub(1)
            }
            center(
                u,
                rect(527., 269., 92., 29.),
                format!("{} / {}", self.page + 1, last + 1),
                14.,
                MUTE,
            );
            if btn(u, rect(621., 269., 35., 29.), "›", false, a) {
                self.page = (self.page + 1).min(last)
            }
        }
    }
    fn selected(&self) -> Vec<Item> {
        self.shelf
            .iter()
            .filter(|x| x.1)
            .map(|x| x.0.clone())
            .collect()
    }
    pub fn accept(&mut self, items: Vec<Item>) {
        if self.tab == 9
            && let Some(f) = items.first().and_then(Item::path)
        {
            self.source = f;
            return;
        }
        self.tab = 6;
        self.page = 0;
        for t in items {
            self.shelf.insert(0, (t, false))
        }
    }

    fn tools(&mut self, u: &mut Ui, a: C) {
        match self.tab {
            0 => {
                let t = &self.track;
                let ready = !t.title.is_empty();
                center(
                    u,
                    rect(20., 72., 640., 30.),
                    if ready {
                        trim(&t.title, 45)
                    } else {
                        "Belum ada media aktif".into()
                    },
                    23.,
                    WHITE,
                );
                center(
                    u,
                    rect(20., 105., 640., 22.),
                    if ready {
                        trim(&t.artist, 63)
                    } else {
                        "Putar media dari aplikasi yang terhubung ke Windows".into()
                    },
                    15.,
                    MUTE,
                );
                let n = self.lrc.partition_point(|x| x.0 <= t.position);
                center(
                    u,
                    rect(24., 133., 632., 30.),
                    if n > 0 {
                        trim(&self.lrc[n - 1].1, 58)
                    } else {
                        "Lirik lokal  •  .LRC".into()
                    },
                    17.,
                    a,
                );
                let r = rect(103., 173., 474., 23.);
                let h = u.interact(r, Id::new("play"), Sense::click_and_drag());
                bar(u, r, (t.position / t.length.max(1.)) as f32, a);
                if (h.clicked() || h.drag_stopped())
                    && let Some(p) = h.interact_pointer_pos()
                {
                    self.actions
                        .push(Action::Media("seek", fraction(p, r) * t.length))
                }
                center(
                    u,
                    rect(13., 173., 87., 23.),
                    format!("-{}", duration((t.length - t.position) as u64)),
                    15.,
                    MUTE,
                );
                center(
                    u,
                    rect(580., 173., 88., 23.),
                    duration(t.position as u64),
                    15.,
                    WHITE,
                );
                for (k, (cmd, text)) in [
                    ("prev", "Sebelum"),
                    ("toggle", if t.playing { "Jeda" } else { "Putar" }),
                    ("next", "Berikut"),
                    ("loop", "Ulang"),
                ]
                .iter()
                .enumerate()
                {
                    if btn(
                        u,
                        rect(116. + 114. * k as f32, 207., 106., 36.),
                        text,
                        k == 1 || k == 3 && t.repeat,
                        a,
                    ) {
                        self.actions.push(Action::Media(cmd, 0.))
                    }
                }
                self.sound(u, 262., a);
                if btn(u, rect(506., 261., 150., 34.), "Pilih LRC", false, a) {
                    self.actions.push(Action::Lyrics)
                }
            }
            8 => {
                label(u, 24., 92., "Tangkap layar", 24., WHITE);
                for (k, (t, b)) in [
                    ("Screenshot", "Win + Shift + S"),
                    ("Rekam area", "Win + Shift + R"),
                    ("Rekam aplikasi", "Win + Alt + R"),
                ]
                .iter()
                .enumerate()
                {
                    let r = rect(24. + 214. * k as f32, 128., 204., 108.);
                    if btn(u, r, "", k == 0, a) {
                        self.actions.push(Action::Shot(k as u8))
                    }
                    center(
                        u,
                        r.translate(vec2(0., -14.)),
                        t,
                        19.,
                        if k == 0 { DARK } else { WHITE },
                    );
                    center(
                        u,
                        r.translate(vec2(0., 15.)),
                        b,
                        15.,
                        if k == 0 { DARK } else { MUTE },
                    )
                }
                label(
                    u,
                    24.,
                    268.,
                    "Rekam area memerlukan Snipping Tool terbaru. Rekam aplikasi memakai Game Bar.",
                    15.,
                    MUTE,
                )
            }
            9 => {
                label(u, 24., 89., "Konversi lokal", 22., WHITE);
                if btn(
                    u,
                    rect(24., 116., 632., 54.),
                    if self.source.as_os_str().is_empty() {
                        "Pilih atau jatuhkan file".into()
                    } else {
                        trim(
                            &self
                                .source
                                .file_name()
                                .unwrap_or_default()
                                .to_string_lossy(),
                            55,
                        )
                    },
                    false,
                    a,
                ) {
                    self.actions.push(Action::Source)
                }
                let types = files::formats(&self.source);
                label(
                    u,
                    24.,
                    199.,
                    if types.is_empty() {
                        "Sumber   •   TXT, MD, DOCX, CSV, TSV, XLSX, PNG, JPG, BMP, GIF dan TIFF"
                    } else {
                        "Simpan sebagai"
                    },
                    15.,
                    MUTE,
                );
                for (i, f) in types.into_iter().enumerate() {
                    if btn(
                        u,
                        rect(24. + 106. * i as f32, 222., 98., 41.),
                        f.to_uppercase(),
                        i == 0,
                        a,
                    ) {
                        self.actions.push(Action::Save(f))
                    }
                }
                label(
                    u,
                    24.,
                    287.,
                    "Dokumen diekspor sebagai teks atau tabel. SVG gambar menyematkan piksel.",
                    14.,
                    MUTE,
                );
            }
            10 => {
                for (i, s) in ["CPU", "GPU", "RAM", "Disk aktif", "Jaringan", "Zona termal"]
                    .iter()
                    .enumerate()
                {
                    let x = 24. + 214. * (i % 3) as f32;
                    let y = 77. + 112. * (i / 3) as f32;
                    fill(u, rect(x, y, 204., 102.), FAINT);
                    label(u, x + 15., y + 25., s, 15., MUTE);
                    let v = &self.stats[i];
                    label(
                        u,
                        x + 15.,
                        y + 62.,
                        if v.is_empty() { "—" } else { v },
                        22.,
                        if i == 0 { a } else { WHITE },
                    )
                }
            }
            12 => {
                edit(
                    u,
                    rect(24., 78., 430., 40.),
                    &mut self.state.city,
                    "Masukkan nama kota",
                );
                if btn(u, rect(465., 78., 191., 40.), "Cek cuaca", true, a) {
                    self.dirty = true;
                    self.actions.push(Action::Weather)
                }
                fill(u, rect(24., 134., 632., 119.), FAINT);
                if self.forecast.len() == 3 {
                    label(u, 44., 191., &self.forecast[0], 43., a);
                    label(u, 242., 174., trim(&self.forecast[1], 34), 19., WHITE);
                    label(u, 242., 211., &self.forecast[2], 15., MUTE)
                } else {
                    center(
                        u,
                        rect(24., 134., 632., 119.),
                        "Pilih kota untuk melihat suhu, kelembapan dan angin",
                        17.,
                        MUTE,
                    )
                }
                if btn(
                    u,
                    rect(24., 265., 211., 32.),
                    "Sumber • Open-Meteo",
                    false,
                    a,
                ) {
                    self.actions.push(Action::Open("https://open-meteo.com/"))
                }
            }
            13 => {
                let active = self.timer.end.is_some();
                let hold = self.timer.paused > 0;
                center(
                    u,
                    rect(24., 77., 632., 90.),
                    duration(if active || hold {
                        (self.timer.left(self.clock) as u64).div_ceil(1000)
                    } else {
                        self.minutes as u64 * 60
                    }),
                    72.,
                    a,
                );
                if !active && !hold {
                    for (i, t) in ["−", "5 menit", "15 menit", "25 menit", "45 menit", "+"]
                        .iter()
                        .enumerate()
                    {
                        if btn(u, rect(65. + 93. * i as f32, 179., 86., 32.), t, false, a) {
                            self.minutes = match i {
                                0 => (self.minutes - 1).max(1),
                                5 => (self.minutes + 1).min(1440),
                                _ => [5, 15, 25, 45][i - 1],
                            }
                        }
                    }
                } else {
                    center(
                        u,
                        rect(24., 178., 632., 32.),
                        if active { "Sedang berjalan" } else { "Dijeda" },
                        16.,
                        MUTE,
                    )
                }
                if btn(
                    u,
                    rect(170., 239., 164., 45.),
                    if active {
                        "Jeda"
                    } else if hold {
                        "Lanjut"
                    } else {
                        "Mulai"
                    },
                    true,
                    a,
                ) {
                    if active {
                        self.timer.pause(self.clock)
                    } else {
                        self.timer.start(self.minutes * 60, self.clock)
                    }
                }
                if btn(u, rect(346., 239., 164., 45.), "Atur ulang", false, a) {
                    self.timer = Timer::default()
                }
            }
            14 => {
                if btn(
                    u,
                    rect(24., 74., 154., 32.),
                    "Kontrol cepat",
                    !self.prefs,
                    a,
                ) {
                    self.prefs = false
                }
                if btn(u, rect(187., 74., 144., 32.), "Preferensi", self.prefs, a) {
                    self.prefs = true
                }
                if btn(u, rect(543., 74., 113., 32.), "Keluar", false, a) {
                    self.actions.push(Action::Quit)
                }
                if !self.prefs {
                    self.sound(u, 124., a);
                    if let Some(n) = self.brightness {
                        if let Some(v) = slider(u, "Kecerahan", 169., n, 0, 100, a) {
                            self.brightness = Some(v);
                            self.actions.push(Action::Brightness(v))
                        }
                    } else if btn(
                        u,
                        rect(24., 168., 461., 32.),
                        "Kecerahan di pengaturan layar Windows",
                        false,
                        a,
                    ) {
                        self.actions.push(Action::Open("ms-settings:display"))
                    }
                    for (i, (s, url)) in [
                        ("Wi-Fi", "ms-settings:network-wifi"),
                        ("Bluetooth", "ms-settings:bluetooth"),
                        ("Suara", "ms-settings:sound"),
                        ("Layar", "ms-settings:display"),
                        ("Baterai", "ms-settings:powersleep"),
                        ("Jaringan", "ms-settings:network"),
                        ("Notifikasi", "ms-settings:notifications"),
                        ("Windows", "ms-settings:"),
                    ]
                    .iter()
                    .enumerate()
                    {
                        if btn(
                            u,
                            rect(
                                24. + 159. * (i % 4) as f32,
                                213. + 43. * (i / 4) as f32,
                                151.,
                                36.,
                            ),
                            s,
                            false,
                            a,
                        ) {
                            self.actions.push(Action::Open(url))
                        }
                    }
                } else {
                    for (k, (name, on)) in [
                        ("Eco", self.state.eco),
                        ("Gaming", self.state.gaming),
                        ("Mulai otomatis", self.startup),
                        ("Cek versi otomatis", self.state.auto_update),
                    ]
                    .iter()
                    .enumerate()
                    {
                        if btn(
                            u,
                            rect(24. + 159. * k as f32, 118., 152., 34.),
                            name,
                            *on,
                            a,
                        ) {
                            match k {
                                0 => self.state.eco = !*on,
                                1 => self.state.gaming = !*on,
                                2 => self.actions.push(Action::Startup),
                                _ => self.state.auto_update = !*on,
                            }
                            self.dirty = true
                        }
                    }
                    if let Some(v) = slider(u, "Opasitas", 161., self.state.alpha, 72, 100, a) {
                        self.state.alpha = v;
                        self.dirty = true
                    }
                    if let Some(v) = slider(u, "Ukuran", 198., self.state.zoom, 80, 120, a) {
                        self.state.zoom = v;
                        self.dirty = true
                    }
                    for (k, c) in COLORS.iter().enumerate() {
                        let r = rect(24. + 47. * k as f32, 249., 40., 40.);
                        u.painter().circle_filled(r.center(), 13., *c);
                        if self.state.palette == k {
                            u.painter()
                                .circle_stroke(r.center(), 17., Stroke::new(1f32, *c));
                        }
                        if hit(u, r).clicked() {
                            self.state.palette = k;
                            self.dirty = true
                        }
                    }
                    label(u, 234., 268., format!("Rust   /   v{VERSION}"), 15., MUTE);
                    if btn(
                        u,
                        rect(450., 251., 206., 36.),
                        self.offer
                            .as_ref()
                            .map_or("Cek pembaruan".into(), |o| format!("Instal {}", o.tag)),
                        false,
                        a,
                    ) {
                        self.actions
                            .push(self.offer.clone().map_or(Action::Check, Action::Install))
                    }
                }
            }
            _ => (),
        }
    }
    fn sound(&mut self, u: &Ui, y: f32, a: C) {
        if let Some(v) = slider(u, "Volume", y, self.volume, 0, 100, a) {
            self.volume = v;
            self.actions.push(Action::Volume(v))
        }
    }
}
fn enter(u: &Ui, r: &Response) -> bool {
    r.lost_focus() && u.input(|i| i.key_pressed(Key::Enter))
}
fn fraction(p: Pos2, r: Rect) -> f64 {
    ((p.x - r.left()) / r.width()).clamp(0., 1.) as f64
}
fn bar(u: &Ui, r: Rect, t: f32, a: C) {
    let x = r.left() + r.width() * t.clamp(0., 1.);
    let y = r.center().y;
    fill(
        u,
        rect(r.left(), y - 2., r.width(), 4.),
        C::from_white_alpha(56),
    );
    fill(u, rect(r.left(), y - 2., x - r.left(), 4.), a);
    u.painter().circle_filled(pos2(x, y), 6., a);
}
fn slider(u: &Ui, name: &str, y: f32, n: u8, lo: u8, hi: u8, a: C) -> Option<u8> {
    label(u, 24., y + 16., name, 16., WHITE);
    let r = rect(145., y, 275., 32.);
    bar(u, r, (n - lo) as f32 / (hi - lo) as f32, a);
    label(u, 444., y + 16., format!("{n}%"), 15., MUTE);
    let h = u.interact(r, Id::new(name), Sense::click_and_drag());
    if h.clicked() || h.drag_stopped() {
        h.interact_pointer_pos()
            .map(|p| lo + (fraction(p, r) * (hi - lo) as f64).round() as u8)
    } else {
        None
    }
}
