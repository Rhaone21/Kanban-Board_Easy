use axum::{extract::State, Json};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    error::{AppError, Result},
    middleware::auth::{create_token, AuthUser},
    AppState,
};

#[derive(Deserialize)]
pub struct RegisterRequest {
    pub email: String,
    pub name: String,
    pub password: String,
}

#[derive(Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct AuthResponse {
    pub token: String,
    pub user: UserPayload,
}

#[derive(Serialize)]
pub struct UserPayload {
    pub id: String,
    pub email: String,
    pub name: String,
    pub avatar_url: Option<String>,
}

pub async fn register(
    State(state): State<AppState>,
    Json(body): Json<RegisterRequest>,
) -> Result<Json<AuthResponse>> {
    if body.email.trim().is_empty() || body.password.len() < 6 {
        return Err(AppError::BadRequest(
            "Email wajib diisi dan password minimal 6 karakter".into(),
        ));
    }

    let exists: Option<String> = sqlx::query_scalar("SELECT id FROM users WHERE email = ?")
        .bind(body.email.trim())
        .fetch_optional(&state.db)
        .await?;

    if exists.is_some() {
        return Err(AppError::Conflict("Email sudah terdaftar".into()));
    }

    let hash = bcrypt::hash(&body.password, bcrypt::DEFAULT_COST)
        .map_err(|e| AppError::Internal(e.into()))?;

    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();

    sqlx::query(
        "INSERT INTO users (id, email, name, password_hash, created_at) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(body.email.trim())
    .bind(body.name.trim())
    .bind(&hash)
    .bind(&now)
    .execute(&state.db)
    .await?;

    let token = create_token(&id, body.email.trim(), &state.config.jwt_secret)
        .map_err(|e| AppError::Internal(e))?;

    Ok(Json(AuthResponse {
        token,
        user: UserPayload {
            id,
            email: body.email,
            name: body.name,
            avatar_url: None,
        },
    }))
}

pub async fn login(
    State(state): State<AppState>,
    Json(body): Json<LoginRequest>,
) -> Result<Json<AuthResponse>> {
    let row = sqlx::query_as::<_, (String, String, String, Option<String>)>(
        "SELECT id, name, password_hash, avatar_url FROM users WHERE email = ?",
    )
    .bind(body.email.trim())
    .fetch_optional(&state.db)
    .await?
    .ok_or(AppError::Unauthorized)?;

    let (id, name, hash, avatar_url) = row;

    let valid = bcrypt::verify(&body.password, &hash).map_err(|e| AppError::Internal(e.into()))?;
    if !valid {
        return Err(AppError::Unauthorized);
    }

    let token = create_token(&id, body.email.trim(), &state.config.jwt_secret)
        .map_err(|e| AppError::Internal(e))?;

    Ok(Json(AuthResponse {
        token,
        user: UserPayload {
            id,
            email: body.email,
            name,
            avatar_url,
        },
    }))
}

pub async fn me(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<UserPayload>> {
    let row = sqlx::query_as::<_, (String, String, Option<String>)>(
        "SELECT email, name, avatar_url FROM users WHERE id = ?",
    )
    .bind(&user.id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("User not found".into()))?;

    Ok(Json(UserPayload {
        id: user.id,
        email: row.0,
        name: row.1,
        avatar_url: row.2,
    }))
}
