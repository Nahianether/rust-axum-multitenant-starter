# rust-axum-multitenant-starter

> An opinionated, production-ready **multi-tenant SaaS API starter** in Rust.
> Axum 0.7 · sqlx · PostgreSQL · JWT auth · workspace-scoped data isolation.

Building a SaaS in Rust shouldn't mean reinventing the same multi-tenant plumbing every time — auth, tenant resolution, row-level isolation, migrations, error handling. This starter ships the boring 70% so you can focus on your actual domain.

## What's in the box

- 🦀 **Axum 0.7** with structured route modules
- 🔐 **JWT-based auth** with email/password + refresh tokens
- 🏢 **Tenant isolation** via discriminator column (`tenant_id`) — every query scoped automatically through extractors
- 🗄️ **PostgreSQL** via `sqlx` (compile-time checked queries)
- 📦 **SQL migrations** with `sqlx migrate`
- 🪵 **`tracing`** with JSON logs for production
- 💥 **Typed errors** mapped to consistent JSON responses
- 🩺 **Health endpoint** for readiness/liveness probes
- 🧪 Layout that scales from one binary to multiple crates

## Project layout

```
src/
├── main.rs               # bootstrap: config, db pool, router, listener
├── config.rs             # env-driven config (dotenvy + figment-style)
├── db.rs                 # sqlx pool, migrations
├── error.rs              # AppError + IntoResponse
├── auth/
│   ├── mod.rs
│   ├── jwt.rs            # sign/verify JWTs
│   └── middleware.rs     # Extract<AuthUser> for protected routes
├── tenant/
│   ├── mod.rs
│   ├── model.rs          # Tenant, TenantId types
│   └── repository.rs     # tenant CRUD
└── routes/
    ├── mod.rs            # router builder
    ├── health.rs
    ├── tenants.rs
    └── users.rs

migrations/
├── 0001_init_tenants.sql
└── 0002_users.sql
```

## Multi-tenancy model

This starter uses the **shared database, shared schema, tenant discriminator** pattern:

- Every business table has a `tenant_id UUID NOT NULL REFERENCES tenants(id)` column
- An `AuthUser` extractor injects the current tenant into every request
- Repositories require a `tenant_id` parameter — you cannot write a query that forgets it without disabling type-checking

This is the simplest, most operationally cheap model. Upgrade to **schema-per-tenant** or **database-per-tenant** later by swapping the `db` module — the route/handler code does not change.

## Quick start

```bash
# 1. Postgres
docker run -d --name pg -e POSTGRES_PASSWORD=dev -p 5432:5432 postgres:16

# 2. Env
cp .env.example .env

# 3. Migrate
cargo install sqlx-cli --no-default-features --features postgres
sqlx migrate run

# 4. Run
cargo run
```

The server listens on `http://localhost:8080`.

## API surface (v0.1)

| Method | Path | Description |
|---|---|---|
| `POST` | `/auth/register` | Create a new tenant + first admin user |
| `POST` | `/auth/login` | Exchange email/password for JWT |
| `GET`  | `/me` | Current authenticated user |
| `GET`  | `/tenants/me` | Current tenant |
| `GET`  | `/users` | List users in current tenant |
| `GET`  | `/health` | Readiness probe |

## Roadmap

- [ ] v0.1 — auth, tenant model, basic routes shipped
- [ ] v0.2 — refresh tokens, password reset flow
- [ ] v0.3 — RBAC (owner / admin / member roles)
- [ ] v0.4 — audit log table, request ID propagation
- [ ] v0.5 — OpenAPI spec via `utoipa`

## License

MIT — see [LICENSE](./LICENSE).
