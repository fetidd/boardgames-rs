use boardgames_rs::{db, handlers};
use axum::{routing::{get, post}, Router};
use serial_test::serial;
use std::sync::Arc;
use tera::Tera;
use thirtyfour::prelude::*;
use tokio::time::{sleep, Duration};

const TEST_SERVER_PORT: u16 = 3001;
const TEST_SERVER_URL: &str = "http://127.0.0.1:3001";

async fn setup_test_server() -> (tokio::task::JoinHandle<()>, db::DbPool) {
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
        .nest_service("/static", tower_http::services::ServeDir::new("static"))
        .with_state(state);

    let addr = format!("127.0.0.1:{}", TEST_SERVER_PORT);

    let handle = tokio::spawn(async move {
        let listener = tokio::net::TcpListener::bind(&addr)
            .await
            .expect("Failed to bind to address");

        axum::serve(listener, app)
            .await
            .expect("Failed to start server");
    });

    // Give server time to start
    sleep(Duration::from_millis(500)).await;

    (handle, pool)
}

async fn cleanup_test_db(pool: &db::DbPool) {
    sqlx::query("DELETE FROM boardgames")
        .execute(pool)
        .await
        .expect("Failed to clean up test database");
}

async fn setup_webdriver() -> WebDriverResult<WebDriver> {
    let caps = DesiredCapabilities::chrome();
    WebDriver::new("http://localhost:4444", caps).await
}

#[tokio::test]
#[serial]
#[ignore] // Requires Selenium WebDriver to be running
async fn test_e2e_homepage() -> WebDriverResult<()> {
    let (server_handle, pool) = setup_test_server().await;
    let driver = setup_webdriver().await?;

    driver.goto(TEST_SERVER_URL).await?;

    let title = driver.title().await?;
    assert!(title.contains("Board Game Collection") || title.contains("Home"));

    let body = driver.source().await?;
    assert!(body.contains("Board Game Collection"));

    driver.quit().await?;
    server_handle.abort();
    cleanup_test_db(&pool).await;

    Ok(())
}

#[tokio::test]
#[serial]
#[ignore] // Requires Selenium WebDriver to be running
async fn test_e2e_add_game_happy_path() -> WebDriverResult<()> {
    let (server_handle, pool) = setup_test_server().await;
    let driver = setup_webdriver().await?;

    // Navigate to add game page
    driver.goto(&format!("{}/add", TEST_SERVER_URL)).await?;

    // Fill in the form
    let name_input = driver.find(By::Name("name")).await?;
    name_input.send_keys("Test Game E2E").await?;

    let desc_input = driver.find(By::Name("description")).await?;
    desc_input.send_keys("A test game added via E2E testing").await?;

    let min_players_input = driver.find(By::Name("min_players")).await?;
    min_players_input.send_keys("2").await?;

    let max_players_input = driver.find(By::Name("max_players")).await?;
    max_players_input.send_keys("4").await?;

    let duration_input = driver.find(By::Name("average_duration")).await?;
    duration_input.send_keys("60").await?;

    let complexity_input = driver.find(By::Name("complexity")).await?;
    complexity_input.send_keys("3.5").await?;

    let user_rating_input = driver.find(By::Name("user_rating")).await?;
    user_rating_input.send_keys("4.5").await?;

    let genre_input = driver.find(By::Name("genre")).await?;
    genre_input.send_keys("Strategy").await?;

    // Submit the form
    let submit_button = driver.find(By::Css("button[type='submit']")).await?;
    submit_button.click().await?;

    // Wait for redirect to browse page
    sleep(Duration::from_secs(1)).await;

    // Verify we're on the browse page and the game is listed
    let current_url = driver.current_url().await?;
    assert!(current_url.to_string().contains("/browse"));

    let body = driver.source().await?;
    assert!(body.contains("Test Game E2E"));

    driver.quit().await?;
    server_handle.abort();
    cleanup_test_db(&pool).await;

    Ok(())
}

#[tokio::test]
#[serial]
#[ignore] // Requires Selenium WebDriver to be running
async fn test_e2e_add_game_only_required_fields() -> WebDriverResult<()> {
    let (server_handle, pool) = setup_test_server().await;
    let driver = setup_webdriver().await?;

    // Navigate to add game page
    driver.goto(&format!("{}/add", TEST_SERVER_URL)).await?;

    // Fill ONLY required fields, leave optional fields empty
    let name_input = driver.find(By::Name("name")).await?;
    name_input.send_keys("Minimal Game E2E").await?;

    let min_players_input = driver.find(By::Name("min_players")).await?;
    min_players_input.send_keys("2").await?;

    let max_players_input = driver.find(By::Name("max_players")).await?;
    max_players_input.send_keys("4").await?;

    let duration_input = driver.find(By::Name("average_duration")).await?;
    duration_input.send_keys("60").await?;

    // Submit the form (optional fields left empty)
    let submit_button = driver.find(By::Css("button[type='submit']")).await?;
    submit_button.click().await?;

    // Wait for redirect to browse page
    sleep(Duration::from_secs(1)).await;

    // Verify we're on the browse page
    let current_url = driver.current_url().await?;
    assert!(current_url.to_string().contains("/browse"));

    // Verify the game is listed
    let body = driver.source().await?;
    assert!(body.contains("Minimal Game E2E"));

    driver.quit().await?;
    server_handle.abort();
    cleanup_test_db(&pool).await;

    Ok(())
}

#[tokio::test]
#[serial]
#[ignore] // Requires Selenium WebDriver to be running
async fn test_e2e_add_game_missing_required_fields() -> WebDriverResult<()> {
    let (server_handle, pool) = setup_test_server().await;
    let driver = setup_webdriver().await?;

    driver.goto(&format!("{}/add", TEST_SERVER_URL)).await?;

    // Try to submit without filling required fields
    let submit_button = driver.find(By::Css("button[type='submit']")).await?;
    submit_button.click().await?;

    // Should stay on add page due to validation
    sleep(Duration::from_millis(500)).await;
    let current_url = driver.current_url().await?;
    assert!(current_url.to_string().contains("/add"));

    driver.quit().await?;
    server_handle.abort();
    cleanup_test_db(&pool).await;

    Ok(())
}

#[tokio::test]
#[serial]
#[ignore] // Requires Selenium WebDriver to be running
async fn test_e2e_browse_and_edit_game() -> WebDriverResult<()> {
    let (server_handle, pool) = setup_test_server().await;

    // Add a game to the database first
    let game = boardgames_rs::models::CreateBoardGame {
        name: "Initial Game".to_string(),
        description: Some("Initial description".to_string()),
        min_players: 2,
        max_players: 4,
        average_duration: 60,
        complexity: Some(3.0),
        scraped_rating: Some(4.0),
        user_rating: Some(4.0),
        genre: Some("Strategy".to_string()),
        theme: Some("Fantasy".to_string()),
        game_type: Some("Deckbuilding".to_string()),
    };
    let game_id = db::create_game(&pool, &game).await.expect("Failed to create game");

    let driver = setup_webdriver().await?;

    // Navigate to browse page
    driver.goto(&format!("{}/browse", TEST_SERVER_URL)).await?;

    // Verify game is listed
    let body = driver.source().await?;
    assert!(body.contains("Initial Game"));

    // Click edit button (assuming there's an edit link with the game ID)
    driver.goto(&format!("{}/edit/{}", TEST_SERVER_URL, game_id)).await?;

    // Update the name
    let name_input = driver.find(By::Name("name")).await?;
    name_input.clear().await?;
    name_input.send_keys("Updated Game Name").await?;

    // Submit the form
    let submit_button = driver.find(By::Css("button[type='submit']")).await?;
    submit_button.click().await?;

    // Wait for redirect
    sleep(Duration::from_secs(1)).await;

    // Verify we're back on browse page
    let current_url = driver.current_url().await?;
    assert!(current_url.to_string().contains("/browse"));

    // Verify the game name was updated
    let body = driver.source().await?;
    assert!(body.contains("Updated Game Name"));
    assert!(!body.contains("Initial Game") || body.contains("Updated Game Name"));

    driver.quit().await?;
    server_handle.abort();
    cleanup_test_db(&pool).await;

    Ok(())
}

#[tokio::test]
#[serial]
#[ignore] // Requires Selenium WebDriver to be running
async fn test_e2e_search_functionality() -> WebDriverResult<()> {
    let (server_handle, pool) = setup_test_server().await;

    // Add multiple games
    let game1 = boardgames_rs::models::CreateBoardGame {
        name: "Catan".to_string(),
        description: Some("Build settlements".to_string()),
        min_players: 3,
        max_players: 4,
        average_duration: 90,
        complexity: Some(2.5),
        scraped_rating: Some(4.5),
        user_rating: Some(4.5),
        genre: Some("Strategy".to_string()),
        theme: Some("Medieval".to_string()),
        game_type: Some("Trading".to_string()),
    };

    let game2 = boardgames_rs::models::CreateBoardGame {
        name: "Ticket to Ride".to_string(),
        description: Some("Build train routes".to_string()),
        min_players: 2,
        max_players: 5,
        average_duration: 60,
        complexity: Some(1.8),
        scraped_rating: Some(4.2),
        user_rating: Some(4.3),
        genre: Some("Family".to_string()),
        theme: Some("Travel".to_string()),
        game_type: Some("Route Building".to_string()),
    };

    db::create_game(&pool, &game1).await.expect("Failed to create game");
    db::create_game(&pool, &game2).await.expect("Failed to create game");

    let driver = setup_webdriver().await?;

    // Navigate to search page
    driver.goto(&format!("{}/search?q=Catan", TEST_SERVER_URL)).await?;

    // Verify search results
    let body = driver.source().await?;
    assert!(body.contains("Catan"));
    assert!(!body.contains("Ticket to Ride"));

    // Search by genre
    driver.goto(&format!("{}/search?genre=Family", TEST_SERVER_URL)).await?;

    let body = driver.source().await?;
    assert!(body.contains("Ticket to Ride"));
    assert!(!body.contains("Catan"));

    driver.quit().await?;
    server_handle.abort();
    cleanup_test_db(&pool).await;

    Ok(())
}

#[tokio::test]
#[serial]
#[ignore] // Requires Selenium WebDriver to be running
async fn test_e2e_suggester_happy_path() -> WebDriverResult<()> {
    let (server_handle, pool) = setup_test_server().await;

    // Add games with different player counts
    let game1 = boardgames_rs::models::CreateBoardGame {
        name: "2 Player Game".to_string(),
        description: Some("For 2 players".to_string()),
        min_players: 2,
        max_players: 2,
        average_duration: 30,
        complexity: Some(2.0),
        scraped_rating: Some(4.0),
        user_rating: Some(4.0),
        genre: Some("Card".to_string()),
        theme: Some("Fantasy".to_string()),
        game_type: Some("Dueling".to_string()),
    };

    let game2 = boardgames_rs::models::CreateBoardGame {
        name: "4 Player Game".to_string(),
        description: Some("For 3-4 players".to_string()),
        min_players: 3,
        max_players: 4,
        average_duration: 60,
        complexity: Some(3.0),
        scraped_rating: Some(4.5),
        user_rating: Some(4.5),
        genre: Some("Strategy".to_string()),
        theme: Some("Fantasy".to_string()),
        game_type: Some("Area Control".to_string()),
    };

    db::create_game(&pool, &game1).await.expect("Failed to create game");
    db::create_game(&pool, &game2).await.expect("Failed to create game");

    let driver = setup_webdriver().await?;

    // Navigate to suggester
    driver.goto(&format!("{}/suggest?player_count=2", TEST_SERVER_URL)).await?;

    // Verify suggestions
    let body = driver.source().await?;
    assert!(body.contains("2 Player Game"));
    assert!(!body.contains("4 Player Game"));

    // Test with 4 players
    driver.goto(&format!("{}/suggest?player_count=4", TEST_SERVER_URL)).await?;

    let body = driver.source().await?;
    assert!(body.contains("4 Player Game"));
    assert!(!body.contains("2 Player Game"));

    driver.quit().await?;
    server_handle.abort();
    cleanup_test_db(&pool).await;

    Ok(())
}

#[tokio::test]
#[serial]
#[ignore] // Requires Selenium WebDriver to be running
async fn test_e2e_api_endpoints() -> WebDriverResult<()> {
    let (server_handle, pool) = setup_test_server().await;

    // Add a game
    let game = boardgames_rs::models::CreateBoardGame {
        name: "API Test Game".to_string(),
        description: Some("Testing API".to_string()),
        min_players: 2,
        max_players: 4,
        average_duration: 60,
        complexity: Some(3.0),
        scraped_rating: Some(4.0),
        user_rating: Some(4.0),
        genre: Some("Strategy".to_string()),
        theme: Some("Fantasy".to_string()),
        game_type: Some("Deckbuilding".to_string()),
    };
    let game_id = db::create_game(&pool, &game).await.expect("Failed to create game");

    let driver = setup_webdriver().await?;

    // Test API list endpoint
    driver.goto(&format!("{}/api/games", TEST_SERVER_URL)).await?;
    let body = driver.source().await?;
    assert!(body.contains("API Test Game"));

    // Test API get by ID endpoint
    driver.goto(&format!("{}/api/games/{}", TEST_SERVER_URL, game_id)).await?;
    let body = driver.source().await?;
    assert!(body.contains("API Test Game"));
    assert!(body.contains("\"success\":true"));

    driver.quit().await?;
    server_handle.abort();
    cleanup_test_db(&pool).await;

    Ok(())
}

#[tokio::test]
#[serial]
#[ignore] // Requires Selenium WebDriver to be running
async fn test_e2e_delete_game() -> WebDriverResult<()> {
    let (server_handle, pool) = setup_test_server().await;

    // Add a game to delete
    let game = boardgames_rs::models::CreateBoardGame {
        name: "Game to Delete".to_string(),
        description: Some("Will be deleted".to_string()),
        min_players: 2,
        max_players: 4,
        average_duration: 60,
        complexity: Some(3.0),
        scraped_rating: Some(4.0),
        user_rating: Some(4.0),
        genre: Some("Strategy".to_string()),
        theme: Some("Fantasy".to_string()),
        game_type: Some("Deckbuilding".to_string()),
    };
    let game_id = db::create_game(&pool, &game).await.expect("Failed to create game");

    let driver = setup_webdriver().await?;

    // Navigate to browse page
    driver.goto(&format!("{}/browse", TEST_SERVER_URL)).await?;

    // Verify game exists
    let body = driver.source().await?;
    assert!(body.contains("Game to Delete"));

    // Note: Actual deletion would require finding and clicking a delete button
    // For now, we'll simulate by directly calling the endpoint
    driver.goto(&format!("{}/delete/{}", TEST_SERVER_URL, game_id)).await?;

    // Verify game is deleted
    let result = db::get_game_by_id(&pool, game_id).await;
    assert!(result.is_err());

    driver.quit().await?;
    server_handle.abort();
    cleanup_test_db(&pool).await;

    Ok(())
}
