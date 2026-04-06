use axum::{
    extract::{Path, State},
    Json,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{
    error::{AppError, Result},
    middleware::auth::AuthUser,
    AppState,
};

use super::boards::ensure_board_member;

#[derive(Deserialize)]
pub struct LinkSheetRequest {
    pub sheet_id: String,
    pub sheet_name: Option<String>,
    pub creds_json: String, // raw service account JSON
}

#[derive(Serialize)]
pub struct KpiRow {
    pub card_id: String,
    pub card_title: String,
    pub board_name: String,
    pub list_name: String,
    pub assigned_to: String,
    pub start_date: Option<String>,
    pub due_date: Option<String>,
    pub priority: String,
    pub progress: String,
    pub completed: bool,
    pub completed_at: Option<String>,
    pub created_at: String,
}

pub async fn link_sheet(
    State(state): State<AppState>,
    user: AuthUser,
    Path(board_id): Path<String>,
    Json(body): Json<LinkSheetRequest>,
) -> Result<axum::http::StatusCode> {
    ensure_board_member(&state, &board_id, &user.id).await?;

    sqlx::query("UPDATE boards SET gsheet_id = ?, gsheet_creds = ? WHERE id = ?")
        .bind(&body.sheet_id)
        .bind(&body.creds_json)
        .bind(&board_id)
        .execute(&state.db)
        .await?;

    Ok(axum::http::StatusCode::NO_CONTENT)
}

pub async fn preview_kpi(
    State(state): State<AppState>,
    user: AuthUser,
    Path(board_id): Path<String>,
) -> Result<Json<Vec<KpiRow>>> {
    ensure_board_member(&state, &board_id, &user.id).await?;
    let rows = build_kpi_rows(&state, &board_id).await?;
    Ok(Json(rows))
}

pub async fn sync_sheet(
    State(state): State<AppState>,
    user: AuthUser,
    Path(board_id): Path<String>,
) -> Result<Json<serde_json::Value>> {
    ensure_board_member(&state, &board_id, &user.id).await?;

    let (sheet_id, creds_json): (Option<String>, Option<String>) =
        sqlx::query_as("SELECT gsheet_id, gsheet_creds FROM boards WHERE id = ?")
            .bind(&board_id)
            .fetch_optional(&state.db)
            .await?
            .ok_or_else(|| AppError::NotFound("Board tidak ditemukan".into()))?;

    let sheet_id = sheet_id
        .ok_or_else(|| AppError::BadRequest("Google Sheet belum di-link ke board ini".into()))?;
    let creds_json = creds_json
        .ok_or_else(|| AppError::BadRequest("Service account credentials belum diset".into()))?;

    let rows = build_kpi_rows(&state, &board_id).await?;

    // Get access token from service account
    let access_token = get_access_token(&creds_json).await
        .map_err(|e| AppError::Internal(e))?;

    // Build sheet values (header + data rows)
    let mut values: Vec<Vec<String>> = vec![vec![
        "Card".into(), "Board".into(), "List/Status".into(),
        "Assigned To".into(), "Start Date".into(), "Due Date".into(),
        "Priority".into(), "Progress".into(), "Completed".into(),
        "Completed At".into(), "Created At".into(),
    ]];

    for row in &rows {
        values.push(vec![
            row.card_title.clone(),
            row.board_name.clone(),
            row.list_name.clone(),
            row.assigned_to.clone(),
            row.start_date.clone().unwrap_or_default(),
            row.due_date.clone().unwrap_or_default(),
            row.priority.clone(),
            row.progress.clone(),
            if row.completed { "Yes".into() } else { "No".into() },
            row.completed_at.clone().unwrap_or_default(),
            row.created_at.clone(),
        ]);
    }

    // Write to Google Sheets via API v4
    let url = format!(
        "https://sheets.googleapis.com/v4/spreadsheets/{}/values/A1:K{}?valueInputOption=RAW",
        sheet_id,
        values.len()
    );

    let body = serde_json::json!({
        "range": format!("A1:K{}", values.len()),
        "majorDimension": "ROWS",
        "values": values,
    });

    let client = reqwest::Client::new();
    let resp = client
        .put(&url)
        .bearer_auth(&access_token)
        .json(&body)
        .send()
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

    if !resp.status().is_success() {
        let err_text = resp.text().await.unwrap_or_default();
        return Err(AppError::Internal(anyhow::anyhow!("Sheets API error: {}", err_text)));
    }

    Ok(Json(serde_json::json!({
        "synced_rows": rows.len(),
        "sheet_id": sheet_id,
    })))
}

async fn build_kpi_rows(state: &AppState, board_id: &str) -> Result<Vec<KpiRow>> {
    let cards = sqlx::query_as::<_, (String, String, String, String, Option<String>, Option<String>, String, String, i64, Option<String>, String)>(
        "SELECT c.id, c.title, l.name, b.name, c.start_date, c.due_date,
                c.priority, c.progress, c.completed, c.completed_at, c.created_at
         FROM cards c
         JOIN lists l ON l.id = c.list_id
         JOIN boards b ON b.id = l.board_id
         WHERE b.id = ? AND c.archived = 0
         ORDER BY l.position, c.position",
    )
    .bind(board_id)
    .fetch_all(&state.db)
    .await?;

    let mut rows = Vec::new();
    for (card_id, title, list_name, board_name, start_date, due_date, priority, progress, completed, completed_at, created_at) in cards {
        // Get assigned members
        let members: Vec<String> = sqlx::query_scalar(
            "SELECT u.name FROM card_members cm JOIN users u ON u.id = cm.user_id WHERE cm.card_id = ?",
        )
        .bind(&card_id)
        .fetch_all(&state.db)
        .await?;

        rows.push(KpiRow {
            card_id,
            card_title: title,
            board_name,
            list_name,
            assigned_to: members.join(", "),
            start_date,
            due_date,
            priority,
            progress,
            completed: completed == 1,
            completed_at,
            created_at,
        });
    }

    Ok(rows)
}

async fn get_access_token(creds_json: &str) -> anyhow::Result<String> {
    use std::time::{SystemTime, UNIX_EPOCH};

    let creds: Value = serde_json::from_str(creds_json)?;

    let client_email = creds["client_email"]
        .as_str()
        .ok_or_else(|| anyhow::anyhow!("Missing client_email in credentials"))?;
    let private_key = creds["private_key"]
        .as_str()
        .ok_or_else(|| anyhow::anyhow!("Missing private_key in credentials"))?;

    let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();

    // Build JWT header + claims
    let header = base64_url(serde_json::json!({"alg":"RS256","typ":"JWT"}).to_string().as_bytes());
    let claims = base64_url(serde_json::json!({
        "iss": client_email,
        "scope": "https://www.googleapis.com/auth/spreadsheets",
        "aud": "https://oauth2.googleapis.com/token",
        "exp": now + 3600,
        "iat": now,
    }).to_string().as_bytes());

    let signing_input = format!("{}.{}", header, claims);

    // Sign with RS256 using the private key via reqwest + ring or just use a simple approach
    // For simplicity, use the google-oauth-token approach via HTTP
    // Actually sign using jsonwebtoken crate
    let key = jsonwebtoken::EncodingKey::from_rsa_pem(private_key.as_bytes())
        .map_err(|e| anyhow::anyhow!("Invalid RSA key: {}", e))?;

    let mut header_jwt = jsonwebtoken::Header::new(jsonwebtoken::Algorithm::RS256);
    header_jwt.typ = Some("JWT".into());

    #[derive(serde::Serialize)]
    struct GoogleClaims {
        iss: String,
        scope: String,
        aud: String,
        exp: u64,
        iat: u64,
    }

    let token = jsonwebtoken::encode(
        &header_jwt,
        &GoogleClaims {
            iss: client_email.into(),
            scope: "https://www.googleapis.com/auth/spreadsheets".into(),
            aud: "https://oauth2.googleapis.com/token".into(),
            exp: now + 3600,
            iat: now,
        },
        &key,
    )?;

    // Exchange JWT for access token
    let client = reqwest::Client::new();
    let resp = client
        .post("https://oauth2.googleapis.com/token")
        .form(&[
            ("grant_type", "urn:ietf:params:oauth:grant-type:jwt-bearer"),
            ("assertion", &token),
        ])
        .send()
        .await?
        .json::<Value>()
        .await?;

    resp["access_token"]
        .as_str()
        .map(|s| s.to_string())
        .ok_or_else(|| anyhow::anyhow!("Failed to get access_token: {:?}", resp))
}

fn base64_url(data: &[u8]) -> String {
    use std::fmt::Write;
    let encoded = data
        .iter()
        .fold(String::new(), |mut s, b| {
            write!(s, "{:02x}", b).unwrap();
            s
        });
    // This is just a placeholder — actual base64url encoding handled by jsonwebtoken
    encoded
}

// Remove the unused base64_url fn above, it's not actually needed
// jsonwebtoken handles all encoding internally
