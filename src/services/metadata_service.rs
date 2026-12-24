use anyhow::{anyhow, Result};
use chrono::{DateTime, Local};
use image::ImageFormat;
use std::{fs, io::Cursor, path::Path, time::SystemTime};

const XMP_HEADER: &[u8] = b"http://ns.adobe.com/xap/1.0/\0";

#[derive(Debug, Clone, PartialEq)]
pub struct ExifGroup {
    pub name: String,
    pub entries: Vec<(String, String)>,
}

#[derive(Debug, Clone, Default)]
pub struct ImageMetadata {
    pub format: String,
    pub width: u32,
    pub height: u32,
    pub gps: Option<(f64, f64)>, // latitude, longitude décimales
    pub groups: Vec<ExifGroup>,  // File, Composite, PNG/JPEG, EXIF, GPS, XMP
}

// ---------- utilitaires ----------

fn push(groups: &mut Vec<ExifGroup>, group: &str, key: &str, value: impl Into<String>) {
    let entry = (key.to_string(), value.into());
    match groups.iter_mut().find(|g| g.name == group) {
        Some(g) => g.entries.push(entry),
        None => groups.push(ExifGroup {
            name: group.to_string(),
            entries: vec![entry],
        }),
    }
}

fn fmt_time(t: SystemTime) -> String {
    DateTime::<Local>::from(t)
        .format("%Y-%m-%d %H:%M:%S%:z")
        .to_string()
}

fn fmt_size(bytes: u64) -> String {
    match bytes {
        b if b < 1024 => format!("{b} bytes"),
        b if b < 1024 * 1024 => format!("{:.0} kB", b as f64 / 1024.0),
        b => format!("{:.1} MB", b as f64 / 1_048_576.0),
    }
}

/// "ISOSpeedRatings" -> "ISO Speed Ratings"
fn humanize(tag: &str) -> String {
    let chars: Vec<char> = tag.chars().collect();
    let mut out = String::new();
    for (i, &c) in chars.iter().enumerate() {
        if i > 0 && c.is_uppercase() {
            let prev = chars[i - 1];
            let next_lower = chars.get(i + 1).is_some_and(|n| n.is_lowercase());
            if prev.is_lowercase()
                || prev.is_ascii_digit()
                || (prev.is_uppercase() && next_lower)
            {
                out.push(' ');
            }
        }
        out.push(c);
    }
    out
}

// ---------- point d'entrée ----------

/// Fonction synchrone : à appeler dans spawn_blocking
pub fn read_image_metadata(path: &Path) -> Result<ImageMetadata> {
    let data = fs::read(path)?;
    let format = image::guess_format(&data)?;
    let (width, height) = image::ImageReader::new(Cursor::new(&data))
        .with_guessed_format()?
        .into_dimensions()?;

    let mut meta = ImageMetadata {
        format: format!("{format:?}"),
        width,
        height,
        ..Default::default()
    };
    let groups = &mut meta.groups;

    // --- File ---
    let fs_meta = fs::metadata(path)?;
    push(groups, "File", "File Name",
         path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default());
    push(groups, "File", "Directory",
         path.parent().map(|p| p.display().to_string()).unwrap_or_default());
    push(groups, "File", "File Size", fmt_size(fs_meta.len()));
    if let Ok(t) = fs_meta.modified() {
        push(groups, "File", "File Modification Date/Time", fmt_time(t));
    }
    if let Ok(t) = fs_meta.accessed() {
        push(groups, "File", "File Access Date/Time", fmt_time(t));
    }
    if let Ok(t) = fs_meta.created() {
        push(groups, "File", "File Creation Date/Time", fmt_time(t));
    }
    push(groups, "File", "File Type", format!("{format:?}").to_uppercase());
    push(groups, "File", "MIME Type", format.to_mime_type());

    // --- Composite ---
    push(groups, "Composite", "Image Size", format!("{width}x{height}"));
    push(groups, "Composite", "Megapixels",
         format!("{:.3}", (width as f64 * height as f64) / 1_000_000.0));

    // --- Spécifique au format ---
    match format {
        ImageFormat::Png => read_png(&data, groups),
        ImageFormat::Jpeg => read_jpeg(&data, width, height, groups),
        _ => return Err(anyhow!("format non géré : {format:?}")),
    }

    // --- EXIF (JPEG, et PNG avec bloc eXIf) ---
    meta.gps = read_exif(&data, &mut meta.groups);

    Ok(meta)
}

// ---------- PNG ----------

fn read_png(data: &[u8], groups: &mut Vec<ExifGroup>) {
    let Ok(reader) = png::Decoder::new(Cursor::new(data)).read_info() else {
        return;
    };
    let info = reader.info();

    push(groups, "PNG", "Image Width", info.width.to_string());
    push(groups, "PNG", "Image Height", info.height.to_string());
    push(groups, "PNG", "Bit Depth", (info.bit_depth as u8).to_string());
    push(groups, "PNG", "Color Type", match info.color_type {
        png::ColorType::Grayscale => "Grayscale",
        png::ColorType::Rgb => "RGB",
        png::ColorType::Indexed => "Palette",
        png::ColorType::GrayscaleAlpha => "Grayscale with Alpha",
        png::ColorType::Rgba => "RGB with Alpha",
    });
    push(groups, "PNG", "Compression", "Deflate/Inflate");
    push(groups, "PNG", "Filter", "Adaptive");
    push(groups, "PNG", "Interlace",
         if info.interlaced { "Adam7 Interlaced" } else { "Noninterlaced" });
    if info.icc_profile.is_some() {
        push(groups, "PNG", "Profile ICC", "présent");
    }

    // Prompt et Workflow de ComfyUI sont ici, sans troncature
    for t in &info.uncompressed_latin1_text {
        push(groups, "PNG", &humanize(&t.keyword), t.text.clone());
    }
    for t in &info.compressed_latin1_text {
        if let Ok(text) = t.get_text() {
            push(groups, "PNG", &humanize(&t.keyword), text);
        }
    }
    for t in &info.utf8_text {
        if let Ok(text) = t.get_text() {
            push(groups, "PNG", &humanize(&t.keyword), text);
        }
    }
}

// ---------- JPEG ----------

fn read_jpeg(data: &[u8], width: u32, height: u32, groups: &mut Vec<ExifGroup>) {
    push(groups, "JPEG", "Image Width", width.to_string());
    push(groups, "JPEG", "Image Height", height.to_string());

    let mut i = 2; // après le marqueur SOI
    while i + 4 <= data.len() && data[i] == 0xFF {
        let marker = data[i + 1];
        if marker == 0xFF {
            i += 1;
            continue;
        }
        if marker == 0xDA || marker == 0xD9 {
            break; // début des pixels ou fin de fichier
        }
        if marker == 0x01 || (0xD0..=0xD7).contains(&marker) {
            i += 2;
            continue;
        }
        let len = u16::from_be_bytes([data[i + 2], data[i + 3]]) as usize;
        let end = i + 2 + len;
        if len < 2 || end > data.len() {
            break;
        }
        let seg = &data[i + 4..end];

        match marker {
            0xC0..=0xC3 if seg.len() >= 6 => {
                push(groups, "JPEG", "Bits Per Sample", seg[0].to_string());
                push(groups, "JPEG", "Color Components", seg[5].to_string());
                push(groups, "JPEG", "Encoding Process", match marker {
                    0xC0 => "Baseline DCT",
                    0xC1 => "Extended sequential DCT",
                    0xC2 => "Progressive DCT",
                    _ => "Lossless",
                });
            }
            0xFE => push(groups, "JPEG", "Comment", String::from_utf8_lossy(seg).to_string()),
            0xE1 if seg.starts_with(XMP_HEADER) => push(
                groups,
                "XMP",
                "XMP Packet",
                String::from_utf8_lossy(&seg[XMP_HEADER.len()..]).to_string(),
            ),
            0xE2 if seg.starts_with(b"ICC_PROFILE\0") => {
                push(groups, "JPEG", "Profile ICC", "présent")
            }
            _ => {}
        }
        i = end;
    }
}

// ---------- EXIF ----------

fn read_exif(data: &[u8], groups: &mut Vec<ExifGroup>) -> Option<(f64, f64)> {
    let exif = exif::Reader::new()
        .read_from_container(&mut Cursor::new(data))
        .ok()?;

    for f in exif.fields() {
        if f.ifd_num == exif::In::THUMBNAIL || f.tag == exif::Tag::MakerNote {
            continue;
        }
        let group = match f.tag.context() {
            exif::Context::Gps => "GPS",
            exif::Context::Interop => "Interop",
            _ => "EXIF",
        };
        let value = f.display_value().with_unit(&exif).to_string();
        push(groups, group, &humanize(&f.tag.to_string()), value);
    }

    let lat = gps_coord(&exif, exif::Tag::GPSLatitude, exif::Tag::GPSLatitudeRef);
    let lon = gps_coord(&exif, exif::Tag::GPSLongitude, exif::Tag::GPSLongitudeRef);
    lat.zip(lon)
}

fn gps_coord(exif: &exif::Exif, coord: exif::Tag, reference: exif::Tag) -> Option<f64> {
    let field = exif.get_field(coord, exif::In::PRIMARY)?;
    let exif::Value::Rational(v) = &field.value else {
        return None;
    };
    if v.len() < 3 {
        return None;
    }
    let degrees = v[0].to_f64() + v[1].to_f64() / 60.0 + v[2].to_f64() / 3600.0;
    let r = exif
        .get_field(reference, exif::In::PRIMARY)?
        .display_value()
        .to_string();
    Some(if r.contains('S') || r.contains('W') { -degrees } else { degrees })
}