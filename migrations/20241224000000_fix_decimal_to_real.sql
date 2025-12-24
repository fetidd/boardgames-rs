-- Fix type mismatch between DECIMAL and f64
-- Change DECIMAL(3,2) to DOUBLE PRECISION to match Rust f64 type

ALTER TABLE boardgames
    ALTER COLUMN complexity TYPE DOUBLE PRECISION,
    ALTER COLUMN scraped_rating TYPE DOUBLE PRECISION,
    ALTER COLUMN user_rating TYPE DOUBLE PRECISION;
