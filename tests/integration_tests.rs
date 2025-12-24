use boardgames_rs::{db, handlers, models};
use axum::{routing::{get, post}, Router};
use axum_test::TestServer;
use models::CreateBoardGame;
use serial_test::serial;
use std::sync::Arc;
use tera::Tera;
use axum::http::StatusCode;
use axum::body::Bytes;

async fn setup_test_app() -> (TestServer, db::DbPool) {
    dotenvy::dotenv().ok();
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgresql://postgres:password@localhost/boardgames_test".to_string());

    let pool = db::create_pool(&database_url)
        .await
        .expect("Failed to create test database pool");

    db::run_migrations(&pool)
        .await
        .expect("Failed to run migrations");

    // Clean up test database
    sqlx::query("DELETE FROM boardgames")
        .execute(&pool)
        .await
        .expect("Failed to clean up test database");

    let tera = Tera::new("templates/**/*.html").expect("Failed to initialize Tera templates");

    let state = handlers::AppState {
        db: pool.clone(),
        tera: Arc::new(tera),
    };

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
        .with_state(state);

    let server = TestServer::new(app).expect("Failed to create test server");

    (server, pool)
}

async fn cleanup_test_db(pool: &db::DbPool) {
    sqlx::query("DELETE FROM boardgames")
        .execute(pool)
        .await
        .expect("Failed to clean up test database");
}

fn create_test_game(name: &str) -> CreateBoardGame {
    CreateBoardGame {
        name: name.to_string(),
        description: Some("A test game".to_string()),
        min_players: 2,
        max_players: 4,
        average_duration: 60,
        complexity: Some(3.0),
        scraped_rating: Some(4.5),
        user_rating: Some(4.0),
        genre: Some("Strategy".to_string()),
        theme: Some("Fantasy".to_string()),
        game_type: Some("Deckbuilding".to_string()),
    }
}

#[tokio::test]
#[serial]
async fn test_index_handler() {
    let (server, pool) = setup_test_app().await;

    let response = server.get("/").await;
    assert_eq!(response.status_code(), StatusCode::OK);
    assert!(response.text().contains("Board Game Collection"));

    cleanup_test_db(&pool).await;
}

#[tokio::test]
#[serial]
async fn test_browse_games_empty() {
    let (server, pool) = setup_test_app().await;

    let response = server.get("/browse").await;
    assert_eq!(response.status_code(), StatusCode::OK);

    cleanup_test_db(&pool).await;
}

#[tokio::test]
#[serial]
async fn test_browse_games_with_data() {
    let (server, pool) = setup_test_app().await;

    // Add test games
    let game = create_test_game("Test Game");
    db::create_game(&pool, &game).await.expect("Failed to create game");

    let response = server.get("/browse").await;
    assert_eq!(response.status_code(), StatusCode::OK);
    assert!(response.text().contains("Test Game"));

    cleanup_test_db(&pool).await;
}

#[tokio::test]
#[serial]
async fn test_add_game_form() {
    let (server, pool) = setup_test_app().await;

    let response = server.get("/add").await;
    assert_eq!(response.status_code(), StatusCode::OK);

    cleanup_test_db(&pool).await;
}

#[tokio::test]
#[serial]
async fn test_add_game_post() {
    let (server, pool) = setup_test_app().await;

    let form_data = "name=New+Game&description=Description&min_players=2&max_players=4&average_duration=60&complexity=3.0&scraped_rating=4.5&user_rating=4.0&genre=Strategy&theme=Fantasy&game_type=Deckbuilding";

    let response = server
        .post("/add")
        .content_type("application/x-www-form-urlencoded")
        .bytes(Bytes::from(form_data))
        .await;

    // Should redirect to browse
    assert!(response.status_code().is_redirection());

    // Verify game was created
    let games = db::get_all_games(&pool).await.expect("Failed to get games");
    assert_eq!(games.len(), 1);
    assert_eq!(games[0].name, "New Game");

    cleanup_test_db(&pool).await;
}

#[tokio::test]
#[serial]
async fn test_add_game_with_empty_optional_fields() {
    let (server, pool) = setup_test_app().await;

    // Only provide required fields, leave optional fields empty
    let form_data = "name=Minimal+Game&description=&min_players=2&max_players=4&average_duration=60&complexity=&scraped_rating=&user_rating=&genre=&theme=&game_type=";

    let response = server
        .post("/add")
        .content_type("application/x-www-form-urlencoded")
        .bytes(Bytes::from(form_data))
        .await;

    // Should redirect to browse
    assert!(response.status_code().is_redirection());

    // Verify game was created with only required fields
    let games = db::get_all_games(&pool).await.expect("Failed to get games");
    assert_eq!(games.len(), 1);
    assert_eq!(games[0].name, "Minimal Game");
    assert_eq!(games[0].min_players, 2);
    assert_eq!(games[0].max_players, 4);
    assert_eq!(games[0].average_duration, 60);
    // Optional fields should be None
    assert_eq!(games[0].complexity, None);
    assert_eq!(games[0].scraped_rating, None);
    assert_eq!(games[0].user_rating, None);

    cleanup_test_db(&pool).await;
}

#[tokio::test]
#[serial]
async fn test_add_game_post_parameterized() {
    let (server, pool) = setup_test_app().await;

    let test_cases = vec![
        ("Game A", 1, 2, 30),
        ("Game B", 2, 6, 120),
        ("Game C", 3, 5, 90),
    ];

    for (name, min_p, max_p, duration) in test_cases {
        cleanup_test_db(&pool).await;

        let form_data = format!(
            "name={}&description=Test&min_players={}&max_players={}&average_duration={}&complexity=3.0&scraped_rating=4.5&user_rating=4.0&genre=Strategy&theme=Fantasy&game_type=Deckbuilding",
            name.replace(" ", "+"), min_p, max_p, duration
        );

        let response = server
            .post("/add")
            .content_type("application/x-www-form-urlencoded")
            .bytes(Bytes::from(form_data.clone()))
            .await;

        assert!(response.status_code().is_redirection());

        let games = db::get_all_games(&pool).await.expect("Failed to get games");
        assert_eq!(games.len(), 1);
        assert_eq!(games[0].name, name);
        assert_eq!(games[0].min_players, min_p);
        assert_eq!(games[0].max_players, max_p);
        assert_eq!(games[0].average_duration, duration);
    }

    cleanup_test_db(&pool).await;
}

#[tokio::test]
#[serial]
async fn test_edit_game_form() {
    let (server, pool) = setup_test_app().await;

    let game = create_test_game("Test Game");
    let game_id = db::create_game(&pool, &game).await.expect("Failed to create game");

    let response = server.get(&format!("/edit/{}", game_id)).await;
    assert_eq!(response.status_code(), StatusCode::OK);
    assert!(response.text().contains("Test Game"));

    cleanup_test_db(&pool).await;
}

#[tokio::test]
#[serial]
async fn test_edit_game_not_found() {
    let (server, pool) = setup_test_app().await;

    let response = server.get(&format!("/edit/{}", uuid::Uuid::new_v4())).await;
    // Should redirect to browse
    assert!(response.status_code().is_redirection());

    cleanup_test_db(&pool).await;
}

#[tokio::test]
#[serial]
async fn test_update_game() {
    let (server, pool) = setup_test_app().await;

    let game = create_test_game("Original Name");
    let game_id = db::create_game(&pool, &game).await.expect("Failed to create game");

    let form_data = format!(
        "name=Updated+Name&description=Updated&min_players=2&max_players=4&average_duration=60&complexity=3.0&scraped_rating=4.5&user_rating=5.0&genre=Strategy&theme=Fantasy&game_type=Deckbuilding"
    );

    let response = server
        .post(&format!("/edit/{}", game_id))
        .content_type("application/x-www-form-urlencoded")
        .bytes(Bytes::from(form_data))
        .await;

    assert!(response.status_code().is_redirection());

    let updated = db::get_game_by_id(&pool, game_id).await.expect("Failed to get game");
    assert_eq!(updated.name, "Updated Name");
    assert_eq!(updated.user_rating, Some(5.0));

    cleanup_test_db(&pool).await;
}

#[tokio::test]
#[serial]
async fn test_delete_game() {
    let (server, pool) = setup_test_app().await;

    let game = create_test_game("Game to Delete");
    let game_id = db::create_game(&pool, &game).await.expect("Failed to create game");

    let response = server.post(&format!("/delete/{}", game_id)).await;
    assert!(response.status_code().is_redirection());

    let result = db::get_game_by_id(&pool, game_id).await;
    assert!(result.is_err());

    cleanup_test_db(&pool).await;
}

#[tokio::test]
#[serial]
async fn test_search_games() {
    let (server, pool) = setup_test_app().await;

    let mut game1 = create_test_game("Catan");
    game1.genre = Some("Strategy".to_string());

    let mut game2 = create_test_game("Catacomb");
    game2.genre = Some("Strategy".to_string());

    let mut game3 = create_test_game("Ticket to Ride");
    game3.genre = Some("Family".to_string());

    db::create_game(&pool, &game1).await.expect("Failed to create game");
    db::create_game(&pool, &game2).await.expect("Failed to create game");
    db::create_game(&pool, &game3).await.expect("Failed to create game");

    // Search by name
    let response = server.get("/search?q=Cat").await;
    assert_eq!(response.status_code(), StatusCode::OK);
    let text = response.text();
    assert!(text.contains("Catan"));
    assert!(text.contains("Catacomb"));

    cleanup_test_db(&pool).await;
}

#[tokio::test]
#[serial]
async fn test_search_games_parameterized() {
    let (server, pool) = setup_test_app().await;

    let mut game1 = create_test_game("Strategy Game");
    game1.genre = Some("Strategy".to_string());
    game1.complexity = Some(4.0);

    let mut game2 = create_test_game("Party Game");
    game2.genre = Some("Party".to_string());
    game2.complexity = Some(2.0);

    db::create_game(&pool, &game1).await.expect("Failed to create game");
    db::create_game(&pool, &game2).await.expect("Failed to create game");

    let test_cases = vec![
        ("genre=Strategy", "Strategy Game", true),
        ("genre=Party", "Party Game", true),
        ("genre=Strategy", "Party Game", false),
        ("min_complexity=3.0", "Strategy Game", true),
        ("min_complexity=3.0", "Party Game", false),
    ];

    for (query, game_name, should_contain) in test_cases {
        let response = server.get(&format!("/search?{}", query)).await;
        assert_eq!(response.status_code(), StatusCode::OK);

        let text = response.text();
        if should_contain {
            assert!(text.contains(game_name));
        } else {
            assert!(!text.contains(game_name));
        }
    }

    cleanup_test_db(&pool).await;
}

#[tokio::test]
#[serial]
async fn test_suggester_form() {
    let (server, pool) = setup_test_app().await;

    let response = server.get("/suggester").await;
    assert_eq!(response.status_code(), StatusCode::OK);

    cleanup_test_db(&pool).await;
}

#[tokio::test]
#[serial]
async fn test_suggest_game() {
    let (server, pool) = setup_test_app().await;

    let mut game1 = create_test_game("2-4 Player Game");
    game1.min_players = 2;
    game1.max_players = 4;
    game1.average_duration = 60;

    let mut game2 = create_test_game("3-6 Player Game");
    game2.min_players = 3;
    game2.max_players = 6;
    game2.average_duration = 90;

    db::create_game(&pool, &game1).await.expect("Failed to create game");
    db::create_game(&pool, &game2).await.expect("Failed to create game");

    let response = server.get("/suggest?player_count=3").await;
    assert_eq!(response.status_code(), StatusCode::OK);
    let text = response.text();
    assert!(text.contains("2-4 Player Game"));
    assert!(text.contains("3-6 Player Game"));

    cleanup_test_db(&pool).await;
}

#[tokio::test]
#[serial]
async fn test_suggest_game_parameterized() {
    let (server, pool) = setup_test_app().await;

    let test_games = vec![
        ("Game A", 1, 2, 30, "Fantasy"),
        ("Game B", 2, 4, 60, "Sci-Fi"),
        ("Game C", 3, 6, 120, "Fantasy"),
    ];

    for (name, min_p, max_p, duration, theme) in &test_games {
        let mut game = create_test_game(name);
        game.min_players = *min_p;
        game.max_players = *max_p;
        game.average_duration = *duration;
        game.theme = Some(theme.to_string());
        db::create_game(&pool, &game).await.expect("Failed to create game");
    }

    let test_cases = vec![
        ("player_count=2", vec!["Game A", "Game B"]),
        ("player_count=3&max_duration=90", vec!["Game B"]),
        ("player_count=4&theme=Fantasy", vec![]),
    ];

    for (query, expected_games) in test_cases {
        let response = server.get(&format!("/suggest?{}", query)).await;
        assert_eq!(response.status_code(), StatusCode::OK);

        let text = response.text();
        for game_name in expected_games {
            assert!(text.contains(game_name));
        }
    }

    cleanup_test_db(&pool).await;
}

#[tokio::test]
#[serial]
async fn test_api_list_games() {
    let (server, pool) = setup_test_app().await;

    let game = create_test_game("Test Game");
    db::create_game(&pool, &game).await.expect("Failed to create game");

    let response = server.get("/api/games").await;
    assert_eq!(response.status_code(), StatusCode::OK);

    let json = response.json::<Vec<models::BoardGame>>();
    assert_eq!(json.len(), 1);
    assert_eq!(json[0].name, "Test Game");

    cleanup_test_db(&pool).await;
}

#[tokio::test]
#[serial]
async fn test_api_get_game() {
    let (server, pool) = setup_test_app().await;

    let game = create_test_game("Test Game");
    let game_id = db::create_game(&pool, &game).await.expect("Failed to create game");

    let response = server.get(&format!("/api/games/{}", game_id)).await;
    assert_eq!(response.status_code(), StatusCode::OK);

    let json = response.json::<serde_json::Value>();
    assert_eq!(json["success"], true);
    assert_eq!(json["game"]["name"], "Test Game");

    cleanup_test_db(&pool).await;
}

#[tokio::test]
#[serial]
async fn test_api_get_game_not_found() {
    let (server, pool) = setup_test_app().await;

    let response = server.get(&format!("/api/games/{}", uuid::Uuid::new_v4())).await;
    assert_eq!(response.status_code(), StatusCode::OK);

    let json = response.json::<serde_json::Value>();
    assert_eq!(json["success"], false);

    cleanup_test_db(&pool).await;
}
