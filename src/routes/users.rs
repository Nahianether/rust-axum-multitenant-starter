use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

use crate::auth::AuthUser;
use crate::error::AppResult;
use crate::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list))
        .route("/me", get(me))
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct UserView {
    pub id: Uuid,
    pub email: String,
    pub display_name: Option<String>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
}

async fn list(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<Json<Vec<UserView>>> {
    let users = sqlx::query_as::<_, UserView>(
        r#"
        SELECT id, email, display_name, is_active, created_at
        FROM users
        WHERE tenant_id = $1
        ORDER BY created_at DESC
        "#,
    )
    .bind(user.tenant_id)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(users))
}

async fn me(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<Json<UserView>> {
    let u = sqlx::query_as::<_, UserView>(
        r#"
        SELECT id, email, display_name, is_active, created_at
        FROM users
        WHERE tenant_id = $1 AND id = $2
        "#,
    )
    .bind(user.tenant_id)
    .bind(user.user_id)
    .fetch_one(&state.db)
    .await?;
    Ok(Json(u))
}
