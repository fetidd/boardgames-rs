mod db;
mod handlers;
mod models;

use axum::{
    routing::{get, post},
    Router,
};
use std::sync::Arc;
use tera::Tera;
use tower_http::services::ServeDir;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use handlers::AppState;

#[tokio::main]
async fn main() {
    // Load environment variables
    dotenvy::dotenv().ok();

    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "boardgames_rs=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Get database URL from environment
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgresql://postgres:password@localhost/boardgames".to_string());

    // Create database pool
    let pool = db::create_pool(&database_url)
        .await
        .expect("Failed to create database pool");

    // Run migrations
    db::run_migrations(&pool)
        .await
        .expect("Failed to run migrations");

    tracing::info!("Database migrations completed successfully");

    // Initialize Tera templates
    let tera = Tera::new("templates/**/*.html").expect("Failed to initialize Tera templates");

    // Create app state
    let state = AppState {
        db: pool,
        tera: Arc::new(tera),
    };

    // Build router
    let app = Router::new()
        .route("/", get(handlers::index))
        .route("/browse", get(handlers::browse_games))
        .route("/add", get(handlers::show_add_game).post(handlers::add_game))
        .route(
            "/edit/:id",
            get(handlers::show_edit_game).post(handlers::update_game),
        )
        .route("/delete/:id", post(handlers::delete_game))
        .route("/search", get(handlers::search_games))
        .route("/suggester", get(handlers::show_suggester))
        .route("/suggest", get(handlers::suggest_game))
        .route("/api/games", get(handlers::api_list_games))
        .route("/api/games/:id", get(handlers::api_get_game))
        .nest_service("/static", ServeDir::new("static"))
        .with_state(state);

    // Get server configuration from environment
    let host = std::env::var("SERVER_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let port = std::env::var("SERVER_PORT").unwrap_or_else(|_| "3000".to_string());
    let addr = format!("{}:{}", host, port);

    tracing::info!("Starting server on {}", addr);

    // Run the server
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("Failed to bind to address");

    axum::serve(listener, app)
        .await
        .expect("Failed to start server");
}
