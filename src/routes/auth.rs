use argon2::password_hash::rand_core::OsRng;
use argon2::password_hash::SaltString;
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use axum::extract::State;
use axum::routing::post;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::auth::jwt;
use crate::error::{AppError, AppResult};
use crate::tenant;
use crate::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
}

#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    pub tenant_name: String,
    pub tenant_slug: String,
    pub email: String,
    pub password: String,
    pub display_name: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AuthResponse {
    pub token: String,
    pub user_id: Uuid,
    pub tenant_id: Uuid,
}

async fn register(
    State(state): State<AppState>,
    Json(req): Json<RegisterRequest>,
) -> AppResult<Json<AuthResponse>> {
    if req.password.len() < 8 {
        return Err(AppError::Validation("password must be at least 8 characters".into()));
    }
    if tenant::repository::find_by_slug(&state.db, &req.tenant_slug).await?.is_some() {
        return Err(AppError::Conflict(format!("tenant slug '{}' already taken", req.tenant_slug)));
    }

    let t = tenant::repository::create(&state.db, &req.tenant_name, &req.tenant_slug).await?;
    let hash = hash_password(&req.password)?;

    let user_id: Uuid = sqlx::query_scalar(
        r#"
        INSERT INTO users (tenant_id, email, password_hash, display_name)
        VALUES ($1, $2, $3, $4)
        RETURNING id
        "#,
    )
    .bind(t.id)
    .bind(&req.email)
    .bind(hash)
    .bind(req.display_name.as_deref())
    .fetch_one(&state.db)
    .await?;

    let token = jwt::issue(user_id, t.id, &state.config.jwt_secret)?;
    Ok(Json(AuthResponse { token, user_id, tenant_id: t.id }))
}

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub tenant_slug: String,
    pub email: String,
    pub password: String,
}

async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> AppResult<Json<AuthResponse>> {
    let tenant = tenant::repository::find_by_slug(&state.db, &req.tenant_slug)
        .await?
        .ok_or(AppError::Unauthorized)?;

    let row: Option<(Uuid, String)> = sqlx::query_as(
        "SELECT id, password_hash FROM users WHERE tenant_id = $1 AND email = $2 AND is_active = TRUE",
    )
    .bind(tenant.id)
    .bind(&req.email)
    .fetch_optional(&state.db)
    .await?;

    let (user_id, hash) = row.ok_or(AppError::Unauthorized)?;
    verify_password(&req.password, &hash)?;

    let token = jwt::issue(user_id, tenant.id, &state.config.jwt_secret)?;
    Ok(Json(AuthResponse { token, user_id, tenant_id: tenant.id }))
}

fn hash_password(password: &str) -> AppResult<String> {
    let salt = SaltString::generate(&mut OsRng);
    let argon = Argon2::default();
    argon
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| AppError::Internal(anyhow::anyhow!("hash failed: {e}")))
}

fn verify_password(password: &str, hash: &str) -> AppResult<()> {
    let parsed = PasswordHash::new(hash)
        .map_err(|_| AppError::Internal(anyhow::anyhow!("bad hash on file")))?;
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .map_err(|_| AppError::Unauthorized)
}
