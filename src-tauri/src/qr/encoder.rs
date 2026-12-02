//! QR code encoder.

use std::io::Cursor;

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use image::{GrayImage, ImageFormat, Luma};
use qrcode::render::svg;
use qrcode::{Color, QrCode};

use crate::error::{AppError, Result};

/// Encodes text as an SVG QR code string.
pub fn encode_svg(data: &str) -> Result<String> {
    let code = QrCode::new(data.as_bytes())
        .map_err(|error| AppError::Export(format!("无法创建二维码：{error}")))?;
    Ok(code
        .render::<svg::Color>()
        .min_dimensions(220, 220)
        .quiet_zone(true)
        .build())
}

/// Encodes text as a Base64 SVG data URL suitable for an image source.
pub fn encode_svg_data_url(data: &str) -> Result<String> {
    let svg = encode_svg(data)?;
    Ok(format!(
        "data:image/svg+xml;base64,{}",
        STANDARD.encode(svg.as_bytes())
    ))
}

/// Encodes text as a high-contrast PNG QR code image with standard quiet zone.
pub fn encode_png(data: &str) -> Result<Vec<u8>> {
    let code = QrCode::new(data.as_bytes())
        .map_err(|error| AppError::Export(format!("无法创建二维码：{error}")))?;
    let modules = code.width();
    let quiet_zone = 4usize;
    let scale = 8usize;
    let size = ((modules + quiet_zone * 2) * scale) as u32;
    let mut img = GrayImage::from_pixel(size, size, Luma([255u8]));

    for y in 0..modules {
        for x in 0..modules {
            if code[(x, y)] == Color::Dark {
                let px = ((x + quiet_zone) * scale) as u32;
                let py = ((y + quiet_zone) * scale) as u32;
                for dy in 0..(scale as u32) {
                    for dx in 0..(scale as u32) {
                        img.put_pixel(px + dx, py + dy, Luma([0u8]));
                    }
                }
            }
        }
    }

    let mut bytes = Vec::new();
    img.write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png)
        .map_err(|error| AppError::Export(format!("无法生成二维码 PNG：{error}")))?;
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::qr::decoder::decode_qr_image;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn svg_data_url_contains_rendered_qr_image() {
        let data_url = encode_svg_data_url(
            "otpauth://totp/My2FAuth:test?secret=JBSWY3DPEHPK3PXP&issuer=My2FAuth",
        )
        .unwrap();
        let encoded = data_url
            .strip_prefix("data:image/svg+xml;base64,")
            .unwrap();
        let svg = STANDARD.decode(encoded).unwrap();
        let svg = String::from_utf8(svg).unwrap();

        assert!(svg.contains("<svg"));
        assert!(svg.contains("</svg>"));
    }

    #[test]
    fn png_qr_round_trips_through_decoder() {
        let payload = "otpauth://totp/My2FAuth:test?secret=JBSWY3DPEHPK3PXP&issuer=My2FAuth";
        let bytes = encode_png(payload).unwrap();
        let dir = tempdir().unwrap();
        let file = dir.path().join("qr.png");
        fs::write(&file, bytes).unwrap();

        let decoded = decode_qr_image(file.to_str().unwrap()).unwrap();
        assert_eq!(decoded, payload);
    }
}
