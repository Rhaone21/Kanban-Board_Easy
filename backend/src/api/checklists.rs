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
pub struct Checklist {
    pub id: String,
    pub card_id: String,
    pub name: String,
    pub position: f64,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct ChecklistItem {
    pub id: String,
    pub checklist_id: String,
    pub content: String,
    pub is_completed: bool,
    pub position: f64,
}

#[derive(Deserialize)]
pub struct CreateChecklistRequest {
    pub name: String,
}

#[derive(Deserialize)]
pub struct UpdateChecklistRequest {
    pub name: Option<String>,
}

#[derive(Deserialize)]
pub struct CreateItemRequest {
    pub content: String,
}

#[derive(Deserialize)]
pub struct UpdateItemRequest {
    pub content: Option<String>,
    pub is_completed: Option<bool>,
    pub position: Option<f64>,
}

pub async fn create_checklist(
    State(state): State<AppState>,
    user: AuthUser,
    Path(card_id): Path<String>,
    Json(body): Json<CreateChecklistRequest>,
) -> Result<Json<Checklist>> {
    let (_, board_id) = get_card_board(&state, &card_id).await?;
    ensure_board_member(&state, &board_id, &user.id).await?;

    let max_pos: Option<f64> =
        sqlx::query_scalar("SELECT MAX(position) FROM checklists WHERE card_id = ?")
            .bind(&card_id)
            .fetch_optional(&state.db)
            .await?
            .flatten();

    let position = max_pos.unwrap_or(0.0) + 1000.0;
    let id = Uuid::new_v4().to_string();

    sqlx::query(
        "INSERT INTO checklists (id, card_id, name, position) VALUES (?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&card_id)
    .bind(body.name.trim())
    .bind(position)
    .execute(&state.db)
    .await?;

    Ok(Json(Checklist {
        id,
        card_id,
        name: body.name,
        position,
    }))
}

pub async fn update_checklist(
    State(state): State<AppState>,
    user: AuthUser,
    Path(checklist_id): Path<String>,
    Json(body): Json<UpdateChecklistRequest>,
) -> Result<Json<Checklist>> {
    let card_id: String =
        sqlx::query_scalar("SELECT card_id FROM checklists WHERE id = ?")
            .bind(&checklist_id)
            .fetch_optional(&state.db)
            .await?
            .ok_or_else(|| AppError::NotFound("Checklist tidak ditemukan".into()))?;

    let (_, board_id) = get_card_board(&state, &card_id).await?;
    ensure_board_member(&state, &board_id, &user.id).await?;

    if let Some(ref name) = body.name {
        sqlx::query("UPDATE checklists SET name = ? WHERE id = ?")
            .bind(name.trim())
            .bind(&checklist_id)
            .execute(&state.db)
            .await?;
    }

    let cl = sqlx::query_as::<_, Checklist>(
        "SELECT id, card_id, name, position FROM checklists WHERE id = ?",
    )
    .bind(&checklist_id)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(cl))
}

pub async fn delete_checklist(
    State(state): State<AppState>,
    user: AuthUser,
    Path(checklist_id): Path<String>,
) -> Result<axum::http::StatusCode> {
    let card_id: String =
        sqlx::query_scalar("SELECT card_id FROM checklists WHERE id = ?")
            .bind(&checklist_id)
            .fetch_optional(&state.db)
            .await?
            .ok_or_else(|| AppError::NotFound("Checklist tidak ditemukan".into()))?;

    let (_, board_id) = get_card_board(&state, &card_id).await?;
    ensure_board_member(&state, &board_id, &user.id).await?;

    sqlx::query("DELETE FROM checklists WHERE id = ?")
        .bind(&checklist_id)
        .execute(&state.db)
        .await?;

    Ok(axum::http::StatusCode::NO_CONTENT)
}

pub async fn create_item(
    State(state): State<AppState>,
    user: AuthUser,
    Path(checklist_id): Path<String>,
    Json(body): Json<CreateItemRequest>,
) -> Result<Json<ChecklistItem>> {
    let card_id: String =
        sqlx::query_scalar("SELECT card_id FROM checklists WHERE id = ?")
            .bind(&checklist_id)
            .fetch_optional(&state.db)
            .await?
            .ok_or_else(|| AppError::NotFound("Checklist tidak ditemukan".into()))?;

    let (_, board_id) = get_card_board(&state, &card_id).await?;
    ensure_board_member(&state, &board_id, &user.id).await?;

    let max_pos: Option<f64> =
        sqlx::query_scalar("SELECT MAX(position) FROM checklist_items WHERE checklist_id = ?")
            .bind(&checklist_id)
            .fetch_optional(&state.db)
            .await?
            .flatten();

    let position = max_pos.unwrap_or(0.0) + 1000.0;
    let id = Uuid::new_v4().to_string();

    sqlx::query(
        "INSERT INTO checklist_items (id, checklist_id, content, position) VALUES (?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&checklist_id)
    .bind(body.content.trim())
    .bind(position)
    .execute(&state.db)
    .await?;

    Ok(Json(ChecklistItem {
        id,
        checklist_id,
        content: body.content,
        is_completed: false,
        position,
    }))
}

pub async fn update_item(
    State(state): State<AppState>,
    user: AuthUser,
    Path(item_id): Path<String>,
    Json(body): Json<UpdateItemRequest>,
) -> Result<Json<ChecklistItem>> {
    let (checklist_id, card_id): (String, String) = sqlx::query_as(
        "SELECT ci.checklist_id, cl.card_id FROM checklist_items ci JOIN checklists cl ON cl.id = ci.checklist_id WHERE ci.id = ?",
    )
    .bind(&item_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Item tidak ditemukan".into()))?;

    let (_, board_id) = get_card_board(&state, &card_id).await?;
    ensure_board_member(&state, &board_id, &user.id).await?;

    if let Some(ref content) = body.content {
        sqlx::query("UPDATE checklist_items SET content = ? WHERE id = ?")
            .bind(content.trim())
            .bind(&item_id)
            .execute(&state.db)
            .await?;
    }
    if let Some(done) = body.is_completed {
        sqlx::query("UPDATE checklist_items SET is_completed = ? WHERE id = ?")
            .bind(done as i64)
            .bind(&item_id)
            .execute(&state.db)
            .await?;
    }
    if let Some(pos) = body.position {
        sqlx::query("UPDATE checklist_items SET position = ? WHERE id = ?")
            .bind(pos)
            .bind(&item_id)
            .execute(&state.db)
            .await?;
    }

    let item = sqlx::query_as::<_, (String, i64, f64)>(
        "SELECT content, is_completed, position FROM checklist_items WHERE id = ?",
    )
    .bind(&item_id)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(ChecklistItem {
        id: item_id,
        checklist_id,
        content: item.0,
        is_completed: item.1 == 1,
        position: item.2,
    }))
}

pub async fn delete_item(
    State(state): State<AppState>,
    user: AuthUser,
    Path(item_id): Path<String>,
) -> Result<axum::http::StatusCode> {
    let card_id: String = sqlx::query_scalar(
        "SELECT cl.card_id FROM checklist_items ci JOIN checklists cl ON cl.id = ci.checklist_id WHERE ci.id = ?",
    )
    .bind(&item_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Item tidak ditemukan".into()))?;

    let (_, board_id) = get_card_board(&state, &card_id).await?;
    ensure_board_member(&state, &board_id, &user.id).await?;

    sqlx::query("DELETE FROM checklist_items WHERE id = ?")
        .bind(&item_id)
        .execute(&state.db)
        .await?;

    Ok(axum::http::StatusCode::NO_CONTENT)
}
