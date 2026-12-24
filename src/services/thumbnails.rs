use anyhow::{anyhow, Result};
use fast_image_resize::{
    images::Image as FirImage, FilterType, PixelType, ResizeAlg, ResizeOptions, Resizer,
};
use image::{imageops, ImageFormat, ImageReader, Rgb, RgbImage};
use std::{fs, io::Cursor, path::Path};
use turbojpeg::{Compressor, Decompressor, Image as TjImage, PixelFormat, ScalingFactor, Subsamp};

use crate::services::storage_service;

const THUMB_HEIGHT: u32 = 320;
const JPEG_QUALITY: i32 = 80;

fn read_exif_orientation(data: &[u8]) -> u32 {
    exif::Reader::new()
        .read_from_container(&mut Cursor::new(data))
        .ok()
        .and_then(|e| {
            e.get_field(exif::Tag::Orientation, exif::In::PRIMARY)
                .and_then(|f| f.value.get_uint(0))
        })
        .unwrap_or(1)
}

fn apply_orientation(img: RgbImage, orientation: u32) -> RgbImage {
    match orientation {
        2 => imageops::flip_horizontal(&img),
        3 => imageops::rotate180(&img),
        4 => imageops::flip_vertical(&img),
        5 => imageops::flip_horizontal(&imageops::rotate90(&img)),
        6 => imageops::rotate90(&img),
        7 => imageops::flip_horizontal(&imageops::rotate270(&img)),
        8 => imageops::rotate270(&img),
        _ => img,
    }
}

fn decode_jpeg(data: &[u8], swapped: bool) -> Result<RgbImage> {
    let mut decompressor = Decompressor::new()?;
    let header = decompressor.read_header(data)?;
    let tall_axis = if swapped { header.width } else { header.height };

    let scale = [
        ScalingFactor::new(1, 8),
        ScalingFactor::new(1, 4),
        ScalingFactor::new(1, 2),
    ]
    .into_iter()
    .find(|s| s.scale(tall_axis) >= THUMB_HEIGHT as usize)
    .unwrap_or(ScalingFactor::new(1, 1));

    decompressor.set_scaling_factor(scale)?;
    let (w, h) = (scale.scale(header.width), scale.scale(header.height));

    let mut pixels = vec![0u8; w * h * 3];
    decompressor.decompress(
        data,
        TjImage {
            pixels: &mut pixels[..],
            width: w,
            pitch: w * 3,
            height: h,
            format: PixelFormat::RGB,
        },
    )?;

    RgbImage::from_raw(w as u32, h as u32, pixels).ok_or_else(|| anyhow!("buffer JPEG invalide"))
}

/// Autres formats : PNG, GIF, WebP, BMP, TIFF, ICO, TGA, etc.
fn decode_other(path: &Path) -> Result<RgbImage> {
    let img = ImageReader::open(path)?.with_guessed_format()?.decode()?;

    if !img.color().has_alpha() {
        return Ok(img.into_rgb8());
    }

    // Transparence : fond blanc, car le JPEG n'a pas de canal alpha
    let rgba = img.into_rgba8();
    Ok(RgbImage::from_fn(rgba.width(), rgba.height(), |x, y| {
        let [r, g, b, a] = rgba.get_pixel(x, y).0;
        let mix = |c: u8| ((c as u32 * a as u32 + 255 * (255 - a as u32)) / 255) as u8;
        Rgb([mix(r), mix(g), mix(b)])
    }))
}

pub fn generate_thumbnail(image_path: &str) -> Result<String> {
    let source = Path::new(image_path);
    let thumbnail_path = storage_service::image_thumbnail_path(image_path);

    if thumbnail_path.exists() {
        return Ok(thumbnail_path.to_string_lossy().to_string());
    }
    storage_service::ensure_parent(&thumbnail_path)?;

    let data = fs::read(source)?;
    let orientation = read_exif_orientation(&data);
    let swapped = (5..=8).contains(&orientation);

    let decoded = match image::guess_format(&data) {
        // Repli sur `image` si turbojpeg échoue (JPEG CMJN, par exemple)
        Ok(ImageFormat::Jpeg) => {
            decode_jpeg(&data, swapped).or_else(|_| decode_other(source))?
        }
        _ => decode_other(source)?,
    };

    // --- Resize final (avant rotation) ---
    let (w, h) = decoded.dimensions();
    let tall_axis = if swapped { w } else { h };
    let ratio = THUMB_HEIGHT as f64 / tall_axis as f64;
    let dst_w = (w as f64 * ratio).round().max(1.0) as u32;
    let dst_h = (h as f64 * ratio).round().max(1.0) as u32;

    let src_img = FirImage::from_vec_u8(w, h, decoded.into_raw(), PixelType::U8x3)?;
    let mut dst_img = FirImage::new(dst_w, dst_h, PixelType::U8x3);
    Resizer::new().resize(
        &src_img,
        &mut dst_img,
        &ResizeOptions::new().resize_alg(ResizeAlg::Convolution(FilterType::Bilinear)),
    )?;

    // --- Rotation EXIF sur la petite image ---
    let rgb = RgbImage::from_raw(dst_w, dst_h, dst_img.into_vec())
        .ok_or_else(|| anyhow!("buffer miniature invalide"))?;
    let rgb = apply_orientation(rgb, orientation);

    // --- Encodage JPEG via turbojpeg ---
    let mut compressor = Compressor::new()?;
    compressor.set_quality(JPEG_QUALITY)?;
    compressor.set_subsamp(Subsamp::Sub2x2)?;
    let jpeg = compressor.compress_to_vec(TjImage {
        pixels: rgb.as_raw().as_slice(),
        width: rgb.width() as usize,
        pitch: rgb.width() as usize * 3,
        height: rgb.height() as usize,
        format: PixelFormat::RGB,
    })?;
    fs::write(&thumbnail_path, jpeg)?;

    Ok(thumbnail_path.to_string_lossy().to_string())
}



/* use anyhow::Result;
use fast_image_resize::{
    images::Image, FilterType, PixelType, ResizeAlg, ResizeOptions, Resizer,
};
use image::{
    codecs::jpeg::JpegEncoder, metadata::Orientation, DynamicImage, ExtendedColorType,
    ImageDecoder, ImageReader, RgbImage,
};
use std::{fs::File, io::BufWriter, path::Path};

use crate::services::storage_service;

const THUMB_HEIGHT: u32 = 320;
const JPEG_QUALITY: u8 = 80;

pub fn generate_thumbnail(image_path: &str) -> Result<String> {
    let source = Path::new(image_path);
    let thumbnail_path = storage_service::image_thumbnail_path(image_path);

    // On teste l'existence avant tout le reste
    if thumbnail_path.exists() {
        return Ok(thumbnail_path.to_string_lossy().to_string());
    }
    storage_service::ensure_parent(&thumbnail_path)?;

    // Décodage + lecture de l'orientation EXIF
    let mut decoder = ImageReader::open(source)?
        .with_guessed_format()?
        .into_decoder()?;
    let orientation = decoder.orientation()?;
    let rgb: RgbImage = DynamicImage::from_decoder(decoder)?.into_rgb8();
    let (w, h) = rgb.dimensions();

    // Si l'orientation échange largeur/hauteur (portrait), on vise 320 px
    // sur le côté qui deviendra la hauteur après rotation
    let swapped = matches!(
        orientation,
        Orientation::Rotate90
            | Orientation::Rotate270
            | Orientation::Rotate90FlipH
            | Orientation::Rotate270FlipH
    );
    let (dst_w, dst_h) = if swapped {
        (THUMB_HEIGHT, ((h as f64) * THUMB_HEIGHT as f64 / w as f64).round().max(1.0) as u32)
    } else {
        (((w as f64) * THUMB_HEIGHT as f64 / h as f64).round().max(1.0) as u32, THUMB_HEIGHT)
    };

    // Redimensionnement SIMD
    let src_img = Image::from_vec_u8(w, h, rgb.into_raw(), PixelType::U8x3)?;
    let mut dst_img = Image::new(dst_w, dst_h, PixelType::U8x3);
    Resizer::new().resize(
        &src_img,
        &mut dst_img,
        &ResizeOptions::new().resize_alg(ResizeAlg::Convolution(FilterType::Bilinear)),
    )?;

    // Rotation appliquée sur la petite image (bon marché)
    let mut thumb = DynamicImage::ImageRgb8(
        RgbImage::from_raw(dst_w, dst_h, dst_img.into_vec())
            .ok_or_else(|| anyhow::anyhow!("buffer miniature invalide"))?,
    );
    thumb.apply_orientation(orientation);

    // Encodage JPEG qualité 80
    let writer = BufWriter::new(File::create(&thumbnail_path)?);
    let mut encoder = JpegEncoder::new_with_quality(writer, JPEG_QUALITY);
    let rgb_thumb = thumb.to_rgb8();
    encoder.encode(
        rgb_thumb.as_raw(),
        rgb_thumb.width(),
        rgb_thumb.height(),
        ExtendedColorType::Rgb8,
    )?;

    println!("Miniature enregistrée : {}", thumbnail_path.display());

    Ok(thumbnail_path.to_string_lossy().to_string())
} */


/* use anyhow::Result;
use image::imageops::FilterType;
use std::path::Path;

use crate::services::storage_service;

pub fn generate_thumbnail(
    image_path: &str,
) -> Result<String> {

    let source =
        Path::new(image_path);

    let thumbnail_path =
        storage_service::image_thumbnail_path(
            image_path
    );
    storage_service::ensure_parent(
        &thumbnail_path
    )?;

    if thumbnail_path.exists() {

        return Ok(
            thumbnail_path
                .to_string_lossy()
                .to_string()
        );
    }

    let img =
        image::open(source)?;

    let new_width = img.width() * 320 / img.height();
    let thumb = img.resize(new_width, 320, FilterType::Triangle);


    thumb.save(
        &thumbnail_path
    )?;

    println!(
        "Miniature enregistrée : {}",
        thumbnail_path.display()
    );

    Ok(
        thumbnail_path
            .to_string_lossy()
            .to_string()
    )
} */
