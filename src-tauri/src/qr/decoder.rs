//! Multi-strategy dual-engine QR image decoder (`rqrr` + `rxing`).

use std::io::Cursor;

use image::imageops::{self, FilterType};
use image::{DynamicImage, GrayImage, ImageReader, Luma};
use rxing::common::{GlobalHistogramBinarizer, HybridBinarizer};
use rxing::multi::qrcode::QRCodeMultiReader;
use rxing::multi::MultipleBarcodeReader;
use rxing::qrcode::QRCodeReader;
use rxing::{BinaryBitmap, DecodeHints, Luma8Source, Reader};

use crate::error::{AppError, Result};

/// Decodes the best QR code found in an image file (prioritizing 2FA payloads when multiple QRs exist).
pub fn decode_qr_image(path: &str) -> Result<String> {
    let reader = ImageReader::open(path)?
        .with_guessed_format()
        .map_err(|error| AppError::Import(format!("无法解码图片用于二维码扫描：{error}")))?;
    let image = reader
        .decode()
        .map_err(|error| AppError::Import(format!("无法解码图片用于二维码扫描：{error}")))?;
    decode_qr_dynamic_image(&image)
}

/// Decodes the best QR code found in raw image bytes (e.g. from clipboard paste).
pub fn decode_qr_bytes(bytes: &[u8]) -> Result<String> {
    let reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|error| AppError::Import(format!("无法解码图片用于二维码扫描：{error}")))?;
    let image = reader
        .decode()
        .map_err(|error| AppError::Import(format!("无法解码图片用于二维码扫描：{error}")))?;
    decode_qr_dynamic_image(&image)
}

fn decode_qr_dynamic_image(image: &DynamicImage) -> Result<String> {
    let base = flatten_onto_white(image);
    if is_uniform_luma(&base) {
        return Err(AppError::Import("未找到可读取的二维码".to_string()));
    }

    let padded = pad_white(&base, 24);
    let stretched = stretch_contrast(&padded);

    let mut fallback: Option<String> = None;

    // Stage 1: Fast pass on white-composited padded original & contrast-stretched original.
    if let Some(found) = scan_candidate(&padded, &mut fallback) {
        return Ok(found);
    }
    if stretched.as_raw() != padded.as_raw() {
        if let Some(found) = scan_candidate(&stretched, &mut fallback) {
            return Ok(found);
        }
    }

    // If Stage 1 already decoded a clean single QR that isn't a 2FA URI on a normal-sized image,
    // still allow one upscaled pass for multi-QR screenshots, then return the fallback quickly.
    let min_dim = base.width().min(base.height());
    let max_dim = base.width().max(base.height());

    // Stage 2: Upscaled variants for small/low-res/dense web screenshots (e.g. < 2 px/module).
    if min_dim < 900 {
        let mut scales: Vec<(u32, FilterType)> = vec![
            (2, FilterType::CatmullRom),
            (3, FilterType::Lanczos3),
        ];
        if min_dim <= 200 {
            scales.push((4, FilterType::Nearest));
        }

        for (scale, filter) in scales {
            let scaled = resize_luma(&base, base.width() * scale, base.height() * scale, filter);
            let scaled_padded = pad_white(&scaled, 28);
            let scaled_stretched = stretch_contrast(&scaled_padded);
            if let Some(found) = scan_candidate(&scaled_stretched, &mut fallback) {
                return Ok(found);
            }

            let sharpened = unsharp_luma(&scaled_stretched);
            if let Some(found) = scan_candidate(&sharpened, &mut fallback) {
                return Ok(found);
            }

            if fallback.is_none() {
                let otsu = threshold_luma(&sharpened, otsu_threshold(&sharpened));
                if let Some(found) = scan_candidate(&otsu, &mut fallback) {
                    return Ok(found);
                }
            } else {
                // Already have a decoded non-2FA QR and finished one upscaled pass; stop early.
                break;
            }
        }
    }

    if let Some(other) = fallback {
        return Ok(other);
    }

    // Stage 3: Downscaled variants for oversized high-DPI or full-screen phone screenshots.
    if max_dim > 1500 {
        for target_max in [1200u32, 800u32] {
            let ratio = target_max as f32 / max_dim as f32;
            let new_w = ((base.width() as f32 * ratio).round() as u32).max(1);
            let new_h = ((base.height() as f32 * ratio).round() as u32).max(1);
            let down = resize_luma(&base, new_w, new_h, FilterType::Triangle);
            let down_padded = stretch_contrast(&pad_white(&down, 24));
            if let Some(found) = scan_candidate(&down_padded, &mut fallback) {
                return Ok(found);
            }
        }
    }

    // Stage 4: Inverted (dark-mode white-on-black QR codes) + threshold sweeps.
    let inverted = pad_white(&invert_luma(&base), 24);
    if let Some(found) = scan_candidate(&inverted, &mut fallback) {
        return Ok(found);
    }

    let sweep_base = if min_dim < 600 {
        let up = resize_luma(&base, base.width() * 2, base.height() * 2, FilterType::CatmullRom);
        unsharp_luma(&stretch_contrast(&pad_white(&up, 24)))
    } else {
        stretched
    };
    for cutoff in [115u8, 150u8] {
        let binarized = threshold_luma(&sweep_base, cutoff);
        if let Some(found) = scan_candidate(&binarized, &mut fallback) {
            return Ok(found);
        }
    }

    if let Some(other) = fallback {
        return Ok(other);
    }

    Err(AppError::Import("未找到可读取的二维码".to_string()))
}

fn is_uniform_luma(gray: &GrayImage) -> bool {
    let mut min_v = 255u8;
    let mut max_v = 0u8;
    for px in gray.pixels() {
        let v = px.0[0];
        if v < min_v {
            min_v = v;
        }
        if v > max_v {
            max_v = v;
        }
        if max_v.saturating_sub(min_v) > 12 {
            return false;
        }
    }
    true
}

fn scan_candidate(gray: &GrayImage, fallback: &mut Option<String>) -> Option<String> {
    let mut results = decode_with_rqrr(gray);
    if let Some(found) = pick_preferred(&results, fallback) {
        return Some(found);
    }

    results = decode_with_rxing(gray);
    pick_preferred(&results, fallback)
}

fn pick_preferred(results: &[String], fallback: &mut Option<String>) -> Option<String> {
    for text in results {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            continue;
        }
        if is_otp_qr_payload(trimmed) {
            return Some(trimmed.to_string());
        }
        if fallback.is_none() {
            *fallback = Some(trimmed.to_string());
        }
    }
    None
}

fn is_otp_qr_payload(text: &str) -> bool {
    let lower = text.trim().trim_start_matches('\u{feff}').to_ascii_lowercase();
    lower.starts_with("otpauth://")
        || lower.starts_with("otpauth-migration://")
        || lower.starts_with("steam://")
}

fn decode_with_rqrr(gray: &GrayImage) -> Vec<String> {
    let mut prepared = rqrr::PreparedImage::prepare(gray.clone());
    let mut out = Vec::new();
    for grid in prepared.detect_grids() {
        if let Ok((_meta, content)) = grid.decode() {
            out.push(content);
        }
    }
    out
}

fn decode_with_rxing(gray: &GrayImage) -> Vec<String> {
    let width = gray.width();
    let height = gray.height();
    let hints = DecodeHints {
        TryHarder: Some(true),
        AlsoInverted: Some(true),
        ..Default::default()
    };

    let mut out = Vec::new();

    if let Ok(source) = Luma8Source::new_with_slice(gray.as_raw(), width, height) {
        let mut bitmap = BinaryBitmap::new(HybridBinarizer::new(source));
        let mut multi = QRCodeMultiReader::default();
        if let Ok(results) = multi.decode_multiple_with_hints(&mut bitmap, &hints) {
            for item in results {
                out.push(item.getText().to_string());
            }
        }
        if out.is_empty() {
            let mut single = QRCodeReader::default();
            if let Ok(result) = single.decode_with_hints(&mut bitmap, &hints) {
                out.push(result.getText().to_string());
            }
        }
    }

    if out.is_empty() {
        if let Ok(source) = Luma8Source::new_with_slice(gray.as_raw(), width, height) {
            let mut bitmap = BinaryBitmap::new(GlobalHistogramBinarizer::new(source));
            let mut single = QRCodeReader::default();
            if let Ok(result) = single.decode_with_hints(&mut bitmap, &hints) {
                out.push(result.getText().to_string());
            }
        }
    }

    out
}

fn flatten_onto_white(image: &DynamicImage) -> GrayImage {
    let rgba = image.to_rgba8();
    let (w, h) = rgba.dimensions();
    let mut out = GrayImage::new(w, h);
    for (x, y, px) in rgba.enumerate_pixels() {
        let [r, g, b, a] = px.0;
        let alpha = u32::from(a);
        let luma = (299 * u32::from(r) + 587 * u32::from(g) + 114 * u32::from(b)) / 1000;
        let composited = (luma * alpha + 255 * (255 - alpha)) / 255;
        out.put_pixel(x, y, Luma([composited as u8]));
    }
    out
}

fn pad_white(gray: &GrayImage, margin: u32) -> GrayImage {
    let (w, h) = gray.dimensions();
    let mut out = GrayImage::from_pixel(w + margin * 2, h + margin * 2, Luma([255u8]));
    imageops::replace(&mut out, gray, i64::from(margin), i64::from(margin));
    out
}

fn invert_luma(gray: &GrayImage) -> GrayImage {
    let mut out = gray.clone();
    for px in out.pixels_mut() {
        px.0[0] = 255 - px.0[0];
    }
    out
}

fn stretch_contrast(gray: &GrayImage) -> GrayImage {
    let mut min_v = 255u8;
    let mut max_v = 0u8;
    for px in gray.pixels() {
        let v = px.0[0];
        if v < min_v {
            min_v = v;
        }
        if v > max_v {
            max_v = v;
        }
    }
    if max_v <= min_v.saturating_add(16) || (min_v <= 5 && max_v >= 250) {
        return gray.clone();
    }
    let range = f32::from(max_v - min_v);
    let mut out = gray.clone();
    for px in out.pixels_mut() {
        let normalized = ((f32::from(px.0[0] - min_v) / range) * 255.0).round() as u8;
        px.0[0] = normalized;
    }
    out
}

fn resize_luma(gray: &GrayImage, width: u32, height: u32, filter: FilterType) -> GrayImage {
    imageops::resize(gray, width, height, filter)
}

fn unsharp_luma(gray: &GrayImage) -> GrayImage {
    let (w, h) = gray.dimensions();
    if w < 3 || h < 3 {
        return gray.clone();
    }
    let mut out = gray.clone();
    for y in 1..(h - 1) {
        for x in 1..(w - 1) {
            let center = i32::from(gray.get_pixel(x, y).0[0]);
            let neighbors = i32::from(gray.get_pixel(x - 1, y).0[0])
                + i32::from(gray.get_pixel(x + 1, y).0[0])
                + i32::from(gray.get_pixel(x, y - 1).0[0])
                + i32::from(gray.get_pixel(x, y + 1).0[0]);
            let sharpened = (center * 5 - neighbors).clamp(0, 255) as u8;
            out.put_pixel(x, y, Luma([sharpened]));
        }
    }
    out
}

fn otsu_threshold(gray: &GrayImage) -> u8 {
    let mut hist = [0u64; 256];
    for px in gray.pixels() {
        hist[usize::from(px.0[0])] += 1;
    }
    let total = u64::from(gray.width()) * u64::from(gray.height());
    if total == 0 {
        return 128;
    }

    let mut sum_all = 0f64;
    for (i, &count) in hist.iter().enumerate() {
        sum_all += (i as f64) * (count as f64);
    }

    let mut sum_bg = 0f64;
    let mut weight_bg = 0u64;
    let mut max_var = -1f64;
    let mut threshold = 128u8;

    for (i, &count) in hist.iter().enumerate() {
        weight_bg += count;
        if weight_bg == 0 {
            continue;
        }
        let weight_fg = total - weight_bg;
        if weight_fg == 0 {
            break;
        }
        sum_bg += (i as f64) * (count as f64);
        let mean_bg = sum_bg / (weight_bg as f64);
        let mean_fg = (sum_all - sum_bg) / (weight_fg as f64);
        let diff = mean_bg - mean_fg;
        let between = (weight_bg as f64) * (weight_fg as f64) * diff * diff;
        if between > max_var {
            max_var = between;
            threshold = i as u8;
        }
    }
    threshold
}

fn threshold_luma(gray: &GrayImage, cutoff: u8) -> GrayImage {
    let mut out = gray.clone();
    for px in out.pixels_mut() {
        px.0[0] = if px.0[0] < cutoff { 0 } else { 255 };
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageFormat, Rgba, RgbaImage};
    use qrcode::{Color, QrCode};

    const SAMPLE_URI: &str =
        "otpauth://totp/Aliyun:demo%40example.com?secret=JBSWY3DPEHPK3PXP&issuer=Aliyun";

    #[test]
    fn decodes_transparent_background_png_qr() {
        let code = QrCode::new(SAMPLE_URI.as_bytes()).unwrap();
        let w = code.width();
        let scale = 6usize;
        let mut rgba = RgbaImage::from_pixel(
            (w * scale) as u32,
            (w * scale) as u32,
            Rgba([0, 0, 0, 0]), // Transparent black pixels that break naive to_luma8()
        );
        for y in 0..w {
            for x in 0..w {
                if code[(x, y)] == Color::Dark {
                    for dy in 0..scale {
                        for dx in 0..scale {
                            rgba.put_pixel(
                                (x * scale + dx) as u32,
                                (y * scale + dy) as u32,
                                Rgba([0, 0, 0, 255]),
                            );
                        }
                    }
                }
            }
        }

        let mut bytes = Vec::new();
        DynamicImage::ImageRgba8(rgba)
            .write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png)
            .unwrap();
        assert_eq!(decode_qr_bytes(&bytes).unwrap(), SAMPLE_URI);
    }

    #[test]
    fn decodes_inverted_dark_mode_qr() {
        let code = QrCode::new(SAMPLE_URI.as_bytes()).unwrap();
        let w = code.width();
        let scale = 6usize;
        let margin = 2usize;
        let dim = ((w + margin * 2) * scale) as u32;
        let mut gray = GrayImage::from_pixel(dim, dim, Luma([20u8]));
        for y in 0..w {
            for x in 0..w {
                if code[(x, y)] == Color::Dark {
                    for dy in 0..scale {
                        for dx in 0..scale {
                            gray.put_pixel(
                                ((x + margin) * scale + dx) as u32,
                                ((y + margin) * scale + dy) as u32,
                                Luma([245u8]),
                            );
                        }
                    }
                }
            }
        }
        let mut bytes = Vec::new();
        DynamicImage::ImageLuma8(gray)
            .write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png)
            .unwrap();
        assert_eq!(decode_qr_bytes(&bytes).unwrap(), SAMPLE_URI);
    }

    #[test]
    fn decodes_small_low_res_embedded_qr_and_webp_with_wrong_extension() {
        let long_uri = "otpauth://totp/Aliyun%3Avery-long-ram-account-name%401234567890123456.onaliyun.com?secret=JBSWY3DPEHPK3PXPJBSWY3DPEHPK3PXP&issuer=Aliyun&algorithm=SHA1&digits=6&period=30";
        let code = QrCode::new(long_uri.as_bytes()).unwrap();
        let qr_img = code
            .render::<Luma<u8>>()
            .min_dimensions(116, 116)
            .quiet_zone(true)
            .build();

        // Embed tiny dense QR inside a gray-bordered screenshot canvas.
        let mut canvas = GrayImage::from_pixel(450, 220, Luma([255u8]));
        for y in 75..210 {
            for x in 10..150 {
                canvas.put_pixel(x, y, Luma([244u8]));
            }
        }
        imageops::replace(&mut canvas, &qr_img, 20, 84);

        let dir = tempfile::tempdir().unwrap();
        // Save as WebP but give it a .png extension to verify magic-byte format detection.
        let fake_png = dir.path().join("aliyun-screenshot.png");
        let mut webp_bytes = Vec::new();
        DynamicImage::ImageLuma8(canvas)
            .write_to(&mut Cursor::new(&mut webp_bytes), ImageFormat::WebP)
            .unwrap();
        std::fs::write(&fake_png, webp_bytes).unwrap();

        assert_eq!(decode_qr_image(fake_png.to_str().unwrap()).unwrap(), long_uri);
    }

    #[test]
    fn decodes_external_sample_when_env_set() {
        let Ok(path) = std::env::var("MY2FAUTH_TEST_QR_PATH") else {
            return;
        };
        let decoded = decode_qr_image(&path).expect("failed to decode external QR sample");
        assert!(is_otp_qr_payload(&decoded), "decoded payload is not an OTP URI");
        let parsed = crate::import_export::registry::parse_import(
            &crate::domain::import::ImportInput {
                path: None,
                payload: Some(decoded),
            },
            &crate::domain::import::ImportOptions::default(),
        )
        .expect("failed to parse decoded OTP payload");
        assert!(
            parsed.items.iter().any(|item| item.account.is_some()),
            "expected at least one parsed account"
        );
    }
}
