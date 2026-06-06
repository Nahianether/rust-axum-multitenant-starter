use sqlx::PgPool;

use crate::error::{AppError, AppResult};
use crate::tenant::{Tenant, TenantId};

pub async fn find_by_id(db: &PgPool, id: TenantId) -> AppResult<Tenant> {
    let tenant = sqlx::query_as::<_, Tenant>(
        "SELECT id, name, slug, created_at, updated_at FROM tenants WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(db)
    .await?
    .ok_or(AppError::NotFound)?;
    Ok(tenant)
}

pub async fn find_by_slug(db: &PgPool, slug: &str) -> AppResult<Option<Tenant>> {
    let tenant = sqlx::query_as::<_, Tenant>(
        "SELECT id, name, slug, created_at, updated_at FROM tenants WHERE slug = $1",
    )
    .bind(slug)
    .fetch_optional(db)
    .await?;
    Ok(tenant)
}

pub async fn create(db: &PgPool, name: &str, slug: &str) -> AppResult<Tenant> {
    let tenant = sqlx::query_as::<_, Tenant>(
        r#"
        INSERT INTO tenants (name, slug)
        VALUES ($1, $2)
        RETURNING id, name, slug, created_at, updated_at
        "#,
    )
    .bind(name)
    .bind(slug)
    .fetch_one(db)
    .await?;
    Ok(tenant)
}
