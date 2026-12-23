use crate::error::BuilderError;
use aniyomi_blueprint::MediaType;
use image::imageops::FilterType;
use image::{DynamicImage, Rgba, RgbaImage};
use std::fs;
use std::path::Path;

const MIPMAP_SIZES: &[(&str, u32)] = &[
    ("mipmap-mdpi", 48),
    ("mipmap-hdpi", 72),
    ("mipmap-xhdpi", 96),
    ("mipmap-xxhdpi", 144),
    ("mipmap-xxxhdpi", 192),
];

pub fn generate_android_icons(
    source_icon: Option<&Path>,
    media_type: MediaType,
    res_dir: &Path,
) -> Result<(), BuilderError> {
    let base_img = load_or_generate_base(source_icon, media_type)?;
    for (folder, size) in MIPMAP_SIZES {
        let dir = res_dir.join(folder);
        fs::create_dir_all(&dir)?;
        let resized = base_img.resize_exact(*size, *size, FilterType::Lanczos3);
        resized.save(dir.join("ic_launcher.png"))?;
    }
    Ok(())
}

pub fn generate_lnreader_icon(
    source_icon: Option<&Path>,
    media_type: MediaType,
    out_path: &Path,
) -> Result<(), BuilderError> {
    generate_square_icon(source_icon, media_type, 96, out_path)
}

pub fn generate_square_icon(
    source_icon: Option<&Path>,
    media_type: MediaType,
    size: u32,
    out_path: &Path,
) -> Result<(), BuilderError> {
    if let Some(parent) = out_path.parent() {
        fs::create_dir_all(parent)?;
    }
    let base_img = load_or_generate_base(source_icon, media_type)?;
    let resized = base_img.resize_exact(size, size, FilterType::Lanczos3);
    resized.save(out_path)?;
    Ok(())
}

fn load_or_generate_base(
    source_icon: Option<&Path>,
    media_type: MediaType,
) -> Result<DynamicImage, BuilderError> {
    if let Some(path) = source_icon {
        if path.is_file() {
            return Ok(image::open(path)?);
        }
    }
    Ok(DynamicImage::ImageRgba8(render_badge_icon(192, media_type)))
}

fn render_badge_icon(size: u32, media_type: MediaType) -> RgbaImage {
    let (r, g, b) = match media_type {
        MediaType::Anime => (99u8, 102u8, 241u8),  // Indigo
        MediaType::Manga => (16u8, 185u8, 129u8),  // Emerald
        MediaType::Novel => (245u8, 158u8, 11u8),  // Amber
    };
    let mut img = RgbaImage::new(size, size);
    let center = (size as f32) / 2.0;
    let radius = (size as f32) * 0.42;
    let corner = (size as f32) * 0.22;

    for y in 0..size {
        for x in 0..size {
            let dx = (x as f32 + 0.5 - center).abs();
            let dy = (y as f32 + 0.5 - center).abs();
            let inner = radius - corner;
            let dist = ((dx - inner).max(0.0).powi(2) + (dy - inner).max(0.0).powi(2)).sqrt();
            if dx <= radius && dy <= radius && dist <= corner + 1.0 {
                let shade = 1.0 - ((y as f32 / size as f32) * 0.22);
                let px = Rgba([
                    ((r as f32) * shade) as u8,
                    ((g as f32) * shade) as u8,
                    ((b as f32) * shade) as u8,
                    255,
                ]);
                img.put_pixel(x, y, px);
            } else {
                img.put_pixel(x, y, Rgba([0, 0, 0, 0]));
            }
        }
    }

    // Crisp inner white ring accent
    let ring_r_outer = (size as f32) * 0.23;
    let ring_r_inner = (size as f32) * 0.16;
    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 + 0.5 - center;
            let dy = y as f32 + 0.5 - center;
            let d = (dx * dx + dy * dy).sqrt();
            if d >= ring_r_inner && d <= ring_r_outer {
                img.put_pixel(x, y, Rgba([255, 255, 255, 235]));
            }
        }
    }

    img
}
