//! Repeatable pointer and keyboard regression run using the shipping panel.
use crate::{files, model::*, ui::*};
use anyhow::{Result, ensure};
use egui::{Event, Modifiers, PointerButton, pos2};
use std::{fs, path::Path};
struct Driver {
    a: App,
    n: u32,
    record: bool,
}
impl Driver {
    fn input(&mut self, e: Event) {
        self.a.frame(vec![e], Modifiers::NONE)
    }
    fn click(&mut self, x: f32, y: f32) {
        let pos = pos2(x, y);
        self.input(Event::PointerMoved(pos));
        for pressed in [true, false] {
            self.input(Event::PointerButton {
                pos,
                pressed,
                button: PointerButton::Primary,
                modifiers: Modifiers::NONE,
            })
        }
        self.input(Event::PointerGone);
        self.a.frame(vec![], Modifiers::NONE)
    }
    fn tab(&mut self, i: usize) {
        self.click(39. + 43. * i as f32, 27.);
        assert_eq!(self.a.tab, i)
    }
    fn save(&mut self, name: &str, end: u32) -> Result<()> {
        self.a.frame(vec![], Modifiers::NONE);
        let file = format!("{name}.png");
        let bytes = self.a.pixels.as_flattened();
        ensure!(
            bytes.len() == 680 * 340 * 4 && bytes.iter().filter(|&&v| v > 210).count() > 1800,
            "empty {name}"
        );
        image::save_buffer(&file, bytes, 680, 340, image::ColorType::Rgba8)?;
        if self.record {
            for k in self.n..end {
                fs::copy(&file, format!("frames/{k:04}.png"))?;
            }
        }
        self.n = end;
        Ok(())
    }
}
pub fn run(record: bool) -> Result<()> {
    if record {
        fs::create_dir_all("frames")?
    }
    let mut d = Driver {
        a: App::new(State::default()),
        record,
        n: 0,
    };
    for (_, logo, _) in ASSISTANTS {
        image::image_dimensions(assets().join(format!("{logo}.png")))?;
    }
    image::image_dimensions(assets().join("walls.png"))?;
    for i in 0..15 {
        d.tab(i);
        d.save(&format!("tab-{i:02}"), 0)?;
    }
    d.tab(3);
    d.save("start", 8)?;
    d.click(64., 273.);
    d.input(Event::Text("Tinjau desain Nusa".into()));
    d.save("entry", 19)?;
    d.click(226., 275.);
    ensure!(d.a.state.tasks.len() == 1, "calendar entry");
    d.save("calendar", 35)?;
    d.tab(4);
    d.save("new-task", 42)?;
    d.click(43., 170.);
    ensure!(d.a.state.tasks[0].done, "checkbox");
    d.save("tasks", 50)?;
    d.tab(5);
    d.click(96., 142.);
    d.save("blank", 56)?;
    d.input(Event::Text("Catatan rilis\n\n".into()));
    d.save("draft", 64)?;
    d.input(Event::Text(
        "Uji kalender dan pintasan AI.\nCek mode Eco di laptop kedua.".into(),
    ));
    fs::create_dir_all("data")?;
    d.a.state.write(Path::new("data"))?;
    d.a.state = State::load(Path::new("data"))?;
    ensure!(
        d.a.state.notes.contains("Eco") && d.a.state.tasks[0].done,
        "restore"
    );
    d.save("notes", 79)?;
    d.tab(6);
    fs::write("rencana.txt", "Nusa Island\nQA Windows")?;
    fs::write(
        "rencana.pdf",
        files::convert(Path::new("rencana.txt"), "pdf")?,
    )?;
    fs::write(
        "logo.pdf",
        files::convert(&assets().join("gemini-color.png"), "pdf")?,
    )?;
    d.a.accept(vec![
        Item::Text("https://github.com/Muhafaizz/NusaDynamic".into()),
        Item::File("rencana.pdf".into()),
    ]);
    d.save("drop", 86)?;
    d.click(47., 166.);
    d.save("select", 92)?;
    d.click(47., 207.);
    ensure!(d.a.shelf.iter().all(|x| x.1), "selection");
    d.save("shelf", 101)?;
    d.tab(2);
    for i in 0..3 {
        d.click(543. + 46. * i as f32, 85.);
        ensure!(d.a.ai == i);
        d.save(&format!("ai-{}", i + 1), 111 + 10 * i as u32)?;
        for j in 0..6 {
            d.click(74. + 214. * (j % 3) as f32, 146. + 90. * (j / 3) as f32);
            ensure!(
                matches!(d.a.actions.pop(),Some(Action::Open(url)) if url==ASSISTANTS[i*6+j].2),
                "AI {i}/{j}"
            )
        }
    }
    d.tab(7);
    d.save("walls", 141)?;
    d.tab(13);
    d.click(238., 262.);
    ensure!(d.a.timer.left(0) == 1500000);
    d.save("running", 149)?;
    d.a.clock = 1000;
    d.save("countdown", 157)?;
    d.click(234., 261.);
    ensure!(d.a.timer.paused == 1499000);
    d.save("timer", 166)?;
    d.tab(14);
    d.click(229., 90.);
    d.save("pref", 174)?;
    d.click(90., 137.);
    d.save("eco", 182)?;
    d.click(241., 134.);
    ensure!(d.a.state.gaming && d.a.state.eco);
    d.save("options", 191)?;
    for (i, name) in ["sunset", "sky", "forest"].iter().enumerate() {
        d.click(91. + 47. * i as f32, 268.);
        ensure!(d.a.state.palette == i + 1);
        d.a.state.write(Path::new("data"))?;
        ensure!(State::load(Path::new("data"))?.palette == i + 1);
        d.save(name, [202, 213, 226][i])?
    }
    fs::write(
        "interactions.txt",
        "PASS 15 panels, calendar add, task toggle, notes and task reload, multi-selection, 18 AI URL actions (browser suppressed), wallpaper gallery, timer start/pause, Eco, Gaming, 4 palettes, 2 PDF conversions. OS integrations require separate testing.",
    )?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{Duration, NaiveDate};
    fn date() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 26).unwrap()
    }
    #[test]
    fn grid() {
        assert_eq!(first_cell(date()).to_string(), "2026-11-29");
        assert_eq!(
            first_cell(NaiveDate::from_ymd_opt(2024, 2, 29).unwrap()).to_string(),
            "2024-01-28"
        )
    }
    #[test]
    fn filters() {
        for n in -1..10 {
            let d = date() - Duration::days(n);
            assert_eq!(includes(d, date(), 0), n == 0);
            assert_eq!(includes(d, date(), 1), n == 1);
            assert_eq!(includes(d, date(), 2), (0..7).contains(&n))
        }
    }
    #[test]
    fn screen_time() {
        let mut s = State::default();
        let now = date().and_hms_opt(0, 0, 2).unwrap();
        s.sample("a", now, 10);
        s.sample("b", now, 300);
        assert_eq!(s.totals(date(), 1)[0].1, 2);
        assert_eq!(s.totals(date(), 7), vec![("a".into(), 10)]);
        s.prune(date() + Duration::days(7));
        assert!(s.usage.is_empty())
    }
    #[test]
    fn fullscreen() {
        assert!(covers([-1, 0, 1921, 1080], 1920, 1080));
        assert!(!covers([0, 0, 1920, 1040], 1920, 1080))
    }
    #[test]
    fn clock() {
        let mut t = Timer::default();
        t.start(60, 0);
        t.pause(1200);
        t.start(12, 9000);
        assert_eq!(t.left(9001), 58799);
        assert_eq!(t.left(100000), 0);
        assert_eq!(duration(3601), "1:00:01")
    }
    #[test]
    fn offsets() {
        assert_eq!(
            lyrics("[00:01.50][00:03]test\n[offset:500]"),
            vec![(1., "test".into()), (2.5, "test".into())]
        )
    }
    #[test]
    fn releases() {
        let mut v = serde_json::json!([{"draft":false,"tag_name":"v9.0.1","assets":[{"name":SETUP,"size":3,"browser_download_url":format!("https://github.com/{REPO}/releases/download/v9.0.1/{SETUP}"),"digest":"sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"}]}]);
        let o = Offer::latest(&v.to_string()).unwrap().unwrap();
        assert!(o.verify(b"abc").is_ok());
        assert!(o.verify(b"xyz").is_err());
        v[0]["assets"][0]["browser_download_url"] = "https://example.org".into();
        assert!(Offer::latest(&v.to_string()).unwrap().is_none())
    }
    #[test]
    fn formats() {
        let a = vec![vec!["A & B".into(), "17".into()]];
        for ext in ["xlsx", "docx", "csv", "svg", "pdf", "txt"] {
            let b = files::export(&a, ext).unwrap();
            assert!(!b.is_empty());
            if matches!(ext, "xlsx" | "docx" | "csv") {
                let p = std::env::temp_dir().join(format!("nusa-{}.{ext}", std::process::id()));
                fs::write(&p, b).unwrap();
                let rows = files::read(&p).unwrap();
                assert!(rows[0][0].contains("A & B"));
                if ext != "docx" {
                    assert_eq!(rows, a)
                }
                fs::remove_file(p).unwrap()
            }
        }
    }
    #[test]
    fn csv_safety() {
        assert_eq!(
            files::export(&vec![vec!["=X".into()]], "csv").unwrap(),
            b"'=X\n"
        );
        assert!(files::formats(Path::new("file.exe")).is_empty())
    }
    #[test]
    fn legacy() {
        let s:State=serde_json::from_str(r#"{"Notes":"tes","Tasks":[{"Name":"demo","Created":"2026-11-12T10:15:00.0001234","Day":"2026-11-12","Done":true}]}"#).unwrap();
        assert_eq!(s.notes, "tes");
        assert!(s.tasks[0].done);
    }
}
