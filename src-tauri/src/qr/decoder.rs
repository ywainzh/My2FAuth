//! QR image decoder.

use image::ImageReader;

use crate::error::{AppError, Result};

/// Decodes the first QR code found in an image file.
pub fn decode_qr_image(path: &str) -> Result<String> {
    let image = ImageReader::open(path)?.decode().map_err(|error| {
        AppError::Import(format!("无法解码图片用于二维码扫描：{error}"))
    })?;
    let gray = image.to_luma8();
    let mut prepared = rqrr::PreparedImage::prepare(gray);
    let grids = prepared.detect_grids();
    for grid in grids {
        if let Ok((_meta, content)) = grid.decode() {
            return Ok(content);
        }
    }
    Err(AppError::Import("未找到可读取的二维码".to_string()))
}
