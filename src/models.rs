use chrono::{DateTime, Utc};
use serde::{Deserialize, Deserializer, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

// Helper function to deserialize empty string as None for f64
fn deserialize_optional_f64<'de, D>(deserializer: D) -> Result<Option<f64>, D::Error>
where
    D: Deserializer<'de>,
{
    let s: Option<String> = Option::deserialize(deserializer)?;
    match s {
        Some(s) if s.trim().is_empty() => Ok(None),
        Some(s) => s.parse::<f64>().map(Some).map_err(serde::de::Error::custom),
        None => Ok(None),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct BoardGame {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub min_players: i32,
    pub max_players: i32,
    pub average_duration: i32, // in minutes
    pub complexity: Option<f64>,
    pub scraped_rating: Option<f64>,
    pub user_rating: Option<f64>,
    pub genre: Option<String>,
    pub theme: Option<String>,
    pub game_type: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateBoardGame {
    pub name: String,
    pub description: Option<String>,
    pub min_players: i32,
    pub max_players: i32,
    pub average_duration: i32,
    #[serde(default, deserialize_with = "deserialize_optional_f64")]
    pub complexity: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_optional_f64")]
    pub scraped_rating: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_optional_f64")]
    pub user_rating: Option<f64>,
    pub genre: Option<String>,
    pub theme: Option<String>,
    pub game_type: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateBoardGame {
    pub name: Option<String>,
    pub description: Option<String>,
    pub min_players: Option<i32>,
    pub max_players: Option<i32>,
    pub average_duration: Option<i32>,
    #[serde(default, deserialize_with = "deserialize_optional_f64")]
    pub complexity: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_optional_f64")]
    pub scraped_rating: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_optional_f64")]
    pub user_rating: Option<f64>,
    pub genre: Option<String>,
    pub theme: Option<String>,
    pub game_type: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct SearchQuery {
    pub q: Option<String>,
    pub genre: Option<String>,
    pub theme: Option<String>,
    pub game_type: Option<String>,
    pub min_complexity: Option<f64>,
    pub max_complexity: Option<f64>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct SuggesterQuery {
    pub player_count: i32,
    pub max_duration: Option<i32>,
    pub min_duration: Option<i32>,
    pub preferred_complexity: Option<f64>,
    pub theme: Option<String>,
    pub genre: Option<String>,
    pub game_type: Option<String>,
}
