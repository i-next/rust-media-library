use ab_glyph::{point, Font, FontVec, PxScale, ScaleFont};
use anyhow::{anyhow, bail, Context, Result};
use image::{imageops, Rgb, RgbImage};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};
use crate::database::sqlite;
use crate::services::{storage_service, library_service::human_size};
use sqlx::SqlitePool;

const COLS: u32 = 4;
const CELL_W: u32 = 320; // largeur d'une vignette de la planche
const GAP: u32 = 6;
const PAD: u32 = 10; // marge intérieure du bandeau
const WORKERS: usize = 4; // extractions ffmpeg en parallèle
const SHORT_VIDEO_SECS: f64 = 300.0; // en dessous : 16 images, sinon 32
const FONT_SIZE: f32 = 15.0;

const BG: Rgb<u8> = Rgb([17, 17, 17]);
const BANNER_BG: Rgb<u8> = Rgb([32, 32, 32]);
const PLACEHOLDER: Rgb<u8> = Rgb([48, 48, 48]);

struct VideoInfo {
    duration: f64,
    width: u32,
    height: u32,
}

/// Lance un programme sans ouvrir de fenêtre de console (application graphique Windows).
fn command(program: &str) -> Command {
    let mut cmd = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    cmd
}

fn probe(video: &str) -> Result<VideoInfo> {
    let out = command("ffprobe")
        .args(["-v", "error", "-select_streams", "v:0"])
        .args([
            "-show_entries",
            "stream=width,height,duration:stream_side_data=rotation:format=duration",
        ])
        .args(["-of", "json", video])
        .stdin(Stdio::null())
        .output()
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                anyhow!("ffprobe est introuvable (absent du PATH)")
            } else {
                anyhow!("lancement d'ffprobe : {e}")
            }
        })?;

    if !out.status.success() {
        bail!("ffprobe a échoué : {}", String::from_utf8_lossy(&out.stderr).trim());
    }

    let v: serde_json::Value =
        serde_json::from_slice(&out.stdout).context("réponse d'ffprobe illisible")?;
    let stream = &v["streams"][0];
    let parse = |x: &serde_json::Value| x.as_str().and_then(|s| s.parse::<f64>().ok());

    let duration = parse(&v["format"]["duration"])
        .or_else(|| parse(&stream["duration"]))
        .filter(|d| *d > 0.0)
        .ok_or_else(|| anyhow!("durée de la vidéo introuvable"))?;

    let mut width = stream["width"].as_u64().unwrap_or(0) as u32;
    let mut height = stream["height"].as_u64().unwrap_or(0) as u32;
    if width == 0 || height == 0 {
        bail!("résolution de la vidéo introuvable");
    }
    // Vidéos de téléphone : la rotation est dans les métadonnées
    let rotation = stream["side_data_list"][0]["rotation"].as_i64().unwrap_or(0);
    if rotation.abs() % 180 == 90 {
        std::mem::swap(&mut width, &mut height);
    }

    Ok(VideoInfo { duration, width, height })
}

/// Extrait une image à l'instant `at` (secondes), réduite à CELL_W de large.
fn extract_frame(video: &str, at: f64) -> Option<RgbImage> {
    let out = command("ffmpeg")
        .args(["-hide_banner", "-nostdin", "-loglevel", "error"])
        .args(["-ss", &format!("{at:.3}")])
        .args(["-i", video])
        .args(["-frames:v", "1", "-an", "-sn"])
        .args(["-vf", &format!("scale={CELL_W}:-2")])
        .args(["-q:v", "3", "-f", "image2pipe", "-c:v", "mjpeg", "pipe:1"])
        .stdin(Stdio::null())
        .output()
        .ok()?;

    if !out.status.success() || out.stdout.is_empty() {
        eprintln!("planche contact : image à {at:.1} s : {}", String::from_utf8_lossy(&out.stderr).trim());
        return None;
    }
    image::load_from_memory(&out.stdout).ok().map(|i| i.to_rgb8())
}

fn extract_frames(video: &str, times: &[f64]) -> Vec<Option<RgbImage>> {
    let results: Mutex<Vec<Option<RgbImage>>> = Mutex::new(vec![None; times.len()]);
    let next = AtomicUsize::new(0);

    std::thread::scope(|s| {
        for _ in 0..WORKERS.min(times.len()) {
            s.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= times.len() {
                    break;
                }
                let frame = extract_frame(video, times[i]);
                results.lock().unwrap()[i] = frame;
            });
        }
    });

    results.into_inner().unwrap()
}

// ---------- Texte du bandeau ----------

fn font() -> Result<&'static FontVec> {
    static FONT: OnceLock<Option<FontVec>> = OnceLock::new();
    FONT.get_or_init(|| {
        let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".to_string());
        for name in ["segoeui.ttf", "arial.ttf", "tahoma.ttf"] {
            let p = Path::new(&windir).join("Fonts").join(name);
            if let Ok(bytes) = std::fs::read(p) {
                if let Ok(f) = FontVec::try_from_vec(bytes) {
                    return Some(f);
                }
            }
        }
        None
    })
        .as_ref()
        .ok_or_else(|| anyhow!("aucune police système trouvée (Segoe UI, Arial) pour le bandeau"))
}

/// Coupe le texte en lignes de largeur maximale `max_w` (coupure au caractère : les chemins n'ont pas toujours d'espaces).
fn wrap_text(font: &FontVec, size: f32, text: &str, max_w: f32, max_lines: usize) -> Vec<String> {
    let scaled = font.as_scaled(PxScale::from(size));
    let mut lines = Vec::new();
    let mut cur = String::new();
    let mut w = 0.0;

    for ch in text.chars() {
        let adv = scaled.h_advance(font.glyph_id(ch));
        if w + adv > max_w && !cur.is_empty() {
            lines.push(std::mem::take(&mut cur));
            w = 0.0;
        }
        cur.push(ch);
        w += adv;
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    if lines.len() > max_lines {
        lines.truncate(max_lines);
        if let Some(last) = lines.last_mut() {
            last.pop();
            last.push('…');
        }
    }
    lines
}

fn draw_text(img: &mut RgbImage, font: &FontVec, size: f32, x: f32, y: f32, color: [u8; 3], text: &str) {
    let scale = PxScale::from(size);
    let scaled = font.as_scaled(scale);
    let baseline = y + scaled.ascent();
    let mut caret = x;
    let mut prev = None;

    for ch in text.chars() {
        let id = font.glyph_id(ch);
        if let Some(p) = prev {
            caret += scaled.kern(p, id);
        }
        let glyph = id.with_scale_and_position(scale, point(caret, baseline));
        caret += scaled.h_advance(id);
        prev = Some(id);

        if let Some(outlined) = font.outline_glyph(glyph) {
            let b = outlined.px_bounds();
            outlined.draw(|gx, gy, cov| {
                let px = b.min.x as i32 + gx as i32;
                let py = b.min.y as i32 + gy as i32;
                if px >= 0 && py >= 0 && (px as u32) < img.width() && (py as u32) < img.height() {
                    let p = img.get_pixel_mut(px as u32, py as u32);
                    for c in 0..3 {
                        p[c] = (p[c] as f32 * (1.0 - cov) + color[c] as f32 * cov) as u8;
                    }
                }
            });
        }
    }
}



fn format_duration(secs: f64) -> String {
    let t = secs.round() as u64;
    format!("{:02}:{:02}:{:02}", t / 3600, (t % 3600) / 60, t % 60)
}

// ---------- Génération ----------

/// Crée la planche contact de la vidéo dans storage/thumbnails et renvoie son chemin.
pub fn generate_contact_sheet(video_path: &str, pool: &SqlitePool) -> Result<String> {
    let info = probe(video_path)?;

    // 16 images sous 5 minutes, 32 au-delà, prises à intervalle régulier
    // (au milieu de chaque tranche : on évite la première image noire et la fin du fichier)
    let n: u32 = if info.duration < SHORT_VIDEO_SECS { 16 } else { 32 };
    let times: Vec<f64> = (0..n)
        .map(|i| info.duration * (i as f64 + 0.5) / n as f64)
        .collect();

    let frames = extract_frames(video_path, &times);
    let cell_h = frames
        .iter()
        .flatten()
        .map(|f| f.height())
        .next()
        .ok_or_else(|| anyhow!("aucune image n'a pu être extraite de la vidéo"))?;

    // Bandeau
    let font = font()?;
    let canvas_w = 2 * GAP + COLS * CELL_W + (COLS - 1) * GAP;
    let size_text = human_size(std::fs::metadata(video_path)?.len() as i64);
    let path_lines = wrap_text(font, FONT_SIZE, video_path, (canvas_w - 2 * PAD) as f32, 3);
    let info_line = format!(
        "Taille : {}     |     Durée : {}     |     Résolution : {}×{}",
        size_text,
        format_duration(info.duration),
        info.width,
        info.height
    );
    let line_h = (FONT_SIZE * 1.4) as u32;
    let banner_h = 2 * PAD + line_h * (path_lines.len() as u32 + 1);

    let rows = n / COLS;
    let canvas_h = banner_h + GAP + rows * cell_h + (rows - 1) * GAP + GAP;
    let mut canvas = RgbImage::from_pixel(canvas_w, canvas_h, BG);

    for y in 0..banner_h {
        for x in 0..canvas_w {
            canvas.put_pixel(x, y, BANNER_BG);
        }
    }
    for (i, line) in path_lines.iter().enumerate() {
        draw_text(&mut canvas, font, FONT_SIZE, PAD as f32, (PAD + i as u32 * line_h) as f32, [235, 235, 235], line);
    }
    draw_text(
        &mut canvas,
        font,
        FONT_SIZE,
        PAD as f32,
        (PAD + path_lines.len() as u32 * line_h) as f32,
        [150, 200, 255],
        &info_line,
    );

    // Grille d'images
    for (i, frame) in frames.iter().enumerate() {
        let col = i as u32 % COLS;
        let row = i as u32 / COLS;
        let x = GAP + col * (CELL_W + GAP);
        let y = banner_h + GAP + row * (cell_h + GAP);
        match frame {
            Some(f) => imageops::overlay(&mut canvas, f, x as i64, y as i64),
            None => {
                for yy in y..y + cell_h {
                    for xx in x..x + CELL_W {
                        canvas.put_pixel(xx, yy, PLACEHOLDER);
                    }
                }
            }
        }
    }

    // Enregistrement dans storage/thumbnails (toujours en JPEG)
    let out = storage_service::thumbnail_path(video_path).with_extension("jpg");
    println!("Thumbnail: {}", out.display());
    if let Some(dir) = out.parent() {
        std::fs::create_dir_all(dir)?;
    }
    canvas
        .save(&out)
        .with_context(|| format!("écriture de {}", out.display()))?;
    /*sqlite::update_thumbnail(pool, &video_path,&out.display());*/
    Ok(out.to_string_lossy().to_string())

}