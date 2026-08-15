//! QR code encoder.

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use qrcode::render::svg;
use qrcode::QrCode;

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

#[cfg(test)]
mod tests {
    use super::*;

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
}
