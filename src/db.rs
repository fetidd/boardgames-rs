use sqlx::postgres::PgPoolOptions;
use sqlx::{Pool, Postgres, query, query_as, Row};
use std::time::Duration;
use uuid::Uuid;

use crate::models::{BoardGame, CreateBoardGame, UpdateBoardGame, SearchQuery};

pub type DbPool = Pool<Postgres>;

pub async fn create_pool(database_url: &str) -> Result<DbPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(3))
        .connect(database_url)
        .await
}

pub async fn run_migrations(pool: &DbPool) -> Result<(), sqlx::migrate::MigrateError> {
    sqlx::migrate!("./migrations").run(pool).await
}

// Create a new board game
pub async fn create_game(pool: &DbPool, game: &CreateBoardGame) -> Result<Uuid, sqlx::Error> {
    let result = query(
        r#"
        INSERT INTO boardgames
        (name, description, min_players, max_players, average_duration, complexity,
         scraped_rating, user_rating, genre, theme, game_type)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
        RETURNING id
        "#,
    )
    .bind(&game.name)
    .bind(&game.description)
    .bind(game.min_players)
    .bind(game.max_players)
    .bind(game.average_duration)
    .bind(game.complexity)
    .bind(game.scraped_rating)
    .bind(game.user_rating)
    .bind(&game.genre)
    .bind(&game.theme)
    .bind(&game.game_type)
    .fetch_one(pool)
    .await?;

    let id: Uuid = result.try_get("id")?;
    Ok(id)
}

// Get a game by ID
pub async fn get_game_by_id(pool: &DbPool, id: Uuid) -> Result<BoardGame, sqlx::Error> {
    query_as::<_, BoardGame>("SELECT * FROM boardgames WHERE id = $1")
        .bind(id)
        .fetch_one(pool)
        .await
}

// Get all games
pub async fn get_all_games(pool: &DbPool) -> Result<Vec<BoardGame>, sqlx::Error> {
    query_as::<_, BoardGame>("SELECT * FROM boardgames ORDER BY name")
        .fetch_all(pool)
        .await
}

// Update a game
pub async fn update_game(pool: &DbPool, id: Uuid, update: &UpdateBoardGame) -> Result<(), sqlx::Error> {
    query(
        r#"
        UPDATE boardgames SET
            name = COALESCE($1, name),
            description = COALESCE($2, description),
            min_players = COALESCE($3, min_players),
            max_players = COALESCE($4, max_players),
            average_duration = COALESCE($5, average_duration),
            complexity = COALESCE($6, complexity),
            scraped_rating = COALESCE($7, scraped_rating),
            user_rating = COALESCE($8, user_rating),
            genre = COALESCE($9, genre),
            theme = COALESCE($10, theme),
            game_type = COALESCE($11, game_type),
            updated_at = NOW()
        WHERE id = $12
        "#,
    )
    .bind(&update.name)
    .bind(&update.description)
    .bind(update.min_players)
    .bind(update.max_players)
    .bind(update.average_duration)
    .bind(update.complexity)
    .bind(update.scraped_rating)
    .bind(update.user_rating)
    .bind(&update.genre)
    .bind(&update.theme)
    .bind(&update.game_type)
    .bind(id)
    .execute(pool)
    .await?;

    Ok(())
}

// Delete a game
pub async fn delete_game(pool: &DbPool, id: Uuid) -> Result<(), sqlx::Error> {
    query("DELETE FROM boardgames WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?;

    Ok(())
}

// Search games with filters
pub async fn search_games(pool: &DbPool, search: &SearchQuery) -> Result<Vec<BoardGame>, sqlx::Error> {
    let mut sql = String::from("SELECT * FROM boardgames WHERE 1=1");
    let mut param_index = 1;

    // Build the query
    if let Some(q) = &search.q {
        if !q.is_empty() {
            sql.push_str(&format!(" AND (name ILIKE ${} OR description ILIKE ${})", param_index, param_index));
            param_index += 1;
        }
    }

    if let Some(genre) = &search.genre {
        if !genre.is_empty() {
            sql.push_str(&format!(" AND genre ILIKE ${}", param_index));
            param_index += 1;
        }
    }

    if let Some(theme) = &search.theme {
        if !theme.is_empty() {
            sql.push_str(&format!(" AND theme ILIKE ${}", param_index));
            param_index += 1;
        }
    }

    if let Some(game_type) = &search.game_type {
        if !game_type.is_empty() {
            sql.push_str(&format!(" AND game_type ILIKE ${}", param_index));
            param_index += 1;
        }
    }

    if search.min_complexity.is_some() {
        sql.push_str(&format!(" AND complexity >= ${}", param_index));
        param_index += 1;
    }

    if search.max_complexity.is_some() {
        sql.push_str(&format!(" AND complexity <= ${}", param_index));
    }

    sql.push_str(" ORDER BY name");

    // Bind parameters with correct types
    let mut query_builder = query_as::<_, BoardGame>(&sql);

    if let Some(q) = &search.q {
        if !q.is_empty() {
            query_builder = query_builder.bind(format!("%{}%", q));
        }
    }

    if let Some(genre) = &search.genre {
        if !genre.is_empty() {
            query_builder = query_builder.bind(format!("%{}%", genre));
        }
    }

    if let Some(theme) = &search.theme {
        if !theme.is_empty() {
            query_builder = query_builder.bind(format!("%{}%", theme));
        }
    }

    if let Some(game_type) = &search.game_type {
        if !game_type.is_empty() {
            query_builder = query_builder.bind(format!("%{}%", game_type));
        }
    }

    if let Some(min_complexity) = search.min_complexity {
        query_builder = query_builder.bind(min_complexity);
    }

    if let Some(max_complexity) = search.max_complexity {
        query_builder = query_builder.bind(max_complexity);
    }

    query_builder.fetch_all(pool).await
}

// Get games that match suggester criteria (player count required)
pub async fn get_games_for_suggester(
    pool: &DbPool,
    player_count: i32,
    max_duration: Option<i32>,
    min_duration: Option<i32>,
    theme: Option<&str>,
    genre: Option<&str>,
    game_type: Option<&str>,
) -> Result<Vec<BoardGame>, sqlx::Error> {
    let mut sql = String::from(
        "SELECT * FROM boardgames WHERE min_players <= $1 AND max_players >= $1",
    );
    let mut bind_count = 2;

    if max_duration.is_some() {
        sql.push_str(&format!(" AND average_duration <= ${}", bind_count));
        bind_count += 1;
    }

    if min_duration.is_some() {
        sql.push_str(&format!(" AND average_duration >= ${}", bind_count));
        bind_count += 1;
    }

    if let Some(t) = theme {
        if !t.is_empty() {
            sql.push_str(&format!(" AND theme ILIKE ${}", bind_count));
            bind_count += 1;
        }
    }

    if let Some(g) = genre {
        if !g.is_empty() {
            sql.push_str(&format!(" AND genre ILIKE ${}", bind_count));
            bind_count += 1;
        }
    }

    if let Some(gt) = game_type {
        if !gt.is_empty() {
            sql.push_str(&format!(" AND game_type ILIKE ${}", bind_count));
        }
    }

    let mut query_builder = query_as::<_, BoardGame>(&sql);
    query_builder = query_builder.bind(player_count);

    if let Some(max_dur) = max_duration {
        query_builder = query_builder.bind(max_dur);
    }

    if let Some(min_dur) = min_duration {
        query_builder = query_builder.bind(min_dur);
    }

    if let Some(t) = theme {
        if !t.is_empty() {
            query_builder = query_builder.bind(format!("%{}%", t));
        }
    }

    if let Some(g) = genre {
        if !g.is_empty() {
            query_builder = query_builder.bind(format!("%{}%", g));
        }
    }

    if let Some(gt) = game_type {
        if !gt.is_empty() {
            query_builder = query_builder.bind(format!("%{}%", gt));
        }
    }

    query_builder.fetch_all(pool).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::CreateBoardGame;
    use serial_test::serial;

    async fn setup_test_db() -> DbPool {
        dotenvy::dotenv().ok();
        let database_url = std::env::var("DATABASE_URL")
            .unwrap_or_else(|_| "postgresql://postgres:password@localhost/boardgames_test".to_string());

        let pool = create_pool(&database_url)
            .await
            .expect("Failed to create test database pool");

        run_migrations(&pool)
            .await
            .expect("Failed to run migrations");

        pool
    }

    async fn cleanup_test_db(pool: &DbPool) {
        query("DELETE FROM boardgames")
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
    async fn test_create_game() {
        let pool = setup_test_db().await;
        cleanup_test_db(&pool).await;

        let game = create_test_game("Test Game 1");
        let game_id = create_game(&pool, &game).await.expect("Failed to create game");

        assert_ne!(game_id, Uuid::nil());

        cleanup_test_db(&pool).await;
    }

    #[tokio::test]
    #[serial]
    async fn test_create_game_parameterized() {
        let pool = setup_test_db().await;
        cleanup_test_db(&pool).await;

        let test_cases = vec![
            ("Game A", 1, 2, 30),
            ("Game B", 2, 6, 120),
            ("Game C", 3, 5, 90),
        ];

        for (name, min_p, max_p, duration) in test_cases {
            let mut game = create_test_game(name);
            game.min_players = min_p;
            game.max_players = max_p;
            game.average_duration = duration;

            let game_id = create_game(&pool, &game).await.expect("Failed to create game");
            assert_ne!(game_id, Uuid::nil());

            let retrieved = get_game_by_id(&pool, game_id).await.expect("Failed to get game");
            assert_eq!(retrieved.name, name);
            assert_eq!(retrieved.min_players, min_p);
            assert_eq!(retrieved.max_players, max_p);
            assert_eq!(retrieved.average_duration, duration);
        }

        cleanup_test_db(&pool).await;
    }

    #[tokio::test]
    #[serial]
    async fn test_get_game_by_id() {
        let pool = setup_test_db().await;
        cleanup_test_db(&pool).await;

        let game = create_test_game("Test Game");
        let game_id = create_game(&pool, &game).await.expect("Failed to create game");

        let retrieved = get_game_by_id(&pool, game_id).await.expect("Failed to get game");
        assert_eq!(retrieved.id, game_id);
        assert_eq!(retrieved.name, "Test Game");

        cleanup_test_db(&pool).await;
    }

    #[tokio::test]
    #[serial]
    async fn test_get_game_by_id_not_found() {
        let pool = setup_test_db().await;
        cleanup_test_db(&pool).await;

        let result = get_game_by_id(&pool, Uuid::new_v4()).await;
        assert!(result.is_err());

        cleanup_test_db(&pool).await;
    }

    #[tokio::test]
    #[serial]
    async fn test_get_all_games() {
        let pool = setup_test_db().await;
        cleanup_test_db(&pool).await;

        let games = vec![
            create_test_game("Game 1"),
            create_test_game("Game 2"),
            create_test_game("Game 3"),
        ];

        for game in &games {
            create_game(&pool, game).await.expect("Failed to create game");
        }

        let all_games = get_all_games(&pool).await.expect("Failed to get all games");
        assert_eq!(all_games.len(), 3);

        cleanup_test_db(&pool).await;
    }

    #[tokio::test]
    #[serial]
    async fn test_update_game() {
        let pool = setup_test_db().await;
        cleanup_test_db(&pool).await;

        let game = create_test_game("Original Name");
        let game_id = create_game(&pool, &game).await.expect("Failed to create game");

        let update = UpdateBoardGame {
            name: Some("Updated Name".to_string()),
            description: Some("Updated description".to_string()),
            min_players: None,
            max_players: None,
            average_duration: None,
            complexity: None,
            scraped_rating: None,
            user_rating: Some(5.0),
            genre: None,
            theme: None,
            game_type: None,
        };

        update_game(&pool, game_id, &update).await.expect("Failed to update game");

        let updated = get_game_by_id(&pool, game_id).await.expect("Failed to get updated game");
        assert_eq!(updated.name, "Updated Name");
        assert_eq!(updated.description, Some("Updated description".to_string()));
        assert_eq!(updated.user_rating, Some(5.0));
        assert_eq!(updated.min_players, 2); // Should remain unchanged

        cleanup_test_db(&pool).await;
    }

    #[tokio::test]
    #[serial]
    async fn test_update_game_parameterized() {
        let pool = setup_test_db().await;
        cleanup_test_db(&pool).await;

        let game = create_test_game("Test Game");
        let game_id = create_game(&pool, &game).await.expect("Failed to create game");

        let test_updates = vec![
            (Some("Name 1"), None, None),
            (Some("Name 2"), Some(1), Some(2)),
            (Some("Name 3"), Some(3), Some(8)),
        ];

        for (name, min_p, max_p) in test_updates {
            let update = UpdateBoardGame {
                name: name.map(|s| s.to_string()),
                description: None,
                min_players: min_p,
                max_players: max_p,
                average_duration: None,
                complexity: None,
                scraped_rating: None,
                user_rating: None,
                genre: None,
                theme: None,
                game_type: None,
            };

            update_game(&pool, game_id, &update).await.expect("Failed to update game");

            let updated = get_game_by_id(&pool, game_id).await.expect("Failed to get updated game");
            if let Some(n) = name {
                assert_eq!(updated.name, n);
            }
            if let Some(min) = min_p {
                assert_eq!(updated.min_players, min);
            }
            if let Some(max) = max_p {
                assert_eq!(updated.max_players, max);
            }
        }

        cleanup_test_db(&pool).await;
    }

    #[tokio::test]
    #[serial]
    async fn test_delete_game() {
        let pool = setup_test_db().await;
        cleanup_test_db(&pool).await;

        let game = create_test_game("Game to Delete");
        let game_id = create_game(&pool, &game).await.expect("Failed to create game");

        delete_game(&pool, game_id).await.expect("Failed to delete game");

        let result = get_game_by_id(&pool, game_id).await;
        assert!(result.is_err());

        cleanup_test_db(&pool).await;
    }

    #[tokio::test]
    #[serial]
    async fn test_search_games_by_name() {
        let pool = setup_test_db().await;
        cleanup_test_db(&pool).await;

        let games = vec![
            create_test_game("Catan"),
            create_test_game("Catacomb"),
            create_test_game("Ticket to Ride"),
        ];

        for game in &games {
            create_game(&pool, game).await.expect("Failed to create game");
        }

        let search = SearchQuery {
            q: Some("Cat".to_string()),
            genre: None,
            theme: None,
            game_type: None,
            min_complexity: None,
            max_complexity: None,
        };

        let results = search_games(&pool, &search).await.expect("Failed to search games");
        assert_eq!(results.len(), 2); // Catan and Catacomb both contain "Cat"

        cleanup_test_db(&pool).await;
    }

    #[tokio::test]
    #[serial]
    async fn test_search_games_parameterized() {
        let pool = setup_test_db().await;
        cleanup_test_db(&pool).await;

        let mut game1 = create_test_game("Strategy Game");
        game1.genre = Some("Strategy".to_string());
        game1.complexity = Some(4.0);

        let mut game2 = create_test_game("Party Game");
        game2.genre = Some("Party".to_string());
        game2.complexity = Some(2.0);

        let mut game3 = create_test_game("Family Game");
        game3.genre = Some("Family".to_string());
        game3.complexity = Some(2.5);

        create_game(&pool, &game1).await.expect("Failed to create game");
        create_game(&pool, &game2).await.expect("Failed to create game");
        create_game(&pool, &game3).await.expect("Failed to create game");

        let test_cases = vec![
            (Some("Strategy"), None, None, 1),
            (Some("Party"), None, None, 1),
            (None, Some(2.0), Some(3.0), 2), // Complexity between 2 and 3
            (None, Some(1.0), Some(5.0), 3), // All games
        ];

        for (genre, min_complexity, max_complexity, expected_count) in test_cases {
            let search = SearchQuery {
                q: None,
                genre: genre.map(|s| s.to_string()),
                theme: None,
                game_type: None,
                min_complexity,
                max_complexity,
            };

            let results = search_games(&pool, &search).await.expect("Failed to search games");
            assert_eq!(results.len(), expected_count);
        }

        cleanup_test_db(&pool).await;
    }

    #[tokio::test]
    #[serial]
    async fn test_get_games_for_suggester() {
        let pool = setup_test_db().await;
        cleanup_test_db(&pool).await;

        let mut game1 = create_test_game("2-4 Player Game");
        game1.min_players = 2;
        game1.max_players = 4;
        game1.average_duration = 60;

        let mut game2 = create_test_game("3-6 Player Game");
        game2.min_players = 3;
        game2.max_players = 6;
        game2.average_duration = 90;

        let mut game3 = create_test_game("1-2 Player Game");
        game3.min_players = 1;
        game3.max_players = 2;
        game3.average_duration = 30;

        create_game(&pool, &game1).await.expect("Failed to create game");
        create_game(&pool, &game2).await.expect("Failed to create game");
        create_game(&pool, &game3).await.expect("Failed to create game");

        // Test player count filtering
        let results = get_games_for_suggester(&pool, 3, None, None, None, None, None)
            .await
            .expect("Failed to get games");
        assert_eq!(results.len(), 2); // game1 and game2 support 3 players

        // Test with max duration
        let results = get_games_for_suggester(&pool, 2, Some(60), None, None, None, None)
            .await
            .expect("Failed to get games");
        assert_eq!(results.len(), 2); // game1 and game3 (60 min or less, support 2 players)

        cleanup_test_db(&pool).await;
    }

    #[tokio::test]
    #[serial]
    async fn test_get_games_for_suggester_parameterized() {
        let pool = setup_test_db().await;
        cleanup_test_db(&pool).await;

        let test_games = vec![
            ("Game A", 1, 2, 30, "Fantasy"),
            ("Game B", 2, 4, 60, "Sci-Fi"),
            ("Game C", 3, 6, 120, "Fantasy"),
            ("Game D", 2, 5, 90, "Medieval"),
        ];

        for (name, min_p, max_p, duration, theme) in &test_games {
            let mut game = create_test_game(name);
            game.min_players = *min_p;
            game.max_players = *max_p;
            game.average_duration = *duration;
            game.theme = Some(theme.to_string());
            create_game(&pool, &game).await.expect("Failed to create game");
        }

        let test_cases = vec![
            (2, None, None, None, 3),     // All games that support 2 players
            (3, Some(90), None, None, 2), // 3 players, max 90 min
            (4, None, None, Some("Fantasy"), 1), // 4 players, Fantasy theme
        ];

        for (player_count, max_duration, min_duration, theme, expected_count) in test_cases {
            let results = get_games_for_suggester(
                &pool,
                player_count,
                max_duration,
                min_duration,
                theme,
                None,
                None,
            )
            .await
            .expect("Failed to get games");
            assert_eq!(results.len(), expected_count);
        }

        cleanup_test_db(&pool).await;
    }
}
