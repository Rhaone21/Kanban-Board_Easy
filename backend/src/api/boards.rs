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

#[derive(Serialize, sqlx::FromRow)]
pub struct Board {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub owner_id: String,
    pub bg_color: String,
    pub bg_image: Option<String>,
    pub icon: Option<String>,
    pub created_at: String,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct BoardMember {
    pub user_id: String,
    pub name: String,
    pub email: String,
    pub avatar_url: Option<String>,
    pub role: String,
}

#[derive(Deserialize)]
pub struct CreateBoardRequest {
    pub name: String,
    pub description: Option<String>,
    pub bg_color: Option<String>,
}

#[derive(Deserialize)]
pub struct UpdateBoardRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub bg_color: Option<String>,
    pub bg_image: Option<String>,
    pub icon: Option<String>,
}

#[derive(Deserialize)]
pub struct AddMemberRequest {
    pub email: String,
    pub role: Option<String>,
}

pub async fn list_boards(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<Vec<Board>>> {
    let boards = sqlx::query_as::<_, Board>(
        "SELECT b.id, b.name, b.description, b.owner_id, b.bg_color, b.bg_image, b.icon, b.created_at
         FROM boards b
         JOIN board_members bm ON bm.board_id = b.id
         WHERE bm.user_id = ?
         ORDER BY b.created_at DESC",
    )
    .bind(&user.id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(boards))
}

pub async fn create_board(
    State(state): State<AppState>,
    user: AuthUser,
    Json(body): Json<CreateBoardRequest>,
) -> Result<Json<Board>> {
    if body.name.trim().is_empty() {
        return Err(AppError::BadRequest("Nama board wajib diisi".into()));
    }

    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    let bg_color = body.bg_color.unwrap_or_else(|| "#0079BF".to_string());

    sqlx::query(
        "INSERT INTO boards (id, name, description, owner_id, bg_color, created_at)
         VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(body.name.trim())
    .bind(&body.description)
    .bind(&user.id)
    .bind(&bg_color)
    .bind(&now)
    .execute(&state.db)
    .await?;

    // Owner auto-added as admin member
    sqlx::query(
        "INSERT INTO board_members (board_id, user_id, role) VALUES (?, ?, 'admin')",
    )
    .bind(&id)
    .bind(&user.id)
    .execute(&state.db)
    .await?;

    let board = Board {
        id,
        name: body.name,
        description: body.description,
        owner_id: user.id,
        bg_color,
        bg_image: None,
        icon: None,
        created_at: now,
    };

    Ok(Json(board))
}

pub async fn get_board(
    State(state): State<AppState>,
    user: AuthUser,
    Path(board_id): Path<String>,
) -> Result<Json<serde_json::Value>> {
    ensure_board_member(&state, &board_id, &user.id).await?;

    let board = sqlx::query_as::<_, Board>(
        "SELECT id, name, description, owner_id, bg_color, bg_image, icon, created_at
         FROM boards WHERE id = ?",
    )
    .bind(&board_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Board tidak ditemukan".into()))?;

    // Fetch lists with cards
    let lists = sqlx::query_as::<_, (String, String, f64)>(
        "SELECT id, name, position FROM lists WHERE board_id = ? AND archived = 0 ORDER BY position",
    )
    .bind(&board_id)
    .fetch_all(&state.db)
    .await?;

    let mut lists_json = Vec::new();
    for (list_id, list_name, list_pos) in lists {
        let cards = sqlx::query_as::<_, (String, String, Option<String>, f64, Option<String>, i64)>(
            "SELECT id, title, description, position, due_date, completed
             FROM cards WHERE list_id = ? AND archived = 0 ORDER BY position",
        )
        .bind(&list_id)
        .fetch_all(&state.db)
        .await?;

        let cards_json: Vec<serde_json::Value> = cards
            .into_iter()
            .map(|(cid, title, desc, pos, due, completed)| {
                serde_json::json!({
                    "id": cid,
                    "title": title,
                    "description": desc,
                    "position": pos,
                    "due_date": due,
                    "completed": completed == 1,
                    "list_id": list_id,
                })
            })
            .collect();

        lists_json.push(serde_json::json!({
            "id": list_id,
            "name": list_name,
            "position": list_pos,
            "board_id": board_id,
            "cards": cards_json,
        }));
    }

    Ok(Json(serde_json::json!({
        "id": board.id,
        "name": board.name,
        "description": board.description,
        "owner_id": board.owner_id,
        "bg_color": board.bg_color,
        "bg_image": board.bg_image,
        "created_at": board.created_at,
        "lists": lists_json,
    })))
}

pub async fn update_board(
    State(state): State<AppState>,
    user: AuthUser,
    Path(board_id): Path<String>,
    Json(body): Json<UpdateBoardRequest>,
) -> Result<Json<Board>> {
    ensure_board_admin(&state, &board_id, &user.id).await?;

    if let Some(ref name) = body.name {
        sqlx::query("UPDATE boards SET name = ? WHERE id = ?")
            .bind(name.trim())
            .bind(&board_id)
            .execute(&state.db)
            .await?;
    }
    if let Some(ref desc) = body.description {
        sqlx::query("UPDATE boards SET description = ? WHERE id = ?")
            .bind(desc)
            .bind(&board_id)
            .execute(&state.db)
            .await?;
    }
    if let Some(ref color) = body.bg_color {
        sqlx::query("UPDATE boards SET bg_color = ? WHERE id = ?")
            .bind(color)
            .bind(&board_id)
            .execute(&state.db)
            .await?;
    }
    if let Some(ref img) = body.bg_image {
        sqlx::query("UPDATE boards SET bg_image = ? WHERE id = ?")
            .bind(img)
            .bind(&board_id)
            .execute(&state.db)
            .await?;
    }
    if let Some(ref icn) = body.icon {
        sqlx::query("UPDATE boards SET icon = ? WHERE id = ?")
            .bind(icn)
            .bind(&board_id)
            .execute(&state.db)
            .await?;
    }

    let board = sqlx::query_as::<_, Board>(
        "SELECT id, name, description, owner_id, bg_color, bg_image, icon, created_at FROM boards WHERE id = ?",
    )
    .bind(&board_id)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(board))
}

pub async fn delete_board(
    State(state): State<AppState>,
    user: AuthUser,
    Path(board_id): Path<String>,
) -> Result<axum::http::StatusCode> {
    let owner: Option<String> =
        sqlx::query_scalar("SELECT owner_id FROM boards WHERE id = ?")
            .bind(&board_id)
            .fetch_optional(&state.db)
            .await?;

    if owner.as_deref() != Some(&user.id) {
        return Err(AppError::Forbidden);
    }

    sqlx::query("DELETE FROM boards WHERE id = ?")
        .bind(&board_id)
        .execute(&state.db)
        .await?;

    Ok(axum::http::StatusCode::NO_CONTENT)
}

pub async fn list_members(
    State(state): State<AppState>,
    user: AuthUser,
    Path(board_id): Path<String>,
) -> Result<Json<Vec<BoardMember>>> {
    ensure_board_member(&state, &board_id, &user.id).await?;

    let members = sqlx::query_as::<_, BoardMember>(
        "SELECT u.id as user_id, u.name, u.email, u.avatar_url, bm.role
         FROM board_members bm JOIN users u ON u.id = bm.user_id
         WHERE bm.board_id = ?",
    )
    .bind(&board_id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(members))
}

pub async fn add_member(
    State(state): State<AppState>,
    user: AuthUser,
    Path(board_id): Path<String>,
    Json(body): Json<AddMemberRequest>,
) -> Result<Json<BoardMember>> {
    ensure_board_admin(&state, &board_id, &user.id).await?;

    let target = sqlx::query_as::<_, (String, String, Option<String>)>(
        "SELECT id, name, avatar_url FROM users WHERE email = ?",
    )
    .bind(body.email.trim())
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("User dengan email tersebut tidak ditemukan".into()))?;

    let role = body.role.unwrap_or_else(|| "member".to_string());

    sqlx::query(
        "INSERT OR IGNORE INTO board_members (board_id, user_id, role) VALUES (?, ?, ?)",
    )
    .bind(&board_id)
    .bind(&target.0)
    .bind(&role)
    .execute(&state.db)
    .await?;

    Ok(Json(BoardMember {
        user_id: target.0,
        name: target.1,
        email: body.email,
        avatar_url: target.2,
        role,
    }))
}

pub async fn remove_member(
    State(state): State<AppState>,
    user: AuthUser,
    Path((board_id, target_uid)): Path<(String, String)>,
) -> Result<axum::http::StatusCode> {
    ensure_board_admin(&state, &board_id, &user.id).await?;

    // Cannot remove owner
    let owner: Option<String> =
        sqlx::query_scalar("SELECT owner_id FROM boards WHERE id = ?")
            .bind(&board_id)
            .fetch_optional(&state.db)
            .await?;

    if owner.as_deref() == Some(&target_uid) {
        return Err(AppError::BadRequest("Tidak bisa menghapus owner dari board".into()));
    }

    sqlx::query("DELETE FROM board_members WHERE board_id = ? AND user_id = ?")
        .bind(&board_id)
        .bind(&target_uid)
        .execute(&state.db)
        .await?;

    Ok(axum::http::StatusCode::NO_CONTENT)
}

// Helpers
pub async fn ensure_board_member(
    state: &AppState,
    board_id: &str,
    user_id: &str,
) -> Result<()> {
    let exists: Option<String> =
        sqlx::query_scalar("SELECT user_id FROM board_members WHERE board_id = ? AND user_id = ?")
            .bind(board_id)
            .bind(user_id)
            .fetch_optional(&state.db)
            .await?;

    if exists.is_none() {
        return Err(AppError::Forbidden);
    }
    Ok(())
}

pub async fn ensure_board_admin(
    state: &AppState,
    board_id: &str,
    user_id: &str,
) -> Result<()> {
    let role: Option<String> =
        sqlx::query_scalar("SELECT role FROM board_members WHERE board_id = ? AND user_id = ?")
            .bind(board_id)
            .bind(user_id)
            .fetch_optional(&state.db)
            .await?;

    match role.as_deref() {
        Some("admin") => Ok(()),
        Some(_) => Err(AppError::Forbidden),
        None => Err(AppError::Forbidden),
    }
}
