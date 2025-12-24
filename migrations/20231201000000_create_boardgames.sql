-- Create boardgames table
CREATE TABLE IF NOT EXISTS boardgames (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(255) NOT NULL,
    description TEXT,
    min_players INTEGER NOT NULL,
    max_players INTEGER NOT NULL,
    average_duration INTEGER NOT NULL, -- in minutes
    complexity DECIMAL(3, 2) CHECK (complexity >= 0 AND complexity <= 5),
    scraped_rating DECIMAL(3, 2) CHECK (scraped_rating >= 0 AND scraped_rating <= 5),
    user_rating DECIMAL(3, 2) CHECK (user_rating >= 0 AND user_rating <= 5),
    genre VARCHAR(100),
    theme VARCHAR(100),
    game_type VARCHAR(100), -- deckbuilding, enginebuilding, dueling, etc.
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Create index for faster searches
CREATE INDEX idx_boardgames_name ON boardgames(name);
CREATE INDEX idx_boardgames_genre ON boardgames(genre);
CREATE INDEX idx_boardgames_theme ON boardgames(theme);
CREATE INDEX idx_boardgames_game_type ON boardgames(game_type);
CREATE INDEX idx_boardgames_complexity ON boardgames(complexity);
CREATE INDEX idx_boardgames_players ON boardgames(min_players, max_players);
