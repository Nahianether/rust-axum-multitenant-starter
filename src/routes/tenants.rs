use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};

use crate::auth::AuthUser;
use crate::error::AppResult;
use crate::tenant::{self, Tenant};
use crate::AppState;

pub fn router() -> Router<AppState> {
    Router::new().route("/me", get(me))
}

async fn me(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<Json<Tenant>> {
    let t = tenant::repository::find_by_id(&state.db, user.tenant_id).await?;
    Ok(Json(t))
}
