use axum::{
    extract::{Path, Query, State},
    response::{Html, IntoResponse, Redirect},
    Form, Json,
};
use serde_json::json;
use std::sync::Arc;
use tera::{Context, Tera};
use uuid::Uuid;

use crate::db::{self, DbPool};
use crate::models::{BoardGame, CreateBoardGame, SearchQuery, SuggesterQuery, UpdateBoardGame};

#[derive(Clone)]
pub struct AppState {
    pub db: DbPool,
    pub tera: Arc<Tera>,
}

// Homepage handler
pub async fn index(State(state): State<AppState>) -> impl IntoResponse {
    let mut context = Context::new();
    context.insert("title", "Board Game Collection");

    let html = state
        .tera
        .render("index.html", &context)
        .unwrap_or_else(|e| format!("Template error: {}", e));

    Html(html)
}

// Browse all games
pub async fn browse_games(State(state): State<AppState>) -> impl IntoResponse {
    let games = db::get_all_games(&state.db)
        .await
        .unwrap_or_default();

    let mut context = Context::new();
    context.insert("title", "Browse Games");
    context.insert("games", &games);

    let html = state
        .tera
        .render("browse.html", &context)
        .unwrap_or_else(|e| format!("Template error: {}", e));

    Html(html)
}

// Show add game form
pub async fn show_add_game(State(state): State<AppState>) -> impl IntoResponse {
    let mut context = Context::new();
    context.insert("title", "Add New Game");

    let html = state
        .tera
        .render("add.html", &context)
        .unwrap_or_else(|e| format!("Template error: {}", e));

    Html(html)
}

// Add a new game
pub async fn add_game(
    State(state): State<AppState>,
    Form(game): Form<CreateBoardGame>,
) -> impl IntoResponse {
    let result = db::create_game(&state.db, &game).await;

    match result {
        Ok(_) => Redirect::to("/browse"),
        Err(_) => Redirect::to("/add"),
    }
}

// Show edit game form
pub async fn show_edit_game(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> impl IntoResponse {
    let game = db::get_game_by_id(&state.db, id).await;

    match game {
        Ok(game) => {
            let mut context = Context::new();
            context.insert("title", "Edit Game");
            context.insert("game", &game);

            let html = state
                .tera
                .render("edit.html", &context)
                .unwrap_or_else(|e| format!("Template error: {}", e));

            Html(html).into_response()
        }
        Err(_) => Redirect::to("/browse").into_response(),
    }
}

// Update a game
pub async fn update_game(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Form(update): Form<UpdateBoardGame>,
) -> impl IntoResponse {
    let result = db::update_game(&state.db, id, &update).await;

    match result {
        Ok(_) => Redirect::to("/browse"),
        Err(_) => Redirect::to(&format!("/edit/{}", id)),
    }
}

// Delete a game
pub async fn delete_game(State(state): State<AppState>, Path(id): Path<Uuid>) -> impl IntoResponse {
    db::delete_game(&state.db, id).await.ok();
    Redirect::to("/browse")
}

// Search games
pub async fn search_games(
    State(state): State<AppState>,
    Query(query): Query<SearchQuery>,
) -> impl IntoResponse {
    let games = db::search_games(&state.db, &query)
        .await
        .unwrap_or_default();

    let mut context = Context::new();
    context.insert("title", "Search Results");
    context.insert("games", &games);
    context.insert("query", &query);

    let html = state
        .tera
        .render("search.html", &context)
        .unwrap_or_else(|e| format!("Template error: {}", e));

    Html(html)
}

// Show game suggester form
pub async fn show_suggester(State(state): State<AppState>) -> impl IntoResponse {
    let mut context = Context::new();
    context.insert("title", "Game Suggester");

    let html = state
        .tera
        .render("suggester.html", &context)
        .unwrap_or_else(|e| format!("Template error: {}", e));

    Html(html)
}

// Intelligent game suggester
pub async fn suggest_game(
    State(state): State<AppState>,
    Query(params): Query<SuggesterQuery>,
) -> impl IntoResponse {
    // Fetch matching games using db module
    let games = db::get_games_for_suggester(
        &state.db,
        params.player_count,
        params.max_duration,
        params.min_duration,
        params.theme.as_deref(),
        params.genre.as_deref(),
        params.game_type.as_deref(),
    )
    .await
    .unwrap_or_default();

    // Score games based on preferences and sort by score
    let mut scored_games: Vec<(BoardGame, f64)> = games
        .into_iter()
        .map(|game| {
            let mut score = 0.0;

            // Rating contribution (up to 50 points)
            if let Some(rating) = game.user_rating.or(game.scraped_rating) {
                score += rating * 10.0;
            }

            // Complexity match (up to 30 points)
            if let Some(preferred_complexity) = params.preferred_complexity {
                if let Some(complexity) = game.complexity {
                    let complexity_diff = (preferred_complexity - complexity).abs();
                    score += (3.0 - complexity_diff) * 10.0;
                }
            }

            // Duration match (up to 20 points)
            if let Some(max_dur) = params.max_duration {
                let duration_ratio = game.average_duration as f64 / max_dur as f64;
                if duration_ratio <= 1.0 {
                    score += (1.0 - duration_ratio) * 20.0;
                }
            }

            (game, score)
        })
        .collect();

    // Sort by score (highest first)
    scored_games.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

    // Extract just the games for template
    let games: Vec<BoardGame> = scored_games.into_iter().map(|(game, _)| game).collect();

    let mut context = Context::new();
    context.insert("title", "Game Suggestions");
    context.insert("games", &games);
    context.insert("params", &params);

    let html = state
        .tera
        .render("suggestions.html", &context)
        .unwrap_or_else(|e| format!("Template error: {}", e));

    Html(html)
}

// API endpoints for JSON responses
pub async fn api_list_games(State(state): State<AppState>) -> impl IntoResponse {
    let games = db::get_all_games(&state.db)
        .await
        .unwrap_or_default();

    Json(games)
}

pub async fn api_get_game(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> impl IntoResponse {
    let game = db::get_game_by_id(&state.db, id).await;

    match game {
        Ok(game) => Json(json!({"success": true, "game": game})).into_response(),
        Err(_) => Json(json!({"success": false, "error": "Game not found"})).into_response(),
    }
}
