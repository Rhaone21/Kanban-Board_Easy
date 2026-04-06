mod api;
mod config;
mod db;
mod error;
mod middleware;

use axum::{
    routing::{delete, get, patch, post},
    Router,
};
use std::net::SocketAddr;
use tower_http::cors::{Any, CorsLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use api::ws::WsRooms;
use config::Config;
use sqlx::SqlitePool;

#[derive(Clone)]
pub struct AppState {
    pub db: SqlitePool,
    pub config: Config,
    pub ws_rooms: WsRooms,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG")
                .unwrap_or_else(|_| "kanban_backend=debug,tower_http=info".into()),
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = Config::from_env()?;
    tracing::info!("Starting server on port {}", config.port);

    let pool = db::create_pool(&config.database_url).await?;
    db::run_migrations(&pool).await?;
    tracing::info!("Database migrations applied");

    std::fs::create_dir_all(&config.upload_dir)?;

    let state = AppState {
        db: pool,
        config: config.clone(),
        ws_rooms: WsRooms::new(),
    };

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app = Router::new()
        // Auth
        .route("/api/auth/register", post(api::auth::register))
        .route("/api/auth/login", post(api::auth::login))
        .route("/api/auth/me", get(api::auth::me))
        // Boards
        .route("/api/boards", get(api::boards::list_boards).post(api::boards::create_board))
        .route(
            "/api/boards/:id",
            get(api::boards::get_board)
                .patch(api::boards::update_board)
                .delete(api::boards::delete_board),
        )
        .route(
            "/api/boards/:id/members",
            get(api::boards::list_members).post(api::boards::add_member),
        )
        .route("/api/boards/:id/members/:uid", delete(api::boards::remove_member))
        // Labels
        .route(
            "/api/boards/:id/labels",
            get(api::labels::list_labels).post(api::labels::create_label),
        )
        .route(
            "/api/labels/:id",
            patch(api::labels::update_label).delete(api::labels::delete_label),
        )
        // Lists
        .route("/api/boards/:id/lists", post(api::lists::create_list))
        .route(
            "/api/lists/:id",
            patch(api::lists::update_list).delete(api::lists::delete_list),
        )
        // Cards
        .route("/api/lists/:id/cards", post(api::cards::create_card))
        .route(
            "/api/cards/:id",
            get(api::cards::get_card)
                .patch(api::cards::update_card)
                .delete(api::cards::delete_card),
        )
        .route("/api/cards/:id/move", post(api::cards::move_card))
        .route(
            "/api/cards/:id/members/:uid",
            post(api::cards::assign_member).delete(api::cards::unassign_member),
        )
        .route(
            "/api/cards/:id/labels/:lid",
            post(api::labels::add_card_label).delete(api::labels::remove_card_label),
        )
        // Checklists
        .route("/api/cards/:id/checklists", post(api::checklists::create_checklist))
        .route(
            "/api/checklists/:id",
            patch(api::checklists::update_checklist).delete(api::checklists::delete_checklist),
        )
        .route("/api/checklists/:id/items", post(api::checklists::create_item))
        .route(
            "/api/checklist-items/:id",
            patch(api::checklists::update_item).delete(api::checklists::delete_item),
        )
        // Comments
        .route(
            "/api/cards/:id/comments",
            get(api::comments::list_comments).post(api::comments::create_comment),
        )
        .route(
            "/api/comments/:id",
            patch(api::comments::update_comment).delete(api::comments::delete_comment),
        )
        // Card links
        .route("/api/cards/:id/links", post(api::cards::add_link))
        .route("/api/card-links/:id", patch(api::cards::update_link).delete(api::cards::delete_link))
        // Attachments
        .route("/api/cards/:id/attachments", post(api::attachments::upload_attachment))
        .route(
            "/api/attachments/:id",
            get(api::attachments::download_attachment).delete(api::attachments::delete_attachment),
        )
        // My Tasks + Search
        .route("/api/me/tasks", get(api::cards::my_tasks))
        .route("/api/search", get(api::search::search))
        // Google Sheets KPI
        .route("/api/boards/:id/gsheet/link", post(api::gsheets::link_sheet))
        .route("/api/boards/:id/gsheet/preview", get(api::gsheets::preview_kpi))
        .route("/api/boards/:id/gsheet/sync", post(api::gsheets::sync_sheet))
        // WebSocket
        .route("/ws/board/:id", get(api::ws::ws_handler))
        .layer(cors)
        .with_state(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], config.port));
    tracing::info!("Listening on {addr}");
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
