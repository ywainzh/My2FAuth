//! QR code encoder.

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
