use axum::{
    extract::{Query, State},
    Json,
};
use serde::{Deserialize, Serialize};

use crate::{
    error::Result,
    middleware::auth::AuthUser,
    AppState,
};

#[derive(Deserialize)]
pub struct SearchQuery {
    pub q: String,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct SearchResult {
    pub id: String,
    pub title: String,
    pub board_id: String,
    pub board_name: String,
    pub list_name: String,
    pub progress: String,
    pub priority: String,
}

pub async fn search(
    State(state): State<AppState>,
    user: AuthUser,
    Query(params): Query<SearchQuery>,
) -> Result<Json<Vec<SearchResult>>> {
    if params.q.trim().is_empty() {
        return Ok(Json(vec![]));
    }

    let pattern = format!("%{}%", params.q.trim());

    let results = sqlx::query_as::<_, SearchResult>(
        "SELECT c.id, c.title, l.board_id, b.name as board_name, l.name as list_name,
                c.progress, c.priority
         FROM cards c
         JOIN lists l ON l.id = c.list_id
         JOIN boards b ON b.id = l.board_id
         JOIN board_members bm ON bm.board_id = b.id
         WHERE bm.user_id = ? AND c.archived = 0 AND l.archived = 0
           AND (c.title LIKE ? OR c.description LIKE ?)
         ORDER BY c.created_at DESC
         LIMIT 20",
    )
    .bind(&user.id)
    .bind(&pattern)
    .bind(&pattern)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(results))
}
