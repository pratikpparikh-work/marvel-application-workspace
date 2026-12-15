use laravel::model::model;
use laravel::time::Timestamp;
use uuid::Uuid;

#[model(table = "characters")]
pub struct CharacterModel {
    #[key]
    pub id: Uuid,
    pub alias: String,
    pub real_name: String,
    pub description: Option<String>,
    pub alignment: String,
    pub status: String,
    pub affiliation_id: Option<Uuid>,
    pub image_url: Option<String>,
    pub external_id: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model(table = "teams")]
pub struct TeamModel {
    #[key]
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model(table = "powers")]
pub struct PowerModel {
    #[key]
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub category: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Debug, Clone, laravel::db::FromRow)]
pub struct AppearanceModel {
    pub id: Uuid,
    pub character_id: Uuid,
    pub title: String,
    pub media_type: String,
    pub release_date: Option<laravel::time::civil::Date>,
    pub created_at: Timestamp,
}

#[model(table = "users")]
pub struct UserModel {
    #[key]
    pub id: Uuid,
    pub email: String,
    pub password_hash: String,
    pub role: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model(table = "custom_rosters")]
pub struct RosterModel {
    #[key]
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Debug, Clone, laravel::db::FromRow)]
pub struct CharacterPowerModel {
    pub character_id: Uuid,
    pub power_id: Uuid,
}

#[derive(Debug, Clone, laravel::db::FromRow)]
pub struct RosterCharacterModel {
    pub roster_id: Uuid,
    pub character_id: Uuid,
}

#[derive(Debug, Clone, laravel::db::FromRow)]
pub struct FavoriteModel {
    pub user_id: Uuid,
    pub character_id: Uuid,
    pub created_at: Timestamp,
}

#[derive(Debug, Clone, laravel::db::FromRow)]
pub struct CharacterSummaryRow {
    pub id: Uuid,
    pub alias: String,
    pub real_name: String,
    pub alignment: String,
    pub status: String,
    pub image_url: Option<String>,
}

#[derive(Debug, Clone, laravel::db::FromRow)]
pub struct TeamSummaryRow {
    pub id: Uuid,
    pub name: String,
}

pub fn to_chrono(ts: Timestamp) -> chrono::DateTime<chrono::Utc> {
    chrono::DateTime::from_timestamp(ts.as_second(), ts.subsec_nanosecond() as u32)
        .unwrap()
        .with_timezone(&chrono::Utc)
}

pub fn from_chrono(dt: chrono::DateTime<chrono::Utc>) -> Timestamp {
    Timestamp::from_second(dt.timestamp()).unwrap()
}

pub fn to_civil_date(date: chrono::NaiveDate) -> laravel::time::civil::Date {
    use chrono::Datelike;
    laravel::time::civil::Date::new(date.year() as i16, date.month() as i8, date.day() as i8)
        .expect("chrono dates are valid civil dates")
}

pub fn from_civil_date(date: laravel::time::civil::Date) -> chrono::NaiveDate {
    chrono::NaiveDate::from_ymd_opt(date.year().into(), date.month() as u32, date.day() as u32)
        .expect("civil dates are valid chrono dates")
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct CharacterRefRow {
    pub id: Uuid,
    pub alias: String,
}

#[derive(Debug, Clone, laravel::db::FromRow)]
pub struct ReleaseRow {
    pub id: Uuid,
    pub kind: String,
    pub title: String,
    pub release_date: laravel::time::civil::Date,
    pub release_date_override: Option<laravel::time::civil::Date>,
    pub source: String,
    pub external_id: String,
    pub image_url: Option<String>,
    pub description: Option<String>,
    pub series: Option<String>,
    pub issue_number: Option<String>,
    pub is_variant: bool,
    pub creators: laravel::db::Json<Vec<String>>,
    pub price_cents: Option<i32>,
    pub foc_date: Option<laravel::time::civil::Date>,
    pub runtime_minutes: Option<i32>,
    pub rated: Option<String>,
    pub director: Option<String>,
    pub genres: laravel::db::Json<Vec<String>>,
    pub imdb_rating: Option<f64>,
    pub status: String,
    pub sync_state: String,
    pub last_seen_at: Option<Timestamp>,
    pub enriched_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub imdb_id: Option<String>,
    pub characters: laravel::db::Json<Vec<CharacterRefRow>>,
    pub previous_date: Option<laravel::time::civil::Date>,
}

#[derive(Debug, Clone, laravel::db::FromRow)]
pub struct DayCountRow {
    pub release_date: laravel::time::civil::Date,
    pub comics: i64,
    pub movies: i64,
}

#[derive(Debug, Clone, laravel::db::FromRow)]
pub struct UpsertReturnRow {
    pub id: Uuid,
    pub inserted: bool,
}

#[derive(Debug, Clone, laravel::db::FromRow)]
pub struct IdRow {
    pub id: Uuid,
}

#[derive(Debug, Clone, laravel::db::FromRow)]
pub struct CountRow {
    pub n: i64,
}

#[derive(Debug, Clone, laravel::db::FromRow)]
pub struct SyncRunRow {
    pub id: Uuid,
    pub kind: String,
    pub status: String,
    pub started_at: Timestamp,
    pub finished_at: Option<Timestamp>,
    pub total: i32,
    pub created: i32,
    pub updated: i32,
    pub failed: i32,
    pub pending: i32,
    pub omdb_calls: i32,
    pub messages: laravel::db::Json<Vec<String>>,
}
