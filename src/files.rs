use anyhow::{Context, Result, bail, ensure};
use base64::Engine;
use std::{
    fs,
    io::{Cursor, Read, Write},
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};
use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};
pub type Rows = Vec<Vec<String>>;
const WORD: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const SHEET: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
fn ext(p: &Path) -> String {
    p.extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase()
}
pub fn formats(p: &Path) -> Vec<&'static str> {
    let e = ext(p);
    let mut choices = match e.as_str() {
        "png" | "jpg" | "jpeg" | "bmp" | "tif" | "tiff" | "gif" => {
            vec!["png", "jpg", "bmp", "pdf", "svg"]
        }
        "csv" | "tsv" | "txt" | "md" | "xlsx" | "docx" => {
            vec!["docx", "xlsx", "pdf", "txt", "csv", "svg"]
        }
        _ => vec![],
    };
    choices.retain(|&f| f != e);
    choices
}
fn xml(z: &mut ZipArchive<fs::File>, name: &str) -> Result<String> {
    let mut buffer = String::new();
    z.by_name(name)?
        .take(12_000_001)
        .read_to_string(&mut buffer)?;
    ensure!(buffer.len() <= 12_000_000, "Bagian dokumen terlalu besar");
    Ok(buffer)
}
fn texts(node: roxmltree::Node) -> String {
    node.descendants()
        .filter(|n| n.has_tag_name("t"))
        .filter_map(|x| x.text())
        .collect()
}
pub fn read(p: &Path) -> Result<Rows> {
    ensure!(fs::metadata(p)?.len() <= 8_000_000, "Batas dokumen 8 MB");
    let mut rows = Rows::new();
    let mut total = 0;
    let mut put = |row: Vec<String>| -> Result<()> {
        total += row.iter().map(String::len).sum::<usize>() + row.len();
        ensure!(
            rows.len() < 10000 && row.len() <= 256 && total <= 400_000,
            "Dokumen melebihi batas konversi"
        );
        rows.push(row);
        Ok(())
    };
    let e = ext(p);
    match e.as_str() {
        "csv" | "tsv" => {
            let mut reader = csv::ReaderBuilder::new()
                .has_headers(false)
                .flexible(true)
                .delimiter(if e == "csv" { b',' } else { b'\t' })
                .from_path(p)?;
            for row in reader.records() {
                put(row?.iter().map(str::to_owned).collect())?;
            }
        }
        "docx" | "xlsx" => {
            let mut z = ZipArchive::new(fs::File::open(p)?)?;
            if e == "docx" {
                let src = xml(&mut z, "word/document.xml")?;
                let doc = roxmltree::Document::parse(&src)?;
                for para in doc.descendants().filter(|n| n.has_tag_name("p")) {
                    put(vec![texts(para)])?
                }
            } else {
                let mut shared = vec![];
                if z.file_names().any(|s| s == "xl/sharedStrings.xml") {
                    let src = xml(&mut z, "xl/sharedStrings.xml")?;
                    for node in roxmltree::Document::parse(&src)?
                        .descendants()
                        .filter(|n| n.has_tag_name("si"))
                    {
                        shared.push(texts(node));
                    }
                }
                let src = xml(&mut z, "xl/worksheets/sheet1.xml")?;
                for r in roxmltree::Document::parse(&src)?
                    .descendants()
                    .filter(|n| n.has_tag_name("row"))
                {
                    let mut cells = vec![];
                    let mut cell_bytes = 0;
                    for c in r.children().filter(|n| n.has_tag_name("c")) {
                        let mut index = 0usize;
                        for b in c
                            .attribute("r")
                            .unwrap_or("")
                            .bytes()
                            .take_while(u8::is_ascii_uppercase)
                        {
                            index = index * 26 + usize::from(b - 64);
                            ensure!(index <= 256, "Maksimal 256 kolom");
                        }
                        while cells.len() + 1 < index {
                            cells.push(String::new());
                        }
                        let raw = c
                            .children()
                            .find(|n| n.has_tag_name("v"))
                            .and_then(|n| n.text())
                            .unwrap_or("");
                        let text = match c.attribute("t") {
                            Some("inlineStr") => texts(c),
                            Some("s") => shared
                                .get(raw.parse::<usize>()?)
                                .context("Sel rusak")?
                                .clone(),
                            _ => raw.to_string(),
                        };
                        cell_bytes += text.len();
                        ensure!(
                            cell_bytes < 400_000 && cells.len() < 256,
                            "Baris terlalu besar"
                        );
                        cells.push(text);
                    }
                    put(cells)?;
                }
            }
        }
        _ => {
            for line in fs::read_to_string(p)?
                .trim_start_matches('\u{feff}')
                .lines()
            {
                put(vec![line.to_owned()])?;
            }
        }
    }
    if rows.is_empty() {
        rows.push(vec![String::new()])
    }
    Ok(rows)
}
fn column(mut n: usize) -> String {
    let mut s = String::new();
    while n > 0 {
        n -= 1;
        s.insert(0, (b'A' + (n % 26) as u8) as char);
        n /= 26;
    }
    s
}
fn office(data: &Rows, doc: bool) -> Result<Vec<u8>> {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let mut part = |name: &str, body: String| -> Result<()> {
        zip.start_file(name, SimpleFileOptions::default())?;
        zip.write_all(body.as_bytes())?;
        Ok(())
    };
    let (path, kind, extra) = if doc {
        ("word/document.xml", "wordprocessingml.document", "")
    } else {
        (
            "xl/workbook.xml",
            "spreadsheetml.sheet",
            "<Override PartName='/xl/worksheets/sheet1.xml' ContentType='application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml'/>",
        )
    };
    let link = |k: &str, d: &str| {
        format!(
            "<Relationships xmlns='http://schemas.openxmlformats.org/package/2006/relationships'><Relationship Id='rId1' Type='{REL}/{k}' Target='{d}'/></Relationships>"
        )
    };
    part(
        "[Content_Types].xml",
        format!(
            "<Types xmlns='http://schemas.openxmlformats.org/package/2006/content-types'><Default Extension='rels' ContentType='application/vnd.openxmlformats-package.relationships+xml'/><Default Extension='xml' ContentType='application/xml'/><Override PartName='/{path}' ContentType='application/vnd.openxmlformats-officedocument.{kind}.main+xml'/>{extra}</Types>"
        ),
    )?;
    part("_rels/.rels", link("officeDocument", path))?;
    if doc {
        let mut body = format!("<w:document xmlns:w='{WORD}'><w:body>");
        for r in data {
            body += &format!(
                "<w:p><w:r><w:t xml:space='preserve'>{}</w:t></w:r></w:p>",
                esc(&r.join("   "))
            )
        }
        body += "</w:body></w:document>";
        part(path, body)?;
    } else {
        part(
            path,
            format!(
                "<workbook xmlns='{SHEET}' xmlns:r='{REL}'><sheets><sheet name='Nusa' sheetId='1' r:id='rId1'/></sheets></workbook>"
            ),
        )?;
        part(
            "xl/_rels/workbook.xml.rels",
            link("worksheet", "worksheets/sheet1.xml"),
        )?;
        let mut body = format!("<worksheet xmlns='{SHEET}'><sheetData>");
        for (i, r) in data.iter().enumerate() {
            let n = i + 1;
            body += &format!("<row r='{n}'>");
            for (j, v) in r.iter().enumerate() {
                ensure!(v.chars().count() <= 32767, "Sel terlalu panjang");
                body += &format!(
                    "<c r='{}{n}' t='inlineStr'><is><t xml:space='preserve'>{}</t></is></c>",
                    column(j + 1),
                    esc(v)
                )
            }
            body += "</row>";
        }
        body += "</sheetData></worksheet>";
        part("xl/worksheets/sheet1.xml", body)?;
    }
    Ok(zip.finish()?.into_inner())
}
fn pdf(streams: Vec<Vec<u8>>, resource: Vec<u8>, img: bool) -> Vec<u8> {
    let mut objects = vec![
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        Vec::new(),
        resource,
    ];
    let mut ids = String::new();
    for content in streams {
        let id = objects.len() + 1;
        ids += &format!("{id} 0 R ");
        let r = if img {
            "/XObject << /Image1 3 0 R >>"
        } else {
            "/Font << /F 3 0 R >>"
        };
        objects.push(format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << {r} >> /Contents {} 0 R >>",id+1).into_bytes());
        objects.push(
            [
                format!("<< /Length {} >>\nstream\n", content.len()).as_bytes(),
                &content,
                b"\nendstream",
            ]
            .concat(),
        );
    }
    objects[1] = format!(
        "<< /Type /Pages /Count {} /Kids [{ids}] >>",
        (objects.len() - 3) / 2
    )
    .into_bytes();
    let mut b = b"%PDF-1.4\n%\xDB\xDC\xDD\xDE\n".to_vec();
    let count = objects.len() + 1;
    let mut table = format!("xref\n0 {count}\n0000000000 65535 f \n");
    for (i, obj) in objects.into_iter().enumerate() {
        table += &format!("{:010} 00000 n \n", b.len());
        b.extend(format!("{} 0 obj\n", i + 1).as_bytes());
        b.extend(obj);
        b.extend(b"\nendobj\n");
    }
    let start = b.len();
    b.extend(
        format!("{table}trailer\n<< /Size {count} /Root 1 0 R >>\nstartxref\n{start}\n%%EOF\n")
            .as_bytes(),
    );
    b
}
pub fn export(data: &Rows, fmt: &str) -> Result<Vec<u8>> {
    let lines: Vec<_> = data.iter().map(|r| r.join("   ")).collect();
    match fmt {
        "docx" | "xlsx" => office(data, fmt == "docx"),
        "txt" => Ok(data
            .iter()
            .map(|r| r.join("\t"))
            .collect::<Vec<_>>()
            .join("\n")
            .into_bytes()),
        "csv" => {
            let mut w = csv::WriterBuilder::new()
                .flexible(true)
                .from_writer(Vec::new());
            for r in data {
                w.write_record(r.iter().map(|v| {
                    if v.trim_start().starts_with(['=', '-', '+', '@']) {
                        format!("'{v}")
                    } else {
                        v.clone()
                    }
                }))?;
            }
            Ok(w.into_inner()?)
        }
        "svg" => {
            let mut s = format!(
                "<svg xmlns='http://www.w3.org/2000/svg' width='{}' height='{}'><rect width='100%' height='100%' fill='white'/><g font-family='sans-serif' xml:space='preserve'>",
                lines.iter().map(String::len).max().unwrap_or(0) * 18 + 120,
                lines.len() * 26 + 52
            );
            for (i, v) in lines.iter().enumerate() {
                s += &format!("<text x='20' y='{}'>{}</text>", i * 26 + 32, esc(v))
            }
            s += "</g></svg>";
            Ok(s.into_bytes())
        }
        "pdf" => {
            let mut page_lines = vec![];
            for line in lines {
                let text = line.replace(['\r', '\n', '\t'], " ");
                ensure!(
                    text.is_ascii(),
                    "PDF teks mendukung ASCII. Pilih DOCX atau SVG untuk Unicode."
                );
                if text.is_empty() {
                    page_lines.push(String::new())
                }
                for chunk in text.as_bytes().chunks(84) {
                    page_lines.push(
                        String::from_utf8_lossy(chunk)
                            .replace('\\', "\\\\")
                            .replace('(', "\\(")
                            .replace(')', "\\)"),
                    )
                }
            }
            let streams = page_lines
                .chunks(47)
                .map(|chunk| {
                    let mut s = String::from("BT /F 10 Tf 42 800 Td 16 TL\n");
                    for l in chunk {
                        s += &format!("({l}) Tj T*\n")
                    }
                    s += "ET";
                    s.into_bytes()
                })
                .collect();
            Ok(pdf(
                streams,
                b"<< /Type /Font /Subtype /Type1 /BaseFont /Courier >>".to_vec(),
                false,
            ))
        }
        _ => bail!("Format tidak didukung"),
    }
}
pub fn convert(path: &Path, fmt: &str) -> Result<Vec<u8>> {
    let types = formats(path);
    ensure!(types.contains(&fmt), "Format tidak didukung");
    if types.contains(&"docx") || ext(path) == "docx" {
        return export(&read(path)?, fmt);
    }
    ensure!(fs::metadata(path)?.len() < 40_000_000, "Maksimal 40 MB");
    let (w, h) = image::image_dimensions(path)?;
    ensure!(
        u64::from(w) * u64::from(h) <= 24_000_000,
        "Maksimal 24 megapiksel"
    );
    let img = image::open(path)?;
    let mut c = Cursor::new(Vec::new());
    img.write_to(
        &mut c,
        match fmt {
            "jpg" | "pdf" => image::ImageFormat::Jpeg,
            "bmp" => image::ImageFormat::Bmp,
            _ => image::ImageFormat::Png,
        },
    )?;
    let b = c.into_inner();
    match fmt{
 "svg"=>Ok(format!("<svg xmlns='http://www.w3.org/2000/svg' width='{w}' height='{h}'><image width='{w}' height='{h}' href='data:image/png;base64,{}'/></svg>",base64::engine::general_purpose::STANDARD.encode(b)).into_bytes()),
 "pdf"=>{let scale=(555.0/w as f64).min(802.0/h as f64);let (x,y)=(w as f64*scale,h as f64*scale);
 let obj=[format!("<< /Type /XObject /Subtype /Image /Width {w} /Height {h} /BitsPerComponent 8 /ColorSpace /DeviceRGB /Filter /DCTDecode /Length {} >>\nstream\n",b.len()).as_bytes(),&b,b"\nendstream"].concat();
 Ok(pdf(vec![format!("q {x:.2} 0 0 {y:.2} {:.2} {:.2} cm /Image1 Do Q",(595.-x)/2.,(842.-y)/2.).into_bytes()],obj,true))}
 _=>Ok(b)
 }
}
pub fn search(root: PathBuf, query: &str, stop: Arc<AtomicBool>) -> Vec<PathBuf> {
    let query = query.trim().to_lowercase();
    let mut found = vec![];
    if query.is_empty() {
        return found;
    }
    let mut queue = vec![(root, 0)];
    while let Some((path, depth)) = queue.pop() {
        let Ok(dir) = fs::read_dir(path) else {
            continue;
        };
        for f in dir.flatten() {
            if stop.load(Ordering::Relaxed) || found.len() >= 60 {
                return found;
            }
            let Ok(ty) = f.file_type() else { continue };
            if ty.is_symlink() {
                continue;
            }
            #[cfg(windows)]
            {
                use std::os::windows::fs::MetadataExt;
                if f.metadata()
                    .map(|m| m.file_attributes() & 0x406 != 0)
                    .unwrap_or(true)
                {
                    continue;
                }
            }
            let name = f.file_name().to_string_lossy().to_lowercase();
            if name.starts_with('.') {
                continue;
            }
            if name.contains(&query) {
                found.push(f.path())
            }
            if ty.is_dir() && depth < 24 {
                queue.push((f.path(), depth + 1))
            }
        }
    }
    found
}
