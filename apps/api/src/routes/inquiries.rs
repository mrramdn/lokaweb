use axum::extract::{Path, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use axum_extra::extract::cookie::CookieJar;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::db::repo::{list_inquiries_for_actor, update_inquiry_status};
use crate::error::{AppError, AppResult};
use crate::services::auth::get_actor;
use crate::state::AppState;

fn csv_cell(raw: &str) -> String {
    let mut s = raw.to_string();
    if s.starts_with(['=', '+', '-', '@', '\t', '\r']) {
        s.insert(0, '\'');
    }
    if s.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s
    }
}

pub async fn list_inquiries(State(state): State<AppState>, jar: CookieJar) -> AppResult<Json<Value>> {
    let actor = get_actor(&state.db, &jar).await;
    let inquiries = list_inquiries_for_actor(&state.db, &actor).await?;
    Ok(Json(json!({ "inquiries": inquiries })))
}

#[derive(Deserialize)]
pub struct UpdateStatusBody {
    pub status: String,
}

pub async fn patch_inquiry(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<String>,
    Json(body): Json<UpdateStatusBody>,
) -> AppResult<Json<Value>> {
    if !matches!(body.status.as_str(), "baru" | "diproses" | "selesai") {
        return Err(AppError::BadRequest("Status tidak dikenal.".into()));
    }
    let actor = get_actor(&state.db, &jar).await;
    let ok = update_inquiry_status(&state.db, &id, &body.status, &actor).await?;
    if !ok {
        return Err(AppError::NotFound("Pesanan tidak ditemukan atau tidak memiliki akses.".into()));
    }
    Ok(Json(json!({ "ok": true, "status": body.status })))
}

pub async fn export_csv(State(state): State<AppState>, jar: CookieJar) -> AppResult<Response> {
    let actor = get_actor(&state.db, &jar).await;
    let inquiries = list_inquiries_for_actor(&state.db, &actor).await?;

    let mut lines = vec![
        "Tanggal,Jenis,Website,Nama Pembeli,Kontak,Perusahaan,Negara,Ringkasan,Total (IDR),Status"
            .to_string(),
    ];

    for inq in inquiries {
        let dt = inq.created_at.chars().take(16).collect::<String>().replace('T', " ");
        let typ = if inq.inquiry_type == "rfq" { "RFQ Ekspor" } else { "Pesanan WA" };
        let site = if !inq.site_name.is_empty() {
            inq.site_name.as_str()
        } else {
            inq.site_slug.as_deref().unwrap_or("-")
        };
        let company = if inq.company_name.is_empty() { "-" } else { &inq.company_name };
        lines.push(
            [
                csv_cell(&dt),
                csv_cell(typ),
                csv_cell(site),
                csv_cell(&inq.buyer_name),
                csv_cell(&inq.buyer_contact),
                csv_cell(company),
                csv_cell(&inq.country),
                csv_cell(&inq.summary),
                inq.total_amount.to_string(),
                csv_cell(&inq.status),
            ]
            .join(","),
        );
    }

    Ok((
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8".to_string()),
            (header::CONTENT_DISPOSITION, "attachment; filename=\"lokaweb-pesanan-penawaran.csv\"".to_string()),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff".to_string()),
        ],
        lines.join("\n"),
    )
        .into_response())
}
