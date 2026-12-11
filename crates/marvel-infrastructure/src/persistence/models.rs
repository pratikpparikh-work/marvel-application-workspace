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
