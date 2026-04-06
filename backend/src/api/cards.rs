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

#[derive(Serialize)]
pub struct CardDetail {
    pub id: String,
    pub list_id: String,
    pub board_id: String,
    pub title: String,
    pub description: Option<String>,
    pub position: f64,
    pub start_date: Option<String>,
    pub due_date: Option<String>,
    pub priority: String,
    pub progress: String,
    pub completed: bool,
    pub completed_at: Option<String>,
    pub archived: bool,
    pub created_at: String,
    pub members: Vec<CardMemberInfo>,
    pub labels: Vec<LabelInfo>,
    pub checklists: Vec<ChecklistInfo>,
    pub comments: Vec<CommentInfo>,
    pub attachments: Vec<AttachmentInfo>,
    pub links: Vec<CardLinkInfo>,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct CardMemberInfo {
    pub user_id: String,
    pub name: String,
    pub avatar_url: Option<String>,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct LabelInfo {
    pub id: String,
    pub name: Option<String>,
    pub color: String,
}

#[derive(Serialize)]
pub struct ChecklistInfo {
    pub id: String,
    pub name: String,
    pub position: f64,
    pub items: Vec<ChecklistItemInfo>,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct ChecklistItemInfo {
    pub id: String,
    pub content: String,
    pub is_completed: bool,
    pub position: f64,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct CommentInfo {
    pub id: String,
    pub user_id: String,
    pub user_name: String,
    pub content: String,
    pub created_at: String,
    pub updated_at: Option<String>,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct AttachmentInfo {
    pub id: String,
    pub filename: String,
    pub file_size: Option<i64>,
    pub created_at: String,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct CardLinkInfo {
    pub id: String,
    pub card_id: String,
    pub url: String,
    pub title: Option<String>,
    pub created_at: String,
}

#[derive(Deserialize)]
pub struct AddLinkRequest {
    pub url: String,
    pub title: Option<String>,
}

#[derive(Deserialize)]
pub struct UpdateLinkRequest {
    pub url: Option<String>,
    pub title: Option<String>,
}

#[derive(Deserialize)]
pub struct CreateCardRequest {
    pub title: String,
    pub position: Option<f64>,
}

#[derive(Deserialize)]
pub struct UpdateCardRequest {
    pub title: Option<String>,
    pub description: Option<String>,
    pub start_date: Option<String>,
    pub due_date: Option<String>,
    pub priority: Option<String>,
    pub progress: Option<String>,
    pub completed: Option<bool>,
    pub position: Option<f64>,
}

#[derive(Deserialize)]
pub struct MoveCardRequest {
    pub list_id: String,
    pub position: f64,
}

pub async fn create_card(
    State(state): State<AppState>,
    user: AuthUser,
    Path(list_id): Path<String>,
    Json(body): Json<CreateCardRequest>,
) -> Result<Json<serde_json::Value>> {
    let board_id = get_list_board(&state, &list_id).await?;
    ensure_board_member(&state, &board_id, &user.id).await?;

    if body.title.trim().is_empty() {
        return Err(AppError::BadRequest("Judul card wajib diisi".into()));
    }

    let position = match body.position {
        Some(p) => p,
        None => {
            let max: Option<f64> = sqlx::query_scalar(
                "SELECT MAX(position) FROM cards WHERE list_id = ? AND archived = 0",
            )
            .bind(&list_id)
            .fetch_optional(&state.db)
            .await?
            .flatten();
            max.unwrap_or(0.0) + 1000.0
        }
    };

    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();

    sqlx::query(
        "INSERT INTO cards (id, list_id, title, position, created_at) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&list_id)
    .bind(body.title.trim())
    .bind(position)
    .bind(&now)
    .execute(&state.db)
    .await?;

    log_activity(&state, &board_id, Some(&id), &user.id, "card:created", None).await;

    Ok(Json(serde_json::json!({
        "id": id,
        "list_id": list_id,
        "board_id": board_id,
        "title": body.title.trim(),
        "description": null,
        "position": position,
        "start_date": null,
        "due_date": null,
        "priority": "medium",
        "progress": "not_started",
        "completed": false,
        "archived": false,
        "created_at": now,
    })))
}

pub async fn get_card(
    State(state): State<AppState>,
    user: AuthUser,
    Path(card_id): Path<String>,
) -> Result<Json<CardDetail>> {
    let row = sqlx::query_as::<_, (String, String, String, String, f64, Option<String>, Option<String>, String, String, i64, Option<String>, i64, String)>(
        "SELECT c.id, c.list_id, l.board_id, c.title, c.position, c.start_date, c.due_date, c.priority, c.progress, c.completed, c.completed_at, c.archived, c.created_at
         FROM cards c JOIN lists l ON l.id = c.list_id WHERE c.id = ?",
    )
    .bind(&card_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Card tidak ditemukan".into()))?;

    ensure_board_member(&state, &row.2, &user.id).await?;

    let description: Option<String> =
        sqlx::query_scalar("SELECT description FROM cards WHERE id = ?")
            .bind(&card_id)
            .fetch_one(&state.db)
            .await?;

    let members = sqlx::query_as::<_, CardMemberInfo>(
        "SELECT u.id as user_id, u.name, u.avatar_url FROM card_members cm JOIN users u ON u.id = cm.user_id WHERE cm.card_id = ?",
    )
    .bind(&card_id)
    .fetch_all(&state.db)
    .await?;

    let labels = sqlx::query_as::<_, LabelInfo>(
        "SELECT l.id, l.name, l.color FROM card_labels cl JOIN labels l ON l.id = cl.label_id WHERE cl.card_id = ?",
    )
    .bind(&card_id)
    .fetch_all(&state.db)
    .await?;

    // Checklists
    let cl_rows = sqlx::query_as::<_, (String, String, f64)>(
        "SELECT id, name, position FROM checklists WHERE card_id = ? ORDER BY position",
    )
    .bind(&card_id)
    .fetch_all(&state.db)
    .await?;

    let mut checklists = Vec::new();
    for (cl_id, cl_name, cl_pos) in cl_rows {
        let items = sqlx::query_as::<_, (String, String, i64, f64)>(
            "SELECT id, content, is_completed, position FROM checklist_items WHERE checklist_id = ? ORDER BY position",
        )
        .bind(&cl_id)
        .fetch_all(&state.db)
        .await?;

        checklists.push(ChecklistInfo {
            id: cl_id,
            name: cl_name,
            position: cl_pos,
            items: items
                .into_iter()
                .map(|(id, content, done, pos)| ChecklistItemInfo {
                    id,
                    content,
                    is_completed: done == 1,
                    position: pos,
                })
                .collect(),
        });
    }

    let comments = sqlx::query_as::<_, CommentInfo>(
        "SELECT c.id, c.user_id, u.name as user_name, c.content, c.created_at, c.updated_at
         FROM comments c JOIN users u ON u.id = c.user_id
         WHERE c.card_id = ? ORDER BY c.created_at ASC",
    )
    .bind(&card_id)
    .fetch_all(&state.db)
    .await?;

    let attachments = sqlx::query_as::<_, AttachmentInfo>(
        "SELECT id, filename, file_size, created_at FROM attachments WHERE card_id = ? ORDER BY created_at DESC",
    )
    .bind(&card_id)
    .fetch_all(&state.db)
    .await?;

    let links = sqlx::query_as::<_, CardLinkInfo>(
        "SELECT id, card_id, url, title, created_at FROM card_links WHERE card_id = ? ORDER BY created_at DESC",
    )
    .bind(&card_id)
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();

    Ok(Json(CardDetail {
        id: row.0,
        list_id: row.1,
        board_id: row.2,
        title: row.3,
        description,
        position: row.4,
        start_date: row.5,
        due_date: row.6,
        priority: row.7,
        progress: row.8,
        completed: row.9 == 1,
        completed_at: row.10,
        archived: row.11 == 1,
        created_at: row.12,
        members,
        labels,
        checklists,
        comments,
        attachments,
        links,
    }))
}

pub async fn update_card(
    State(state): State<AppState>,
    user: AuthUser,
    Path(card_id): Path<String>,
    Json(body): Json<UpdateCardRequest>,
) -> Result<Json<serde_json::Value>> {
    let (list_id, board_id) = get_card_board(&state, &card_id).await?;
    ensure_board_member(&state, &board_id, &user.id).await?;

    if let Some(ref title) = body.title {
        sqlx::query("UPDATE cards SET title = ? WHERE id = ?")
            .bind(title.trim())
            .bind(&card_id)
            .execute(&state.db)
            .await?;
    }
    if let Some(ref desc) = body.description {
        sqlx::query("UPDATE cards SET description = ? WHERE id = ?")
            .bind(desc)
            .bind(&card_id)
            .execute(&state.db)
            .await?;
    }
    if body.start_date.is_some() {
        sqlx::query("UPDATE cards SET start_date = ? WHERE id = ?")
            .bind(&body.start_date)
            .bind(&card_id)
            .execute(&state.db)
            .await?;
    }
    if body.due_date.is_some() {
        sqlx::query("UPDATE cards SET due_date = ? WHERE id = ?")
            .bind(&body.due_date)
            .bind(&card_id)
            .execute(&state.db)
            .await?;
    }
    if let Some(ref priority) = body.priority {
        sqlx::query("UPDATE cards SET priority = ? WHERE id = ?")
            .bind(priority)
            .bind(&card_id)
            .execute(&state.db)
            .await?;
    }
    if let Some(ref progress) = body.progress {
        // Sync completed flag with progress
        let completed = if progress == "completed" { 1i64 } else { 0i64 };
        let completed_at = if progress == "completed" {
            Some(Utc::now().to_rfc3339())
        } else {
            None
        };
        sqlx::query("UPDATE cards SET progress = ?, completed = ?, completed_at = ? WHERE id = ?")
            .bind(progress)
            .bind(completed)
            .bind(&completed_at)
            .bind(&card_id)
            .execute(&state.db)
            .await?;
    }
    if let Some(completed) = body.completed {
        let now = if completed { Some(Utc::now().to_rfc3339()) } else { None };
        let progress = if completed { "completed" } else { "not_started" };
        sqlx::query("UPDATE cards SET completed = ?, completed_at = ?, progress = ? WHERE id = ?")
            .bind(completed as i64)
            .bind(&now)
            .bind(progress)
            .bind(&card_id)
            .execute(&state.db)
            .await?;
    }
    if let Some(pos) = body.position {
        sqlx::query("UPDATE cards SET position = ? WHERE id = ?")
            .bind(pos)
            .bind(&card_id)
            .execute(&state.db)
            .await?;
    }

    log_activity(&state, &board_id, Some(&card_id), &user.id, "card:updated", None).await;

    let row = sqlx::query_as::<_, (String, Option<String>, f64, Option<String>, Option<String>, String, String, i64, String)>(
        "SELECT title, description, position, start_date, due_date, priority, progress, completed, created_at FROM cards WHERE id = ?",
    )
    .bind(&card_id)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(serde_json::json!({
        "id": card_id,
        "list_id": list_id,
        "board_id": board_id,
        "title": row.0,
        "description": row.1,
        "position": row.2,
        "start_date": row.3,
        "due_date": row.4,
        "priority": row.5,
        "progress": row.6,
        "completed": row.7 == 1,
        "created_at": row.8,
    })))
}

pub async fn move_card(
    State(state): State<AppState>,
    user: AuthUser,
    Path(card_id): Path<String>,
    Json(body): Json<MoveCardRequest>,
) -> Result<Json<serde_json::Value>> {
    let (_, board_id) = get_card_board(&state, &card_id).await?;
    ensure_board_member(&state, &board_id, &user.id).await?;

    // Ensure target list exists and user is member of the target board
    let target_board_id: Option<String> =
        sqlx::query_scalar("SELECT board_id FROM lists WHERE id = ? AND archived = 0")
            .bind(&body.list_id)
            .fetch_optional(&state.db)
            .await?;

    let target_board_id = target_board_id
        .ok_or_else(|| AppError::NotFound("List tidak ditemukan".into()))?;
    ensure_board_member(&state, &target_board_id, &user.id).await?;

    sqlx::query("UPDATE cards SET list_id = ?, position = ? WHERE id = ?")
        .bind(&body.list_id)
        .bind(body.position)
        .bind(&card_id)
        .execute(&state.db)
        .await?;

    log_activity(&state, &board_id, Some(&card_id), &user.id, "card:moved", None).await;

    Ok(Json(serde_json::json!({
        "id": card_id,
        "list_id": body.list_id,
        "position": body.position,
    })))
}

pub async fn delete_card(
    State(state): State<AppState>,
    user: AuthUser,
    Path(card_id): Path<String>,
) -> Result<axum::http::StatusCode> {
    let (_, board_id) = get_card_board(&state, &card_id).await?;
    ensure_board_member(&state, &board_id, &user.id).await?;

    sqlx::query("UPDATE cards SET archived = 1 WHERE id = ?")
        .bind(&card_id)
        .execute(&state.db)
        .await?;

    Ok(axum::http::StatusCode::NO_CONTENT)
}

pub async fn assign_member(
    State(state): State<AppState>,
    user: AuthUser,
    Path((card_id, target_uid)): Path<(String, String)>,
) -> Result<axum::http::StatusCode> {
    let (_, board_id) = get_card_board(&state, &card_id).await?;
    ensure_board_member(&state, &board_id, &user.id).await?;
    ensure_board_member(&state, &board_id, &target_uid).await?;

    sqlx::query("INSERT OR IGNORE INTO card_members (card_id, user_id) VALUES (?, ?)")
        .bind(&card_id)
        .bind(&target_uid)
        .execute(&state.db)
        .await?;

    Ok(axum::http::StatusCode::NO_CONTENT)
}

pub async fn unassign_member(
    State(state): State<AppState>,
    user: AuthUser,
    Path((card_id, target_uid)): Path<(String, String)>,
) -> Result<axum::http::StatusCode> {
    let (_, board_id) = get_card_board(&state, &card_id).await?;
    ensure_board_member(&state, &board_id, &user.id).await?;

    sqlx::query("DELETE FROM card_members WHERE card_id = ? AND user_id = ?")
        .bind(&card_id)
        .bind(&target_uid)
        .execute(&state.db)
        .await?;

    Ok(axum::http::StatusCode::NO_CONTENT)
}

#[derive(Serialize, sqlx::FromRow)]
pub struct MyTask {
    pub id: String,
    pub title: String,
    pub list_id: String,
    pub list_name: String,
    pub board_id: String,
    pub board_name: String,
    pub due_date: Option<String>,
    pub priority: String,
    pub progress: String,
    pub completed: i64,
}

pub async fn my_tasks(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<Vec<MyTask>>> {
    let tasks = sqlx::query_as::<_, MyTask>(
        "SELECT c.id, c.title, c.list_id, l.name as list_name, b.id as board_id,
                b.name as board_name, c.due_date, c.priority, c.progress, c.completed
         FROM card_members cm
         JOIN cards c ON c.id = cm.card_id
         JOIN lists l ON l.id = c.list_id
         JOIN boards b ON b.id = l.board_id
         WHERE cm.user_id = ? AND c.archived = 0 AND l.archived = 0
         ORDER BY c.due_date ASC, c.created_at DESC",
    )
    .bind(&user.id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(tasks))
}

pub async fn add_link(
    State(state): State<AppState>,
    user: AuthUser,
    Path(card_id): Path<String>,
    Json(body): Json<AddLinkRequest>,
) -> Result<Json<CardLinkInfo>> {
    let (_, board_id) = get_card_board(&state, &card_id).await?;
    ensure_board_member(&state, &board_id, &user.id).await?;

    if body.url.trim().is_empty() {
        return Err(AppError::BadRequest("URL wajib diisi".into()));
    }

    let link_id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    sqlx::query(
        "INSERT INTO card_links (id, card_id, url, title, created_at) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(&link_id)
    .bind(&card_id)
    .bind(body.url.trim())
    .bind(&body.title)
    .bind(&now)
    .execute(&state.db)
    .await?;

    Ok(Json(CardLinkInfo {
        id: link_id,
        card_id,
        url: body.url.trim().to_string(),
        title: body.title,
        created_at: now,
    }))
}

pub async fn delete_link(
    State(state): State<AppState>,
    user: AuthUser,
    Path(link_id): Path<String>,
) -> Result<axum::http::StatusCode> {
    let card_id: Option<String> =
        sqlx::query_scalar("SELECT card_id FROM card_links WHERE id = ?")
            .bind(&link_id)
            .fetch_optional(&state.db)
            .await?;

    if let Some(cid) = card_id {
        let (_, board_id) = get_card_board(&state, &cid).await?;
        ensure_board_member(&state, &board_id, &user.id).await?;
    }

    sqlx::query("DELETE FROM card_links WHERE id = ?")
        .bind(&link_id)
        .execute(&state.db)
        .await?;

    Ok(axum::http::StatusCode::NO_CONTENT)
}


pub async fn update_link(
    State(state): State<AppState>,
    user: AuthUser,
    Path(link_id): Path<String>,
    Json(body): Json<UpdateLinkRequest>,
) -> Result<Json<CardLinkInfo>> {
    let row: Option<(String, String, Option<String>)> =
        sqlx::query_as("SELECT card_id, url, title FROM card_links WHERE id = ?")
            .bind(&link_id)
            .fetch_optional(&state.db)
            .await?;

    let (card_id, current_url, current_title) = row
        .ok_or_else(|| AppError::NotFound("Link tidak ditemukan".into()))?;

    let (_, board_id) = get_card_board(&state, &card_id).await?;
    ensure_board_member(&state, &board_id, &user.id).await?;

    let new_url = body.url.as_deref().unwrap_or(&current_url).to_string();
    let new_title = body.title.as_deref().or(current_title.as_deref()).map(|s| s.to_string());

    let now = chrono::Utc::now().to_rfc3339();
    sqlx::query("UPDATE card_links SET url = ?, title = ? WHERE id = ?")
        .bind(&new_url)
        .bind(&new_title)
        .bind(&link_id)
        .execute(&state.db)
        .await?;

    Ok(Json(CardLinkInfo {
        id: link_id,
        card_id,
        url: new_url,
        title: new_title,
        created_at: now,
    }))
}

// Helpers
pub async fn get_card_board(state: &AppState, card_id: &str) -> Result<(String, String)> {
    sqlx::query_as::<_, (String, String)>(
        "SELECT c.list_id, l.board_id FROM cards c JOIN lists l ON l.id = c.list_id WHERE c.id = ?",
    )
    .bind(card_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Card tidak ditemukan".into()))
}

async fn get_list_board(state: &AppState, list_id: &str) -> Result<String> {
    sqlx::query_scalar::<_, String>("SELECT board_id FROM lists WHERE id = ?")
        .bind(list_id)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound("List tidak ditemukan".into()))
}

pub async fn log_activity(
    state: &AppState,
    board_id: &str,
    card_id: Option<&str>,
    user_id: &str,
    action: &str,
    data: Option<&str>,
) {
    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    let _ = sqlx::query(
        "INSERT INTO activity_log (id, board_id, card_id, user_id, action, data, created_at) VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(board_id)
    .bind(card_id)
    .bind(user_id)
    .bind(action)
    .bind(data)
    .bind(&now)
    .execute(&state.db)
    .await;
}
