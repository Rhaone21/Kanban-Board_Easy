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
use super::cards::get_card_board;

#[derive(Serialize, sqlx::FromRow)]
pub struct Comment {
    pub id: String,
    pub card_id: String,
    pub user_id: String,
    pub user_name: String,
    pub content: String,
    pub created_at: String,
    pub updated_at: Option<String>,
}

#[derive(Deserialize)]
pub struct CreateCommentRequest {
    pub content: String,
}

#[derive(Deserialize)]
pub struct UpdateCommentRequest {
    pub content: String,
}

pub async fn list_comments(
    State(state): State<AppState>,
    user: AuthUser,
    Path(card_id): Path<String>,
) -> Result<Json<Vec<Comment>>> {
    let (_, board_id) = get_card_board(&state, &card_id).await?;
    ensure_board_member(&state, &board_id, &user.id).await?;

    let comments = sqlx::query_as::<_, Comment>(
        "SELECT c.id, c.card_id, c.user_id, u.name as user_name, c.content, c.created_at, c.updated_at
         FROM comments c JOIN users u ON u.id = c.user_id
         WHERE c.card_id = ? ORDER BY c.created_at ASC",
    )
    .bind(&card_id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(comments))
}

pub async fn create_comment(
    State(state): State<AppState>,
    user: AuthUser,
    Path(card_id): Path<String>,
    Json(body): Json<CreateCommentRequest>,
) -> Result<Json<Comment>> {
    let (_, board_id) = get_card_board(&state, &card_id).await?;
    ensure_board_member(&state, &board_id, &user.id).await?;

    if body.content.trim().is_empty() {
        return Err(AppError::BadRequest("Komentar tidak boleh kosong".into()));
    }

    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();

    sqlx::query(
        "INSERT INTO comments (id, card_id, user_id, content, created_at) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&card_id)
    .bind(&user.id)
    .bind(body.content.trim())
    .bind(&now)
    .execute(&state.db)
    .await?;

    let name: String = sqlx::query_scalar("SELECT name FROM users WHERE id = ?")
        .bind(&user.id)
        .fetch_one(&state.db)
        .await?;

    Ok(Json(Comment {
        id,
        card_id,
        user_id: user.id,
        user_name: name,
        content: body.content,
        created_at: now,
        updated_at: None,
    }))
}

pub async fn update_comment(
    State(state): State<AppState>,
    user: AuthUser,
    Path(comment_id): Path<String>,
    Json(body): Json<UpdateCommentRequest>,
) -> Result<Json<Comment>> {
    let (card_id, comment_user_id): (String, String) =
        sqlx::query_as("SELECT card_id, user_id FROM comments WHERE id = ?")
            .bind(&comment_id)
            .fetch_optional(&state.db)
            .await?
            .ok_or_else(|| AppError::NotFound("Komentar tidak ditemukan".into()))?;

    if comment_user_id != user.id {
        return Err(AppError::Forbidden);
    }

    let now = Utc::now().to_rfc3339();
    sqlx::query("UPDATE comments SET content = ?, updated_at = ? WHERE id = ?")
        .bind(body.content.trim())
        .bind(&now)
        .bind(&comment_id)
        .execute(&state.db)
        .await?;

    let name: String = sqlx::query_scalar("SELECT name FROM users WHERE id = ?")
        .bind(&user.id)
        .fetch_one(&state.db)
        .await?;

    Ok(Json(Comment {
        id: comment_id,
        card_id,
        user_id: user.id,
        user_name: name,
        content: body.content,
        created_at: String::new(),
        updated_at: Some(now),
    }))
}

pub async fn delete_comment(
    State(state): State<AppState>,
    user: AuthUser,
    Path(comment_id): Path<String>,
) -> Result<axum::http::StatusCode> {
    let comment_user_id: Option<String> =
        sqlx::query_scalar("SELECT user_id FROM comments WHERE id = ?")
            .bind(&comment_id)
            .fetch_optional(&state.db)
            .await?;

    match comment_user_id.as_deref() {
        Some(uid) if uid == user.id => {}
        Some(_) => return Err(AppError::Forbidden),
        None => return Err(AppError::NotFound("Komentar tidak ditemukan".into())),
    }

    sqlx::query("DELETE FROM comments WHERE id = ?")
        .bind(&comment_id)
        .execute(&state.db)
        .await?;

    Ok(axum::http::StatusCode::NO_CONTENT)
}
