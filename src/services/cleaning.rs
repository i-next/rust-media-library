//! Nettoyage des poussières et rayures sur des scans de négatifs N&B déjà inversés en positif.
//!
//! Dépendances (Cargo.toml) :
//!   image = "0.25"
//!   imageproc = "0.25"
//!
//! Principe :
//!   1. détection : écart entre l'image et un filtre médian, puis tri des taches par forme
//!      (petites taches compactes = poussières, taches fines et longues = rayures/cheveux) ;
//!   2. rebouchage : remplissage « en pelure d'oignon » par la médiane des voisins sains,
//!      fait en 16 bits pour ne pas dégrader les scans haute définition.

use image::{DynamicImage, GrayImage, ImageBuffer, ImageError, Luma};
use imageproc::distance_transform::Norm;
use imageproc::filter::median_filter;
use imageproc::morphology::dilate;
use imageproc::region_labelling::{connected_components, Connectivity};
use std::path::Path;

type Gray16 = ImageBuffer<Luma<u16>, Vec<u16>>;

#[derive(Debug, Clone)]
pub struct CleanParams {
    /// Rayon du filtre médian de référence. Doit dépasser le rayon des plus grosses poussières
    /// (à adapter à la résolution du scan).
    pub median_radius: u32,
    /// Écart minimal (0-255) au-dessus du médian pour un défaut clair.
    /// Sur un négatif N&B inversé, poussières et cheveux ressortent en blanc.
    pub bright_threshold: u8,
    /// Écart minimal sous le médian pour un défaut sombre (rayure dans l'émulsion).
    /// None = désactivé : plus risqué, car beaucoup de vrais détails sont sombres et fins.
    pub dark_threshold: Option<u8>,
    /// Surface min/max (px) d'une tache compacte traitée comme poussière.
    /// Le minimum évite de « lisser » le grain argentique.
    pub min_spot_area: u32,
    pub max_spot_area: u32,
    /// Longueur min (px) et épaisseur moyenne max (px) d'un défaut allongé (rayure, cheveu).
    pub min_line_length: u32,
    pub max_line_width: f32,
    /// Marge ajoutée autour de chaque défaut avant rebouchage (halo des poussières).
    pub dilate_px: u8,
    /// Rayon de la fenêtre de voisins utilisée pour le rebouchage.
    pub fill_radius: i32,
}

impl Default for CleanParams {
    fn default() -> Self {
        Self {
            median_radius: 4,
            bright_threshold: 25,
            dark_threshold: None,
            min_spot_area: 3,
            max_spot_area: 400,
            min_line_length: 30,
            max_line_width: 4.0,
            dilate_px: 1,
            fill_radius: 2,
        }
    }
}

/// Renvoie un masque (255 = défaut à reboucher).
pub fn detect_defects(gray: &GrayImage, p: &CleanParams) -> GrayImage {
    let (w, h) = gray.dimensions();
    let med = median_filter(gray, p.median_radius, p.median_radius);

    // 1. Pixels qui s'écartent nettement de leur voisinage
    let mut raw = GrayImage::new(w, h);
    for (x, y, px) in raw.enumerate_pixels_mut() {
        let v = gray.get_pixel(x, y)[0] as i16;
        let m = med.get_pixel(x, y)[0] as i16;
        let bright = v - m >= p.bright_threshold as i16;
        let dark = p.dark_threshold.map_or(false, |t| m - v >= t as i16);
        if bright || dark {
            *px = Luma([255]);
        }
    }

    // 2. Statistiques par tache : surface et boîte englobante
    let labels = connected_components(&raw, Connectivity::Eight, Luma([0u8]));
    let n = labels.pixels().map(|l| l[0]).max().unwrap_or(0) as usize;
    // (surface, x0, y0, x1, y1)
    let mut stats = vec![(0u32, u32::MAX, u32::MAX, 0u32, 0u32); n + 1];
    for (x, y, l) in labels.enumerate_pixels() {
        let l = l[0] as usize;
        if l == 0 {
            continue;
        }
        let s = &mut stats[l];
        s.0 += 1;
        s.1 = s.1.min(x);
        s.2 = s.2.min(y);
        s.3 = s.3.max(x);
        s.4 = s.4.max(y);
    }

    // 3. On ne garde que les formes typiques des défauts
    let keep: Vec<bool> = stats
        .iter()
        .map(|&(area, x0, y0, x1, y1)| {
            if area == 0 {
                return false;
            }
            let length = (x1 - x0 + 1).max(y1 - y0 + 1);
            let spot = area >= p.min_spot_area && area <= p.max_spot_area;
            let line = length >= p.min_line_length
                && (area as f32 / length as f32) <= p.max_line_width;
            spot || line
        })
        .collect();

    let mut mask = GrayImage::new(w, h);
    for (x, y, l) in labels.enumerate_pixels() {
        if keep[l[0] as usize] {
            mask.put_pixel(x, y, Luma([255]));
        }
    }

    if p.dilate_px > 0 {
        dilate(&mask, Norm::LInf, p.dilate_px)
    } else {
        mask
    }
}

/// Rebouche les pixels masqués de l'extérieur vers l'intérieur,
/// chacun par la médiane de ses voisins sains.
pub fn inpaint(img: &mut Gray16, mask: &GrayImage, radius: i32) {
    let (w, h) = img.dimensions();
    let idx = |x: u32, y: u32| (y * w + x) as usize;
    let mut todo: Vec<bool> = mask.pixels().map(|p| p[0] > 0).collect();
    let mut remaining: Vec<(u32, u32)> = mask
        .enumerate_pixels()
        .filter(|(_, _, p)| p[0] > 0)
        .map(|(x, y, _)| (x, y))
        .collect();
    let mut buf: Vec<u16> = Vec::with_capacity(((2 * radius + 1) * (2 * radius + 1)) as usize);

    while !remaining.is_empty() {
        let mut filled = Vec::new();
        let mut next = Vec::new();

        for &(x, y) in &remaining {
            buf.clear();
            for dy in -radius..=radius {
                for dx in -radius..=radius {
                    let nx = x as i32 + dx;
                    let ny = y as i32 + dy;
                    if nx < 0 || ny < 0 || nx >= w as i32 || ny >= h as i32 {
                        continue;
                    }
                    let (nx, ny) = (nx as u32, ny as u32);
                    if !todo[idx(nx, ny)] {
                        buf.push(img.get_pixel(nx, ny)[0]);
                    }
                }
            }
            if buf.len() >= 3 {
                let mid = buf.len() / 2;
                let (_, m, _) = buf.select_nth_unstable(mid);
                filled.push((x, y, *m));
            } else {
                next.push((x, y)); // pas encore assez de voisins sains : passe suivante
            }
        }

        if filled.is_empty() {
            break; // sécurité : masque couvrant toute une zone sans voisin sain
        }
        // Mise à jour après la passe, pour que chaque couche se base sur la précédente
        for (x, y, v) in filled {
            img.put_pixel(x, y, Luma([v]));
            todo[idx(x, y)] = false;
        }
        remaining = next;
    }
}

/// Nettoie un fichier. Ne jamais écrire par-dessus le scan original.
/// `mask_out` permet d'enregistrer le masque pour régler les paramètres.
/// Renvoie le nombre de pixels corrigés.
pub fn clean_file(
    input: &Path,
    output: &Path,
    mask_out: Option<&Path>,
    p: &CleanParams,
) -> Result<u64, ImageError> {
    let img = image::open(input)?;

    let mask = detect_defects(&img.to_luma8(), p);
    if let Some(mp) = mask_out {
        mask.save(mp)?;
    }

    let mut gray16 = img.to_luma16();
    inpaint(&mut gray16, &mask, p.fill_radius);

    let out = DynamicImage::ImageLuma16(gray16);
    let is_jpeg = output
        .extension()
        .and_then(|e| e.to_str())
        .map_or(false, |e| e.eq_ignore_ascii_case("jpg") || e.eq_ignore_ascii_case("jpeg"));
    if is_jpeg {
        out.to_luma8().save(output)?; // le JPEG ne supporte pas le 16 bits
    } else {
        out.save(output)?; // PNG / TIFF : 16 bits conservés
    }

    Ok(mask.pixels().filter(|px| px[0] > 0).count() as u64)
}
