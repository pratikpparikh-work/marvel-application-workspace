use std::path::PathBuf;

use chrono::NaiveDate;
use serde::Deserialize;

use marvel_application::{CuratedMovie, MovieCatalog};
use marvel_core::{AppError, AppResult};
use marvel_domain::ReleaseStatus;

#[derive(Debug, Deserialize)]
struct RawCatalog {
    #[serde(default)]
    movies: Vec<RawMovie>,
}

#[derive(Debug, Deserialize)]
struct RawMovie {
    imdb_id: String,
    title: String,
    release_date: toml::value::Datetime,
    release_date_override: Option<toml::value::Datetime>,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    characters: Vec<String>,
}

fn to_date(value: &toml::value::Datetime, field: &str, imdb_id: &str) -> AppResult<NaiveDate> {
    let date = value
        .date
        .ok_or_else(|| AppError::validation(format!("{}: {} has no date part", imdb_id, field)))?;
    NaiveDate::from_ymd_opt(date.year.into(), date.month.into(), date.day.into())
        .ok_or_else(|| AppError::validation(format!("{}: {} is not a valid date", imdb_id, field)))
}

pub fn parse_movie_catalog(content: &str) -> AppResult<Vec<CuratedMovie>> {
    let raw: RawCatalog =
        toml::from_str(content).map_err(|e| AppError::validation(format!("movies.toml: {}", e)))?;
    let mut seen = std::collections::HashSet::new();
    raw.movies
        .into_iter()
        .map(|m| {
            let imdb_id = m.imdb_id.trim().to_string();
            if !imdb_id.starts_with("tt") || imdb_id.len() < 4 {
                return Err(AppError::validation(format!(
                    "movies.toml: '{}' is not an IMDb id",
                    imdb_id
                )));
            }
            if !seen.insert(imdb_id.clone()) {
                return Err(AppError::validation(format!(
                    "movies.toml: {} is listed twice",
                    imdb_id
                )));
            }
            let status = match m.status.as_deref() {
                None => ReleaseStatus::Released,
                Some(s) => s.parse().map_err(AppError::validation)?,
            };
            Ok(CuratedMovie {
                release_date: to_date(&m.release_date, "release_date", &imdb_id)?,
                release_date_override: m
                    .release_date_override
                    .as_ref()
                    .map(|d| to_date(d, "release_date_override", &imdb_id))
                    .transpose()?,
                imdb_id,
                title: m.title.trim().to_string(),
                status,
                characters: m.characters,
            })
        })
        .collect()
}

#[derive(Debug, Clone)]
pub struct FileMovieCatalog {
    path: PathBuf,
}

impl FileMovieCatalog {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }
}

impl MovieCatalog for FileMovieCatalog {
    fn load(&self) -> AppResult<Vec<CuratedMovie>> {
        let content = std::fs::read_to_string(&self.path).map_err(|e| {
            AppError::internal(format!(
                "cannot read movie list {}: {}",
                self.path.display(),
                e
            ))
        })?;
        parse_movie_catalog(&content)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_entries_with_override_and_status() {
        let movies = parse_movie_catalog(
            r#"
[[movies]]
imdb_id = "tt0000001"
title = "Future Film"
release_date = 2027-05-01
release_date_override = 2027-07-04
status = "announced"
characters = ["346", "Iron Man"]
"#,
        )
        .unwrap();
        assert_eq!(movies.len(), 1);
        assert_eq!(movies[0].status, ReleaseStatus::Announced);
        assert_eq!(
            movies[0].release_date_override,
            NaiveDate::from_ymd_opt(2027, 7, 4)
        );
    }

    #[test]
    fn rejects_duplicates_and_bad_ids() {
        let dup = "[[movies]]\nimdb_id = \"tt1234\"\ntitle = \"A\"\nrelease_date = 2020-01-01\n\
                   [[movies]]\nimdb_id = \"tt1234\"\ntitle = \"B\"\nrelease_date = 2020-01-01\n";
        assert!(parse_movie_catalog(dup).is_err());
        let bad = "[[movies]]\nimdb_id = \"1234\"\ntitle = \"A\"\nrelease_date = 2020-01-01\n";
        assert!(parse_movie_catalog(bad).is_err());
    }

    #[test]
    fn repository_movie_list_is_valid() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/releases/movies.toml"
        );
        let movies = FileMovieCatalog::new(path).load().unwrap();
        assert!(movies.len() >= 40);
        let doomsday = movies.iter().find(|m| m.imdb_id == "tt21357150").unwrap();
        assert_eq!(doomsday.title, "Avengers: Doomsday");
        assert_eq!(doomsday.status, ReleaseStatus::Announced);
        let shared: Vec<_> = movies
            .iter()
            .filter(|m| {
                m.characters.contains(&"346".to_string())
                    && m.characters.contains(&"149".to_string())
            })
            .map(|m| m.title.as_str())
            .collect();
        assert!(shared.contains(&"Avengers: Endgame"));
    }
}
