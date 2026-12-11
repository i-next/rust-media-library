use anyhow::{anyhow, Result};
use fast_image_resize::{
    images::Image as FirImage, FilterType, PixelType, ResizeAlg, ResizeOptions, Resizer,
};
use image::{imageops, RgbImage};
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

    // --- Décodage réduit ---
    let mut decompressor = Decompressor::new()?;
    let header = decompressor.read_header(&data)?;
    let (src_w, src_h) = (header.width, header.height);

    // Dimension source qui deviendra la hauteur après rotation EXIF
    let tall_axis = if swapped { src_w } else { src_h };

    // Plus forte réduction qui garde au moins 320 px sur cet axe
    let scale = [
        ScalingFactor::new(1, 8),
        ScalingFactor::new(1, 4),
        ScalingFactor::new(1, 2),
        ScalingFactor::new(1, 1),
    ]
    .into_iter()
    .find(|s| s.scale(tall_axis) >= THUMB_HEIGHT as usize)
    .unwrap_or(ScalingFactor::new(1, 1));

    decompressor.set_scaling_factor(scale)?;
    let (dec_w, dec_h) = (scale.scale(src_w), scale.scale(src_h));

    let mut pixels = vec![0u8; dec_w * dec_h * 3];
    decompressor.decompress(
        &data,
        TjImage {
            pixels: &mut pixels[..],
            width: dec_w,
            pitch: dec_w * 3,
            height: dec_h,
            format: PixelFormat::RGB,
        },
    )?;

    // --- Resize final (avant rotation) ---
    let (dst_w, dst_h) = if swapped {
        (
            THUMB_HEIGHT,
            ((src_h as f64) * THUMB_HEIGHT as f64 / src_w as f64).round().max(1.0) as u32,
        )
    } else {
        (
            ((src_w as f64) * THUMB_HEIGHT as f64 / src_h as f64).round().max(1.0) as u32,
            THUMB_HEIGHT,
        )
    };

    let src_img = FirImage::from_vec_u8(dec_w as u32, dec_h as u32, pixels, PixelType::U8x3)?;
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

    println!("Miniature enregistrée : {}", thumbnail_path.display());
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
