use axum::{
    extract::{Path, State},
    Json,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    error::{AppError, Result},
    middleware::auth::AuthUser,
    AppState,
};

use super::boards::ensure_board_member;
use super::cards::get_card_board;

#[derive(Serialize, sqlx::FromRow)]
pub struct Label {
    pub id: String,
    pub board_id: String,
    pub name: Option<String>,
    pub color: String,
}

#[derive(Deserialize)]
pub struct CreateLabelRequest {
    pub name: Option<String>,
    pub color: String,
}

#[derive(Deserialize)]
pub struct UpdateLabelRequest {
    pub name: Option<String>,
    pub color: Option<String>,
}

pub async fn list_labels(
    State(state): State<AppState>,
    user: AuthUser,
    Path(board_id): Path<String>,
) -> Result<Json<Vec<Label>>> {
    ensure_board_member(&state, &board_id, &user.id).await?;

    let labels = sqlx::query_as::<_, Label>(
        "SELECT id, board_id, name, color FROM labels WHERE board_id = ?",
    )
    .bind(&board_id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(labels))
}

pub async fn create_label(
    State(state): State<AppState>,
    user: AuthUser,
    Path(board_id): Path<String>,
    Json(body): Json<CreateLabelRequest>,
) -> Result<Json<Label>> {
    ensure_board_member(&state, &board_id, &user.id).await?;

    let id = Uuid::new_v4().to_string();

    sqlx::query("INSERT INTO labels (id, board_id, name, color) VALUES (?, ?, ?, ?)")
        .bind(&id)
        .bind(&board_id)
        .bind(&body.name)
        .bind(&body.color)
        .execute(&state.db)
        .await?;

    Ok(Json(Label {
        id,
        board_id,
        name: body.name,
        color: body.color,
    }))
}

pub async fn update_label(
    State(state): State<AppState>,
    user: AuthUser,
    Path(label_id): Path<String>,
    Json(body): Json<UpdateLabelRequest>,
) -> Result<Json<Label>> {
    let board_id: String =
        sqlx::query_scalar("SELECT board_id FROM labels WHERE id = ?")
            .bind(&label_id)
            .fetch_optional(&state.db)
            .await?
            .ok_or_else(|| AppError::NotFound("Label tidak ditemukan".into()))?;

    ensure_board_member(&state, &board_id, &user.id).await?;

    if let Some(ref name) = body.name {
        sqlx::query("UPDATE labels SET name = ? WHERE id = ?")
            .bind(name)
            .bind(&label_id)
            .execute(&state.db)
            .await?;
    }
    if let Some(ref color) = body.color {
        sqlx::query("UPDATE labels SET color = ? WHERE id = ?")
            .bind(color)
            .bind(&label_id)
            .execute(&state.db)
            .await?;
    }

    let label = sqlx::query_as::<_, Label>(
        "SELECT id, board_id, name, color FROM labels WHERE id = ?",
    )
    .bind(&label_id)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(label))
}

pub async fn delete_label(
    State(state): State<AppState>,
    user: AuthUser,
    Path(label_id): Path<String>,
) -> Result<axum::http::StatusCode> {
    let board_id: String =
        sqlx::query_scalar("SELECT board_id FROM labels WHERE id = ?")
            .bind(&label_id)
            .fetch_optional(&state.db)
            .await?
            .ok_or_else(|| AppError::NotFound("Label tidak ditemukan".into()))?;

    ensure_board_member(&state, &board_id, &user.id).await?;

    sqlx::query("DELETE FROM labels WHERE id = ?")
        .bind(&label_id)
        .execute(&state.db)
        .await?;

    Ok(axum::http::StatusCode::NO_CONTENT)
}

pub async fn add_card_label(
    State(state): State<AppState>,
    user: AuthUser,
    Path((card_id, label_id)): Path<(String, String)>,
) -> Result<axum::http::StatusCode> {
    let (_, board_id) = get_card_board(&state, &card_id).await?;
    ensure_board_member(&state, &board_id, &user.id).await?;

    sqlx::query("INSERT OR IGNORE INTO card_labels (card_id, label_id) VALUES (?, ?)")
        .bind(&card_id)
        .bind(&label_id)
        .execute(&state.db)
        .await?;

    Ok(axum::http::StatusCode::NO_CONTENT)
}

pub async fn remove_card_label(
    State(state): State<AppState>,
    user: AuthUser,
    Path((card_id, label_id)): Path<(String, String)>,
) -> Result<axum::http::StatusCode> {
    let (_, board_id) = get_card_board(&state, &card_id).await?;
    ensure_board_member(&state, &board_id, &user.id).await?;

    sqlx::query("DELETE FROM card_labels WHERE card_id = ? AND label_id = ?")
        .bind(&card_id)
        .bind(&label_id)
        .execute(&state.db)
        .await?;

    Ok(axum::http::StatusCode::NO_CONTENT)
}
