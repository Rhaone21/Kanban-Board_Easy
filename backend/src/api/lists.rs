use axum::{
    extract::{Path, State},
    Json,
};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    error::{AppError, Result},
    middleware::auth::AuthUser,
    AppState,
};

use super::boards::ensure_board_member;

#[derive(Serialize, sqlx::FromRow)]
pub struct List {
    pub id: String,
    pub board_id: String,
    pub name: String,
    pub position: f64,
    pub archived: i64,
    pub created_at: String,
}

#[derive(Deserialize)]
pub struct CreateListRequest {
    pub name: String,
}

#[derive(Deserialize)]
pub struct UpdateListRequest {
    pub name: Option<String>,
    pub position: Option<f64>,
}

pub async fn create_list(
    State(state): State<AppState>,
    user: AuthUser,
    Path(board_id): Path<String>,
    Json(body): Json<CreateListRequest>,
) -> Result<Json<List>> {
    ensure_board_member(&state, &board_id, &user.id).await?;

    if body.name.trim().is_empty() {
        return Err(AppError::BadRequest("Nama list wajib diisi".into()));
    }

    // Get max position
    let max_pos: Option<f64> =
        sqlx::query_scalar("SELECT MAX(position) FROM lists WHERE board_id = ? AND archived = 0")
            .bind(&board_id)
            .fetch_optional(&state.db)
            .await?
            .flatten();

    let position = max_pos.unwrap_or(0.0) + 1000.0;
    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();

    sqlx::query(
        "INSERT INTO lists (id, board_id, name, position, created_at) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&board_id)
    .bind(body.name.trim())
    .bind(position)
    .bind(&now)
    .execute(&state.db)
    .await?;

    Ok(Json(List {
        id,
        board_id,
        name: body.name,
        position,
        archived: 0,
        created_at: now,
    }))
}

pub async fn update_list(
    State(state): State<AppState>,
    user: AuthUser,
    Path(list_id): Path<String>,
    Json(body): Json<UpdateListRequest>,
) -> Result<Json<List>> {
    let board_id = get_list_board(&state, &list_id).await?;
    ensure_board_member(&state, &board_id, &user.id).await?;

    if let Some(ref name) = body.name {
        if !name.trim().is_empty() {
            sqlx::query("UPDATE lists SET name = ? WHERE id = ?")
                .bind(name.trim())
                .bind(&list_id)
                .execute(&state.db)
                .await?;
        }
    }
    if let Some(pos) = body.position {
        sqlx::query("UPDATE lists SET position = ? WHERE id = ?")
            .bind(pos)
            .bind(&list_id)
            .execute(&state.db)
            .await?;
    }

    let list = sqlx::query_as::<_, List>(
        "SELECT id, board_id, name, position, archived, created_at FROM lists WHERE id = ?",
    )
    .bind(&list_id)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(list))
}

pub async fn delete_list(
    State(state): State<AppState>,
    user: AuthUser,
    Path(list_id): Path<String>,
) -> Result<axum::http::StatusCode> {
    let board_id = get_list_board(&state, &list_id).await?;
    ensure_board_member(&state, &board_id, &user.id).await?;

    // Archive instead of hard delete
    sqlx::query("UPDATE lists SET archived = 1 WHERE id = ?")
        .bind(&list_id)
        .execute(&state.db)
        .await?;

    Ok(axum::http::StatusCode::NO_CONTENT)
}

async fn get_list_board(state: &AppState, list_id: &str) -> Result<String> {
    sqlx::query_scalar::<_, String>("SELECT board_id FROM lists WHERE id = ?")
        .bind(list_id)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound("List tidak ditemukan".into()))
}
