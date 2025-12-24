# Testing Guide for Board Games RS

## Overview

This project now includes comprehensive test coverage:

1. **Unit Tests** for the database module (src/db.rs)
2. **Integration Tests** for HTTP handlers (tests/integration_tests.rs)
3. **End-to-End Tests** with browser automation (tests/e2e_tests.rs)

## Test Structure

### Database Module Tests (Unit Tests)

Located in `src/db.rs` (bottom of file), these tests cover:

- Creating games
- Reading games by ID
- Listing all games
- Updating games
- Deleting games
- Searching games with various filters
- Game suggester functionality

**Parameterized Tests Included:**
- `test_create_game_parameterized`: Tests game creation with different player counts and durations
- `test_update_game_parameterized`: Tests updating games with various field combinations
- `test_search_games_parameterized`: Tests search with different genre/complexity filters
- `test_get_games_for_suggester_parameterized`: Tests suggester with different player counts and themes

### Handler Integration Tests

Located in `tests/integration_tests.rs`, these tests cover:

- Homepage rendering
- Browse games page (empty and with data)
- Add game form and submission
- Edit game form and submission
- Delete game functionality
- Search functionality
- Game suggester
- API endpoints (/api/games, /api/games/:id)

**Parameterized Tests Included:**
- `test_add_game_post_parameterized`: Tests adding games with various configurations
- `test_search_games_parameterized`: Tests search with different query parameters

### End-to-End Browser Tests

Located in `tests/e2e_tests.rs`, these tests cover:

- Homepage navigation
- Adding games through the UI (happy path)
- Form validation (missing required fields)
- Browsing and editing games
- Search functionality through UI
- Game suggester through UI
- API endpoint testing
- Delete game functionality

**Note:** E2E tests require Selenium WebDriver to be running and are marked with `#[ignore]` by default.

## Running Tests

### Prerequisites

1. **PostgreSQL Database:** Create a test database
   ```bash
   createdb boardgames_test
   ```

2. **Environment Variables:** Set up `.env` file
   ```
   DATABASE_URL=postgresql://postgres:password@localhost/boardgames_test
   ```

3. **For E2E Tests:** Install and run Selenium WebDriver
   ```bash
   # Install chromedriver or use Docker
   docker run -d -p 4444:4444 selenium/standalone-chrome
   ```

### Running Unit and Integration Tests

```bash
# Run all tests (except E2E)
cargo test

# Run only database unit tests
cargo test --lib db::tests

# Run only integration tests
cargo test --test integration_tests

# Run with output
cargo test -- --nocapture
```

### Running End-to-End Tests

E2E tests are marked with `#[ignore]` because they require Selenium WebDriver:

```bash
# First, ensure Selenium is running on localhost:4444

# Run E2E tests
cargo test --test e2e_tests -- --ignored

# Run specific E2E test
cargo test --test e2e_tests test_e2e_add_game_happy_path -- --ignored
```

## Test Database Setup

Tests use a separate `boardgames_test` database to avoid interfering with development data. Each test:

1. Connects to the test database
2. Runs migrations
3. Cleans up data before running
4. Runs the test
5. Cleans up data after running

Tests are marked with `#[serial]` to run sequentially and avoid database conflicts.

## Fixed: Android/Termux Build Issue

### Previous Issue (RESOLVED)
Earlier versions used `runtime-tokio-rustls` for SQLx, which pulled in the `ring` cryptography crate that had linker issues on Android/Termux.

### Solution Applied
Changed Cargo.toml to use `runtime-tokio-native-tls` instead:
```toml
sqlx = { version = "0.8", features = ["runtime-tokio-native-tls", "postgres", ...] }
```

This uses OpenSSL (available on Android/Termux) instead of rustls/ring.

### Current Status
- ✅ Main application builds successfully on Android/Termux
- ✅ Unit tests and integration tests work
- ⚠️ E2E tests still use `ring` (via thirtyfour dev-dependency) but don't affect the main application

## Coverage Summary

### Happy Paths Covered:
- ✅ Creating a new game
- ✅ Browsing all games
- ✅ Viewing a specific game
- ✅ Editing a game
- ✅ Deleting a game
- ✅ Searching games by name, genre, theme, complexity
- ✅ Game suggester with player count, duration, complexity filters
- ✅ API endpoints for listing and retrieving games

### Fail Paths Covered:
- ✅ Viewing non-existent game (returns error)
- ✅ Editing non-existent game (redirects to browse)
- ✅ API request for non-existent game (returns error JSON)
- ✅ Form submission with missing required fields (E2E test)
- ✅ Search with no results

## Refactoring Summary

The codebase has been refactored to separate concerns:

1. **db.rs**: All SQL operations moved here
   - `create_game()`: Insert new game with RETURNING id
   - `get_game_by_id()`: Fetch single game
   - `get_all_games()`: List all games
   - `update_game()`: Update game fields
   - `delete_game()`: Remove game
   - `search_games()`: Dynamic search with filters
   - `get_games_for_suggester()`: Filter for suggester

2. **handlers.rs**: HTTP handlers now call db module functions
   - All SQL queries removed from handlers
   - Cleaner, more testable code
   - Better separation of concerns

3. **Bug Fixes Applied:**
   - Fixed `create_game` to use `RETURNING id` to get the generated UUID
   - This was the issue preventing game addition from working

## Next Steps

To run tests successfully:

1. Set up PostgreSQL test database
2. Configure .env with test database URL
3. Run `cargo test` to execute unit and integration tests
4. Optionally set up Selenium for E2E tests

The tests will help ensure all functionality works correctly and will catch regressions during future development.
