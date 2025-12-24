# Board Game Collection Manager

A full-stack web application built with Rust for managing your board game collection. Features include comprehensive game tracking, intelligent search, and an AI-powered game suggester.

## Features

- **Complete Game Management**: Add, edit, delete, and browse your board game collection
- **Detailed Game Information**: Track name, description, player count, duration, complexity, ratings, genre, theme, and game type
- **Powerful Search**: Filter games by multiple criteria including genre, theme, complexity, and more
- **Intelligent Game Suggester**: Get smart recommendations based on player count, preferred duration, complexity, and themes
- **Dual Rating System**: Support for both web-scraped ratings and user-provided ratings
- **Modern UI**: Clean, responsive interface built with HTML/CSS/JavaScript
- **RESTful API**: JSON API endpoints for programmatic access

## Tech Stack

- **Backend**: Rust with Axum web framework
- **Database**: PostgreSQL with SQLx
- **Templating**: Tera (Jinja-like templates)
- **Frontend**: HTML5, CSS3, Vanilla JavaScript
- **Runtime**: Tokio async runtime

## Prerequisites

- Rust 1.70+ (install from [rustup.rs](https://rustup.rs))
- PostgreSQL 12+
- Git

## Installation

1. Clone the repository:
```bash
git clone <your-repo-url>
cd boardgames-rs
```

2. Create a PostgreSQL database:
```bash
createdb boardgames
```

3. Configure environment variables:
```bash
cp .env.example .env
```

Edit `.env` with your database credentials:
```
DATABASE_URL=postgresql://username:password@localhost/boardgames
SERVER_HOST=127.0.0.1
SERVER_PORT=3000
```

4. Build and run the application:
```bash
cargo build --release
cargo run --release
```

The application will:
- Connect to the database
- Run migrations automatically
- Start the server on `http://127.0.0.1:3000`

## Usage

### Web Interface

Navigate to `http://localhost:3000` in your browser.

**Main Pages:**
- `/` - Homepage with quick actions
- `/browse` - View all games in your collection
- `/add` - Add a new game
- `/edit/:id` - Edit a specific game
- `/search` - Advanced search with multiple filters
- `/suggester` - Get game recommendations

### Game Model Fields

- **Name** (required): The game's title
- **Description**: Detailed description of the game
- **Min/Max Players** (required): Player count range
- **Average Duration** (required): Typical game length in minutes
- **Complexity**: Difficulty rating (0-5)
- **Scraped Rating**: Rating from BoardGameGeek or similar sites (0-5)
- **User Rating**: Your personal rating (0-5)
- **Genre**: Game category (Strategy, Party, Family, etc.)
- **Theme**: Setting or theme (Fantasy, Sci-Fi, Medieval, etc.)
- **Game Type**: Mechanics (Deckbuilding, Engine Building, Dueling, etc.)

### Game Suggester

The intelligent suggester algorithm scores games based on:
- Player count match (required)
- Duration preferences
- Complexity proximity to your preference
- Theme/genre/type matching
- Combined rating (user or scraped)

Navigate to `/suggester` and provide:
1. Number of players (required)
2. Duration range (optional)
3. Preferred complexity (optional)
4. Theme/genre/type preferences (optional)

The system will return games sorted by best match.

### API Endpoints

- `GET /api/games` - List all games (JSON)
- `GET /api/games/:id` - Get specific game (JSON)

Example:
```bash
curl http://localhost:3000/api/games
```

## Database Schema

```sql
boardgames (
    id UUID PRIMARY KEY,
    name VARCHAR(255) NOT NULL,
    description TEXT,
    min_players INTEGER NOT NULL,
    max_players INTEGER NOT NULL,
    average_duration INTEGER NOT NULL,
    complexity DECIMAL(3, 2),
    scraped_rating DECIMAL(3, 2),
    user_rating DECIMAL(3, 2),
    genre VARCHAR(100),
    theme VARCHAR(100),
    game_type VARCHAR(100),
    created_at TIMESTAMPTZ NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL
)
```

## Development

### Running in Development Mode

```bash
cargo run
```

### Building for Production

```bash
cargo build --release
./target/release/boardgames-rs
```

### Running Migrations Manually

Migrations run automatically on startup, but you can also use SQLx CLI:

```bash
cargo install sqlx-cli --no-default-features --features postgres
sqlx migrate run
```

## Project Structure

```
boardgames-rs/
├── src/
│   ├── main.rs           # Application entry point
│   ├── models.rs         # Data models
│   ├── db.rs            # Database connection
│   └── handlers.rs       # Route handlers
├── templates/            # Tera HTML templates
│   ├── base.html
│   ├── index.html
│   ├── browse.html
│   ├── add.html
│   ├── edit.html
│   ├── search.html
│   ├── suggester.html
│   └── suggestions.html
├── static/
│   ├── css/
│   │   └── style.css    # Application styles
│   └── js/
│       └── app.js       # Interactive features
├── migrations/          # Database migrations
│   └── 20231201000000_create_boardgames.sql
├── Cargo.toml          # Dependencies
└── README.md
```

## Contributing

Feel free to submit issues and enhancement requests!

## License

MIT License - feel free to use this project for personal or commercial purposes.

## Future Enhancements

Potential features to add:
- User authentication and multi-user support
- Image uploads for game covers
- Play session tracking
- Statistics and analytics
- Import from BoardGameGeek
- Mobile app
- Social features (share collections, recommendations)
