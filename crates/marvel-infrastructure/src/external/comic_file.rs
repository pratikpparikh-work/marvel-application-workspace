use std::collections::HashSet;
use std::path::{Path, PathBuf};

use async_trait::async_trait;
use chrono::NaiveDate;
use serde::Deserialize;
use serde_json::value::RawValue;

use marvel_application::{ComicBatch, ComicReleaseRecord, ComicReleaseSource};
use marvel_core::{AppError, AppResult};
use marvel_domain::ComicDetails;

#[derive(Deserialize)]
struct ComicFile<'a> {
    #[serde(borrow)]
    comics: Vec<&'a RawValue>,
}

#[derive(Deserialize)]
struct ComicRow {
    id: String,
    title: String,
    series: Option<String>,
    issue_number: Option<String>,
    on_sale_date: String,
    foc_date: Option<String>,
    #[serde(default)]
    creators: Vec<String>,
    price_cents: Option<i32>,
    #[serde(default)]
    is_variant: bool,
    cover_url: Option<String>,
    description: Option<String>,
    #[serde(default)]
    characters: Vec<String>,
}

fn line_of(text: &str, part: &str) -> usize {
    let offset = (part.as_ptr() as usize).saturating_sub(text.as_ptr() as usize);
    text.get(..offset)
        .map(|prefix| prefix.matches('\n').count() + 1)
        .unwrap_or(1)
}

fn parse_date(field: &str, value: &str) -> Result<NaiveDate, String> {
    NaiveDate::parse_from_str(value.trim(), "%Y-%m-%d")
        .map_err(|_| format!("{field} '{value}' is not a YYYY-MM-DD date"))
}

fn validate(row: ComicRow) -> Result<ComicReleaseRecord, String> {
    let id = row.id.trim().to_string();
    if id.is_empty() {
        return Err("id is empty".into());
    }
    let title = row.title.trim().to_string();
    if title.is_empty() {
        return Err(format!("{id}: title is empty"));
    }
    let on_sale_date =
        parse_date("on_sale_date", &row.on_sale_date).map_err(|e| format!("{id}: {e}"))?;
    let foc_date = row
        .foc_date
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .map(|s| parse_date("foc_date", s))
        .transpose()
        .map_err(|e| format!("{id}: {e}"))?;
    if matches!(row.price_cents, Some(p) if p < 0) {
        return Err(format!("{id}: price_cents is negative"));
    }
    let cover_url = row
        .cover_url
        .filter(|u| u.starts_with("https://") || u.starts_with("http://"));
    Ok(ComicReleaseRecord {
        external_id: id,
        title,
        on_sale_date,
        details: ComicDetails {
            series: row.series.filter(|s| !s.trim().is_empty()),
            issue_number: row.issue_number.filter(|s| !s.trim().is_empty()),
            is_variant: row.is_variant,
            creators: row.creators,
            price_cents: row.price_cents,
            foc_date,
        },
        cover_url,
        description: row.description.filter(|s| !s.trim().is_empty()),
        characters: row.characters,
    })
}

pub fn parse_comic_file(name: &str, text: &str) -> ComicBatch {
    let mut batch = ComicBatch::default();
    let file: ComicFile = match serde_json::from_str(text) {
        Ok(f) => f,
        Err(e) => {
            batch
                .rejected
                .push(format!("{name}:{}: file skipped, {}", e.line(), e));
            return batch;
        }
    };
    for raw in file.comics {
        let line = line_of(text, raw.get());
        match serde_json::from_str::<ComicRow>(raw.get())
            .map_err(|e| {
                let text = e.to_string();
                match text.find(" at line ") {
                    Some(i) => text.get(..i).unwrap_or(&text).to_string(),
                    None => text,
                }
            })
            .and_then(validate)
        {
            Ok(record) => batch.records.push(record),
            Err(e) => batch.rejected.push(format!("{name}:{line}: {e}")),
        }
    }
    batch
}

pub struct FileComicSource {
    dir: PathBuf,
}

impl FileComicSource {
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    fn load_all(&self) -> AppResult<ComicBatch> {
        let entries = std::fs::read_dir(&self.dir).map_err(|e| {
            AppError::external(format!(
                "comic import folder {} can't be read: {}",
                self.dir.display(),
                e
            ))
        })?;
        let mut files: Vec<PathBuf> = entries
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|x| x == "json"))
            .collect();
        files.sort();

        let mut all = ComicBatch::default();
        let mut seen = HashSet::new();
        for path in files {
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            let text = match std::fs::read_to_string(&path) {
                Ok(t) => t,
                Err(e) => {
                    all.rejected.push(format!("{name}: can't be read, {e}"));
                    continue;
                }
            };
            let batch = parse_comic_file(&name, &text);
            all.rejected.extend(batch.rejected);
            for record in batch.records {
                if seen.insert(record.external_id.clone()) {
                    all.records.push(record);
                } else {
                    all.rejected.push(format!(
                        "{name}: duplicate id {} skipped",
                        record.external_id
                    ));
                }
            }
        }
        Ok(all)
    }
}

#[async_trait]
impl ComicReleaseSource for FileComicSource {
    async fn fetch_range(
        &self,
        start: NaiveDate,
        end: NaiveDate,
        include_variants: bool,
    ) -> AppResult<ComicBatch> {
        let mut batch = self.load_all()?;
        batch.records.retain(|r| {
            r.on_sale_date >= start
                && r.on_sale_date <= end
                && (include_variants || !r.details.is_variant)
        });
        Ok(batch)
    }

    fn name(&self) -> &'static str {
        "file"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"{
  "source": "file",
  "comics": [
    {
      "id": "a-1",
      "title": "Alpha #1",
      "series": "Alpha",
      "issue_number": "1",
      "on_sale_date": "2026-12-16",
      "foc_date": "2026-11-23",
      "creators": ["W", "A"],
      "price_cents": 499,
      "is_variant": false,
      "characters": ["620"]
    },
    {
      "id": "a-1-var",
      "title": "Alpha #1 (Variant)",
      "on_sale_date": "2026-12-16",
      "is_variant": true
    },
    {
      "id": "bad-date",
      "title": "Broken",
      "on_sale_date": "16/12/2026"
    },
    {
      "title": "No id"
    },
    {
      "id": "neg",
      "title": "Negative",
      "on_sale_date": "2026-12-23",
      "price_cents": -1,
      "cover_url": "javascript:alert(1)"
    }
  ]
}"#;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    #[test]
    fn bad_rows_are_reported_with_line_numbers_not_fatal() {
        let batch = parse_comic_file("sample.json", SAMPLE);
        assert_eq!(batch.records.len(), 2);
        assert_eq!(batch.rejected.len(), 3, "{:?}", batch.rejected);
        assert!(
            batch.rejected[0].starts_with("sample.json:22:"),
            "{:?}",
            batch.rejected
        );
        assert!(batch.rejected[0].contains("on_sale_date"));
        assert!(
            batch.rejected[1].starts_with("sample.json:27:"),
            "{:?}",
            batch.rejected
        );
        assert!(
            batch.rejected[1].ends_with("missing field `id`"),
            "{:?}",
            batch.rejected
        );
        assert!(batch.rejected[2].contains("price_cents is negative"));
        let first = &batch.records[0];
        assert_eq!(first.details.foc_date, Some(d(2026, 11, 23)));
        assert_eq!(first.details.price_cents, Some(499));
        assert_eq!(first.characters, vec!["620".to_string()]);
    }

    #[test]
    fn broken_json_skips_the_file_with_its_line() {
        let batch = parse_comic_file("broken.json", "{\n  \"comics\": [\n    {,\n  ]\n}");
        assert!(batch.records.is_empty());
        assert_eq!(batch.rejected.len(), 1);
        assert!(
            batch.rejected[0].starts_with("broken.json:3:"),
            "{:?}",
            batch.rejected
        );
    }

    #[test]
    fn unsafe_cover_urls_are_dropped() {
        let text = r#"{"comics":[{"id":"x","title":"X","on_sale_date":"2026-12-16","cover_url":"javascript:alert(1)"}]}"#;
        let batch = parse_comic_file("x.json", text);
        assert_eq!(batch.records[0].cover_url, None);
    }

    #[tokio::test]
    async fn range_and_variant_filters() {
        let dir = std::env::temp_dir().join(format!("comic-src-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("one.json"), SAMPLE).unwrap();
        std::fs::write(
            dir.join("two.json"),
            r#"{"comics":[{"id":"a-1","title":"Dup","on_sale_date":"2026-12-16"},{"id":"b-2","title":"Beta #2","on_sale_date":"2027-01-06"}]}"#,
        )
        .unwrap();
        std::fs::write(dir.join("notes.txt"), "ignored").unwrap();
        let source = FileComicSource::new(&dir);

        let week = source
            .fetch_range(d(2026, 12, 13), d(2026, 12, 19), false)
            .await
            .unwrap();
        assert_eq!(week.records.len(), 1);
        assert!(week.rejected.iter().any(|r| r.contains("duplicate id a-1")));

        let with_variants = source
            .fetch_range(d(2026, 12, 13), d(2026, 12, 19), true)
            .await
            .unwrap();
        assert_eq!(with_variants.records.len(), 2);

        let all = source
            .fetch_range(d(2026, 1, 1), d(2027, 12, 31), true)
            .await
            .unwrap();
        assert_eq!(all.records.len(), 3);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[tokio::test]
    async fn missing_folder_is_an_error() {
        let source = FileComicSource::new("/definitely/not/here");
        assert!(
            source
                .fetch_range(d(2026, 1, 1), d(2026, 12, 31), true)
                .await
                .is_err()
        );
    }

    #[tokio::test]
    async fn repo_demo_file_covers_the_demo_week() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/releases/comics");
        let source = FileComicSource::new(dir);
        let week = source
            .fetch_range(d(2026, 12, 13), d(2026, 12, 19), false)
            .await
            .unwrap();
        assert!(week.rejected.is_empty(), "{:?}", week.rejected);
        assert_eq!(week.records.len(), 7);
    }
}
