use axum::{
    body::Body,
    extract::{Multipart, Path, State},
    http::{header, StatusCode},
    response::Response,
    Json,
};
use chrono::Utc;
use std::path::PathBuf;
use tokio::io::AsyncWriteExt;
use uuid::Uuid;

use crate::{
    error::{AppError, Result},
    middleware::auth::AuthUser,
    AppState,
};

use super::boards::ensure_board_member;
use super::cards::get_card_board;

pub async fn upload_attachment(
    State(state): State<AppState>,
    user: AuthUser,
    Path(card_id): Path<String>,
    mut multipart: Multipart,
) -> Result<Json<serde_json::Value>> {
    let (_, board_id) = get_card_board(&state, &card_id).await?;
    ensure_board_member(&state, &board_id, &user.id).await?;

    let upload_dir = PathBuf::from(&state.config.upload_dir);
    std::fs::create_dir_all(&upload_dir).map_err(|e| AppError::Internal(e.into()))?;

    while let Some(field) = multipart.next_field().await.map_err(|e| AppError::BadRequest(e.to_string()))? {
        let original_name = field
            .file_name()
            .unwrap_or("file")
            .to_string();

        let ext = std::path::Path::new(&original_name)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("");

        let stored_name = if ext.is_empty() {
            Uuid::new_v4().to_string()
        } else {
            format!("{}.{}", Uuid::new_v4(), ext)
        };

        let filepath = upload_dir.join(&stored_name);
        let data = field.bytes().await.map_err(|e| AppError::BadRequest(e.to_string()))?;
        let file_size = data.len() as i64;

        let mut file = tokio::fs::File::create(&filepath)
            .await
            .map_err(|e| AppError::Internal(e.into()))?;
        file.write_all(&data)
            .await
            .map_err(|e| AppError::Internal(e.into()))?;

        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        let stored_path = stored_name.clone();

        sqlx::query(
            "INSERT INTO attachments (id, card_id, user_id, filename, filepath, file_size, created_at)
             VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&id)
        .bind(&card_id)
        .bind(&user.id)
        .bind(&original_name)
        .bind(&stored_path)
        .bind(file_size)
        .bind(&now)
        .execute(&state.db)
        .await?;

        return Ok(Json(serde_json::json!({
            "id": id,
            "card_id": card_id,
            "filename": original_name,
            "file_size": file_size,
            "created_at": now,
        })));
    }

    Err(AppError::BadRequest("Tidak ada file yang dikirim".into()))
}

pub async fn download_attachment(
    State(state): State<AppState>,
    user: AuthUser,
    Path(attachment_id): Path<String>,
) -> Result<Response> {
    let row: Option<(String, String, String)> = sqlx::query_as(
        "SELECT a.filename, a.filepath, l.board_id
         FROM attachments a
         JOIN cards c ON c.id = a.card_id
         JOIN lists l ON l.id = c.list_id
         WHERE a.id = ?",
    )
    .bind(&attachment_id)
    .fetch_optional(&state.db)
    .await?;

    let (filename, filepath, board_id) =
        row.ok_or_else(|| AppError::NotFound("Attachment tidak ditemukan".into()))?;

    ensure_board_member(&state, &board_id, &user.id).await?;

    let full_path = PathBuf::from(&state.config.upload_dir).join(&filepath);
    let data = tokio::fs::read(&full_path)
        .await
        .map_err(|_| AppError::NotFound("File tidak ditemukan di disk".into()))?;

    let content_disposition = format!("attachment; filename=\"{}\"", filename);

    Ok(Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_DISPOSITION, content_disposition)
        .header(header::CONTENT_TYPE, "application/octet-stream")
        .body(Body::from(data))
        .unwrap())
}

pub async fn delete_attachment(
    State(state): State<AppState>,
    user: AuthUser,
    Path(attachment_id): Path<String>,
) -> Result<StatusCode> {
    let row: Option<(String, String)> =
        sqlx::query_as("SELECT user_id, filepath FROM attachments WHERE id = ?")
            .bind(&attachment_id)
            .fetch_optional(&state.db)
            .await?;

    let (owner_id, filepath) =
        row.ok_or_else(|| AppError::NotFound("Attachment tidak ditemukan".into()))?;

    if owner_id != user.id {
        return Err(AppError::Forbidden);
    }

    // Remove from disk (ignore errors if file already gone)
    let full_path = PathBuf::from(&state.config.upload_dir).join(&filepath);
    let _ = tokio::fs::remove_file(&full_path).await;

    sqlx::query("DELETE FROM attachments WHERE id = ?")
        .bind(&attachment_id)
        .execute(&state.db)
        .await?;

    Ok(StatusCode::NO_CONTENT)
}
