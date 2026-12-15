use std::path::Path;
use std::time::Duration;

use base64::Engine;
use serde_json::json;
use tokio::process::Command;
use uuid::Uuid;

use crate::config::AppConfig;
use crate::error::{AppError, AppResult};

fn build_prompt(subject: &str, target: &str, style: &str) -> String {
    let clean = subject.split_whitespace().collect::<Vec<_>>().join(" ");
    let clean: String = clean.chars().take(180).collect();

    let style_hint = match style {
        "export" => "clean B2B commercial export catalog photography, crisp neutral limestone backdrop",
        "culinary" => "appetizing natural-light food photography on handmade ceramic tableware, warm oak table",
        "artisan" => "authentic sunlit craft studio photography, natural teak wood and organic textures",
        "service" => "bright modern clean studio photography, airy crisp daylight",
        "boutique" => "minimalist lookbook interior photography, sunlit neutral plaster walls",
        _ => "warm minimalist editorial studio photography, soft morning daylight",
    };

    let framing = if target == "hero" {
        "wide landscape 3:2 framing suitable for a website hero banner"
    } else {
        "clean 3:2 commercial product shot centered with generous breathing room"
    };

    format!("Generate a realistic photograph of {clean}. {style_hint}, {framing}. Sharp focus, authentic materials. Strictly no text, no labels, no logos, no watermarks.")
}

pub async fn generate_image_meta_ai(
    http: &reqwest::Client,
    config: &AppConfig,
    subject: &str,
    target: &str,
    style: &str,
) -> AppResult<String> {
    let Some(api_key) = config.meta_ai_api_key.as_deref() else {
        return Err(AppError::ServiceUnavailable(
            "Layanan foto Meta AI belum diaktifkan di server. Silakan unggah foto atau pilih dari galeri.".into(),
        ));
    };

    let prompt = build_prompt(subject, target, style);

    let res = http
        .post("https://api.meta.ai/v1/images/generations")
        .bearer_auth(api_key)
        .timeout(Duration::from_secs(45))
        .json(&json!({
            "model": "muse-image-1.0",
            "prompt": prompt,
            "output_format": "png",
            "tool_enablement": {
                "enable_image_search": false,
                "enable_shell": false,
                "enable_web_search": false
            }
        }))
        .send()
        .await
        .map_err(|e| {
            tracing::warn!(error = %e, "Meta AI request failed");
            AppError::BadGateway("Koneksi ke Meta AI sedang lambat. Coba lagi sebentar.".into())
        })?;

    if !res.status().is_success() {
        let code = res.status();
        tracing::warn!(status = %code, "Meta AI returned non-200");
        return Err(AppError::BadGateway(
            "Foto belum berhasil dibuat otomatis saat ini. Kamu tetap bisa memilih foto dari galeri.".into(),
        ));
    }

    let payload: serde_json::Value = res
        .json()
        .await
        .map_err(|_| AppError::BadGateway("Respons layanan foto tidak dapat dibaca.".into()))?;

    let b64 = payload["data"][0]["b64_json"]
        .as_str()
        .ok_or_else(|| AppError::BadGateway("Layanan tidak mengembalikan data gambar.".into()))?;

    let bytes = base64::engine::general_purpose::STANDARD
        .decode(b64)
        .map_err(|_| AppError::BadGateway("Berkas gambar hasil tidak valid.".into()))?;

    if bytes.len() < 1024 {
        return Err(AppError::BadGateway("Ukuran gambar hasil tidak valid.".into()));
    }

    let dir = Path::new(&config.uploads_dir);
    tokio::fs::create_dir_all(dir)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let id = Uuid::new_v4().simple().to_string();
    let short_id = &id[..12];
    let png_path = dir.join(format!("{short_id}.png"));
    let webp_path = dir.join(format!("{short_id}.webp"));

    tokio::fs::write(&png_path, &bytes)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    // Compress to lightweight WebP using cwebp if available
    let convert_ok = Command::new("cwebp")
        .args(["-quiet", "-q", "78", "-resize", "1200", "0"])
        .arg(&png_path)
        .arg("-o")
        .arg(&webp_path)
        .status()
        .await
        .map(|s| s.success())
        .unwrap_or(false);

    if convert_ok {
        let _ = tokio::fs::remove_file(&png_path).await;
        Ok(format!("/uploads/{short_id}.webp"))
    } else {
        Ok(format!("/uploads/{short_id}.png"))
    }
}
