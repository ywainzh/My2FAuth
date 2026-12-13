//! Icon storage, normalization, favicon fetching, and remote registry sync.

use std::io::Cursor;
use std::time::Duration;

use base64::Engine;
use image::imageops::FilterType;
use image::ImageFormat;
use reqwest::blocking::Client;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use url::Url;

use crate::db::repositories::icons::{self, IconItem, IconMetaInput};
use crate::desktop::paths::now_string;
use crate::error::{AppError, Result};

/// Default remote icon registry manifest URL on GitHub.
pub const DEFAULT_REMOTE_ICON_MANIFEST_URL: &str =
    "https://raw.githubusercontent.com/ywainzh/My2FAuth/main/icons-registry/manifest.json";

const MAX_ICON_BYTES: usize = 2 * 1024 * 1024;
const MAX_RASTER_DIMENSION: u32 = 128;

/// Summary returned after syncing icons from a remote registry manifest.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteIconSyncResult {
    /// Total entries listed in the remote manifest.
    pub total: usize,
    /// Newly added icons.
    pub added: usize,
    /// Updated icons.
    pub updated: usize,
    /// Unchanged icons skipped.
    pub skipped: usize,
    /// Failed entries count.
    pub failed: usize,
    /// Sync timestamp.
    pub synced_at: String,
    /// Manifest URL used for this sync.
    pub manifest_url: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RemoteIconManifest {
    #[serde(default)]
    base_url: Option<String>,
    #[serde(default)]
    icons: Vec<RemoteIconEntry>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RemoteIconEntry {
    id: String,
    name: String,
    #[serde(default)]
    aliases: Vec<String>,
    file: String,
    #[serde(default)]
    color: Option<String>,
    #[serde(default)]
    background: Option<String>,
    #[serde(default)]
    sha256: Option<String>,
}

/// Stores a Base64 icon payload imported from another authenticator.
pub fn store_imported_icon(
    conn: &Connection,
    name: &str,
    mime: &str,
    base64_content: &str,
) -> Result<i64> {
    let raw = decode_base64_payload(base64_content)?;
    let (normalized_mime, normalized_bytes) = normalize_icon_bytes(mime, &raw)?;
    icons::store_icon(conn, name, &normalized_mime, "import", &normalized_bytes)
}

/// Stores a user-uploaded or pasted icon from a Base64 payload or data URL.
pub fn store_uploaded_icon(
    conn: &Connection,
    name: &str,
    mime: &str,
    base64_content: &str,
    aliases: Vec<String>,
    color: Option<String>,
    background: Option<String>,
) -> Result<IconItem> {
    let raw = decode_base64_payload(base64_content)?;
    let (normalized_mime, normalized_bytes) = normalize_icon_bytes(mime, &raw)?;
    icons::upsert_icon_blob(
        conn,
        IconMetaInput {
            name: name.to_string(),
            aliases,
            color,
            background,
            remote_id: None,
        },
        &normalized_mime,
        "custom",
        &normalized_bytes,
    )
}

/// Fetches a website favicon for the given domain or URL and stores it in SQLite.
pub fn fetch_and_store_favicon(
    conn: &Connection,
    domain_or_url: &str,
    name: Option<String>,
    aliases: Vec<String>,
) -> Result<IconItem> {
    let host = extract_host(domain_or_url)?;
    let client = build_http_client()?;

    let candidates = vec![
        format!("https://www.google.com/s2/favicons?domain={host}&sz=128"),
        format!("https://icons.duckduckgo.com/ip3/{host}.ico"),
        format!("https://{host}/favicon.ico"),
    ];

    let mut fetched: Option<(String, Vec<u8>)> = None;
    let mut last_error = String::new();

    for candidate in candidates {
        match download_icon_bytes(&client, &candidate) {
            Ok((mime, bytes)) => match normalize_icon_bytes(&mime, &bytes) {
                Ok(normalized) => {
                    fetched = Some(normalized);
                    break;
                }
                Err(err) => {
                    last_error = err.to_string();
                }
            },
            Err(err) => {
                last_error = err.to_string();
            }
        }
    }

    let (mime, bytes) = fetched.ok_or_else(|| {
        AppError::Validation(format!("未能抓取 {host} 的网站图标：{last_error}"))
    })?;

    let display_name = name
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| default_name_from_host(&host));

    let mut merged_aliases = aliases;
    merged_aliases.push(host.clone());
    if let Some(short) = host.strip_prefix("www.") {
        merged_aliases.push(short.to_string());
    }

    icons::upsert_icon_blob(
        conn,
        IconMetaInput {
            name: display_name,
            aliases: merged_aliases,
            color: None,
            background: None,
            remote_id: None,
        },
        &mime,
        "favicon",
        &bytes,
    )
}

/// Syncs icons incrementally from a remote JSON manifest into SQLite.
pub fn sync_remote_icons(
    conn: &Connection,
    manifest_url: Option<String>,
) -> Result<RemoteIconSyncResult> {
    let url = manifest_url
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| DEFAULT_REMOTE_ICON_MANIFEST_URL.to_string());

    let parsed_manifest_url = Url::parse(&url)?;
    let client = build_http_client()?;
    let response = client
        .get(parsed_manifest_url.clone())
        .send()
        .map_err(|err| AppError::Desktop(format!("拉取远端图标清单失败：{err}")))?;
    if !response.status().is_success() {
        return Err(AppError::Desktop(format!(
            "拉取远端图标清单失败：HTTP {}",
            response.status()
        )));
    }
    let manifest: RemoteIconManifest = response
        .json()
        .map_err(|err| AppError::Desktop(format!("解析远端图标清单失败：{err}")))?;

    let base_url = match manifest.base_url {
        Some(ref custom_base) if !custom_base.trim().is_empty() => {
            Url::parse(custom_base.trim())?
        }
        _ => parsed_manifest_url
            .join("./")
            .unwrap_or_else(|_| parsed_manifest_url.clone()),
    };

    let total = manifest.icons.len();
    let mut added = 0usize;
    let mut updated = 0usize;
    let mut skipped = 0usize;
    let mut failed = 0usize;

    for entry in manifest.icons {
        let existing_sha = icons::find_remote_icon_sha256(conn, &entry.id)?;
        if let (Some(local_sha), Some(remote_sha)) =
            (existing_sha.as_deref(), entry.sha256.as_deref())
        {
            if local_sha.eq_ignore_ascii_case(remote_sha) {
                skipped += 1;
                continue;
            }
        }

        let icon_url = if entry.file.starts_with("http://") || entry.file.starts_with("https://") {
            match Url::parse(&entry.file) {
                Ok(parsed) => parsed,
                Err(_) => {
                    failed += 1;
                    continue;
                }
            }
        } else {
            match base_url.join(&entry.file) {
                Ok(parsed) => parsed,
                Err(_) => {
                    failed += 1;
                    continue;
                }
            }
        };

        let downloaded = match download_icon_bytes(&client, icon_url.as_str()) {
            Ok(data) => data,
            Err(_) => {
                failed += 1;
                continue;
            }
        };

        let (mime, bytes) = match normalize_icon_bytes(&downloaded.0, &downloaded.1) {
            Ok(normalized) => normalized,
            Err(_) => {
                failed += 1;
                continue;
            }
        };

        let result = icons::upsert_icon_blob(
            conn,
            IconMetaInput {
                name: entry.name,
                aliases: entry.aliases,
                color: entry.color,
                background: entry.background,
                remote_id: Some(entry.id),
            },
            &mime,
            "remote",
            &bytes,
        );

        match result {
            Ok(_) => {
                if existing_sha.is_some() {
                    updated += 1;
                } else {
                    added += 1;
                }
            }
            Err(_) => {
                failed += 1;
            }
        }
    }

    Ok(RemoteIconSyncResult {
        total,
        added,
        updated,
        skipped,
        failed,
        synced_at: now_string(),
        manifest_url: url,
    })
}

fn build_http_client() -> Result<Client> {
    Client::builder()
        .timeout(Duration::from_secs(12))
        .user_agent("My2FAuth-IconFetcher/1.0")
        .build()
        .map_err(|err| AppError::Desktop(format!("初始化网络客户端失败：{err}")))
}

fn download_icon_bytes(client: &Client, url: &str) -> Result<(String, Vec<u8>)> {
    let response = client
        .get(url)
        .send()
        .map_err(|err| AppError::Desktop(format!("请求图标失败：{err}")))?;
    if !response.status().is_success() {
        return Err(AppError::Desktop(format!("HTTP {}", response.status())));
    }
    let mime = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .map(|value| value.split(';').next().unwrap_or("").trim().to_string())
        .unwrap_or_default();
    let bytes = response
        .bytes()
        .map_err(|err| AppError::Desktop(format!("读取图标响应失败：{err}")))?;
    if bytes.is_empty() {
        return Err(AppError::Validation("图标内容为空".to_string()));
    }
    if bytes.len() > MAX_ICON_BYTES {
        return Err(AppError::Validation("图标文件超过 2 MB 限制".to_string()));
    }
    Ok((mime, bytes.to_vec()))
}

fn decode_base64_payload(input: &str) -> Result<Vec<u8>> {
    let trimmed = input.trim();
    let payload = if let Some((_, data)) = trimmed.split_once(";base64,") {
        data
    } else {
        trimmed
    };
    let bytes = base64::engine::general_purpose::STANDARD.decode(payload)?;
    if bytes.is_empty() {
        return Err(AppError::Validation("图标内容为空".to_string()));
    }
    if bytes.len() > MAX_ICON_BYTES {
        return Err(AppError::Validation("图标文件超过 2 MB 限制".to_string()));
    }
    Ok(bytes)
}

fn normalize_icon_bytes(mime_hint: &str, raw: &[u8]) -> Result<(String, Vec<u8>)> {
    if raw.is_empty() {
        return Err(AppError::Validation("图标内容为空".to_string()));
    }
    if raw.len() > MAX_ICON_BYTES {
        return Err(AppError::Validation("图标文件超过 2 MB 限制".to_string()));
    }

    let is_svg = mime_hint.eq_ignore_ascii_case("image/svg+xml")
        || looks_like_svg(raw);
    if is_svg {
        let text = std::str::from_utf8(raw)
            .map_err(|_| AppError::Validation("SVG 文件不是有效的 UTF-8 文本".to_string()))?;
        let lower = text.to_ascii_lowercase();
        if !lower.contains("<svg") {
            return Err(AppError::Validation("无效的 SVG 文件".to_string()));
        }
        if lower.contains("<script") || lower.contains("javascript:") {
            return Err(AppError::Validation("SVG 包含不安全的脚本内容".to_string()));
        }
        return Ok(("image/svg+xml".to_string(), raw.to_vec()));
    }

    let decoded = image::load_from_memory(raw)
        .map_err(|err| AppError::Validation(format!("不支持的图片格式：{err}")))?;
    let resized = if decoded.width() > MAX_RASTER_DIMENSION || decoded.height() > MAX_RASTER_DIMENSION {
        decoded.resize(
            MAX_RASTER_DIMENSION,
            MAX_RASTER_DIMENSION,
            FilterType::Lanczos3,
        )
    } else {
        decoded
    };

    let mut out = Cursor::new(Vec::new());
    resized
        .write_to(&mut out, ImageFormat::Png)
        .map_err(|err| AppError::Validation(format!("图片编码失败：{err}")))?;
    Ok(("image/png".to_string(), out.into_inner()))
}

fn looks_like_svg(raw: &[u8]) -> bool {
    let prefix = std::str::from_utf8(&raw[..raw.len().min(512)]).unwrap_or("");
    let trimmed = prefix.trim_start();
    trimmed.starts_with("<svg") || (trimmed.starts_with("<?xml") && trimmed.contains("<svg"))
}

fn extract_host(domain_or_url: &str) -> Result<String> {
    let trimmed = domain_or_url.trim();
    if trimmed.is_empty() {
        return Err(AppError::Validation("请输入域名或网址".to_string()));
    }
    let candidate = if trimmed.contains("://") {
        trimmed.to_string()
    } else {
        format!("https://{trimmed}")
    };
    let parsed = Url::parse(&candidate)?;
    let host = parsed
        .host_str()
        .ok_or_else(|| AppError::Validation("无法解析有效域名".to_string()))?
        .to_ascii_lowercase();
    if !host.contains('.') {
        return Err(AppError::Validation("请输入完整的域名（如 notion.so）".to_string()));
    }
    Ok(host)
}

fn default_name_from_host(host: &str) -> String {
    let stripped = host.strip_prefix("www.").unwrap_or(host);
    let label = stripped.split('.').next().unwrap_or(stripped);
    let mut chars = label.chars();
    match chars.next() {
        Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str()),
        None => host.to_string(),
    }
}
