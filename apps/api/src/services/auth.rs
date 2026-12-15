use argon2::password_hash::rand_core::OsRng;
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use chrono::{Duration, Utc};
use rand::RngCore;
use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::error::AppResult;
use crate::models::site_spec::SiteRecord;
use crate::models::user::{RequestActor, SessionUser};

pub const SESSION_COOKIE: &str = "lokaweb_session";
pub const GUEST_COOKIE: &str = "lokaweb_guest";

pub fn hash_password(password: &str) -> Result<String, String> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| e.to_string())
}

pub fn verify_password(password: &str, stored_hash: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(stored_hash) else {
        return false;
    };
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok()
}

pub fn generate_token() -> String {
    let mut bytes = [0u8; 32];
    OsRng.fill_bytes(&mut bytes);
    hex::encode(bytes)
}

pub async fn get_actor(pool: &PgPool, jar: &CookieJar) -> RequestActor {
    let guest_id = jar
        .get(GUEST_COOKIE)
        .map(|c| c.value().to_string())
        .filter(|v| v.starts_with("gst-") && v.len() >= 12 && v.len() <= 50);

    let mut user: Option<SessionUser> = None;
    if let Some(token) = jar.get(SESSION_COOKIE).map(|c| c.value().to_string()) {
        let row = sqlx::query(
            "SELECT u.id, u.email, u.name
             FROM sessions s
             JOIN users u ON u.id = s.user_id
             WHERE s.token = $1 AND s.expires_at > NOW()
             LIMIT 1",
        )
        .bind(token)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten();

        if let Some(r) = row {
            user = Some(SessionUser {
                id: r.get("id"),
                email: r.get("email"),
                name: r.get("name"),
            });
        }
    }

    RequestActor { user, guest_id }
}

pub async fn create_session_cookie(
    pool: &PgPool,
    jar: CookieJar,
    user_id: &str,
    secure: bool,
) -> AppResult<CookieJar> {
    let token = generate_token();
    let now = Utc::now();
    let expires = now + Duration::days(14);

    sqlx::query(
        "INSERT INTO sessions (token, user_id, expires_at, created_at) VALUES ($1, $2, $3, $4)",
    )
    .bind(&token)
    .bind(user_id)
    .bind(expires)
    .bind(now)
    .execute(pool)
    .await?;

    let cookie = Cookie::build((SESSION_COOKIE, token))
        .path("/")
        .http_only(true)
        .same_site(SameSite::Lax)
        .secure(secure)
        .max_age(time::Duration::days(14))
        .build();

    Ok(jar.add(cookie))
}

pub fn ensure_guest_cookie(jar: CookieJar, secure: bool) -> (CookieJar, String) {
    if let Some(existing) = jar
        .get(GUEST_COOKIE)
        .map(|c| c.value().to_string())
        .filter(|v| v.starts_with("gst-") && v.len() >= 12 && v.len() <= 50)
    {
        return (jar, existing);
    }
    let guest_id = format!("gst-{}", Uuid::new_v4());
    let cookie = Cookie::build((GUEST_COOKIE, guest_id.clone()))
        .path("/")
        .http_only(true)
        .same_site(SameSite::Lax)
        .secure(secure)
        .max_age(time::Duration::days(30))
        .build();
    (jar.add(cookie), guest_id)
}

pub async fn clear_session_cookie(pool: &PgPool, jar: CookieJar) -> CookieJar {
    if let Some(token) = jar.get(SESSION_COOKIE).map(|c| c.value().to_string()) {
        let _ = sqlx::query("DELETE FROM sessions WHERE token = $1")
            .bind(token)
            .execute(pool)
            .await;
    }
    jar.remove(Cookie::from(SESSION_COOKIE))
}

pub fn can_edit_site(actor: &RequestActor, site: &SiteRecord) -> bool {
    if let (Some(owner), Some(uid)) = (&site.owner_id, actor.user_id())
        && owner == uid
    {
        return true;
    }
    if let (Some(g_site), Some(g_actor)) = (&site.guest_id, &actor.guest_id)
        && g_site == g_actor
    {
        return true;
    }
    false
}
