use std::str::FromStr;
use std::sync::Arc;

use chrono::NaiveDate;

use marvel_core::{AppError, AppResult, ErrorDetail, Id};
use marvel_domain::ReleaseKind;

use crate::dtos::{
    ReleaseListResponse, ReleaseQueryParams, ReleaseResponse, ReleaseSummaryResponse,
};
use crate::traits::{ReleaseFilter, ReleaseRepository};

pub const MAX_RANGE_DAYS: i64 = 366;
pub const MAX_RELEASE_ROWS: u64 = 2000;

#[derive(Clone)]
pub struct ReleaseService {
    repo: Arc<dyn ReleaseRepository>,
}

fn invalid(field: &str, message: impl Into<String>) -> AppError {
    AppError::validation_detailed(
        "invalid release query",
        vec![ErrorDetail {
            field: field.to_string(),
            message: message.into(),
        }],
    )
}

fn parse_date(field: &str, value: Option<&str>) -> AppResult<NaiveDate> {
    let raw = value
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| invalid(field, "is required (YYYY-MM-DD)"))?;
    NaiveDate::parse_from_str(raw, "%Y-%m-%d")
        .map_err(|_| invalid(field, format!("'{}' is not a date (YYYY-MM-DD)", raw)))
}

pub fn parse_kind(value: Option<&str>) -> AppResult<Option<ReleaseKind>> {
    match value.map(str::trim).filter(|s| !s.is_empty()) {
        None => Ok(None),
        Some(s) if s.eq_ignore_ascii_case("all") => Ok(None),
        Some(s) => ReleaseKind::from_str(s)
            .map(Some)
            .map_err(|_| invalid("kind", "must be comic, movie or all")),
    }
}

pub fn build_filter(params: &ReleaseQueryParams) -> AppResult<ReleaseFilter> {
    let start = parse_date("start", params.start.as_deref())?;
    let end = parse_date("end", params.end.as_deref())?;
    if start > end {
        return Err(invalid("end", "must not be before start"));
    }
    let days = (end - start).num_days() + 1;
    if days > MAX_RANGE_DAYS {
        return Err(invalid(
            "end",
            format!("range is {} days, at most {} allowed", days, MAX_RANGE_DAYS),
        ));
    }
    let kind = parse_kind(params.kind.as_deref())?;
    let character_id = match params
        .character_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        None => None,
        Some(s) => Some(Id::from_str(s).map_err(|_| invalid("character_id", "must be a UUID"))?),
    };
    let query = params
        .q
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.chars().take(100).collect());
    Ok(ReleaseFilter {
        start,
        end,
        kind,
        include_variants: params.variants.unwrap_or(false),
        include_cancelled: false,
        query,
        character_id,
        limit: MAX_RELEASE_ROWS,
    })
}

fn kind_label(kind: Option<ReleaseKind>) -> String {
    kind.map(|k| k.as_str().to_string())
        .unwrap_or_else(|| "all".to_string())
}

impl ReleaseService {
    pub fn new(repo: Arc<dyn ReleaseRepository>) -> Self {
        Self { repo }
    }

    pub async fn list(&self, params: &ReleaseQueryParams) -> AppResult<ReleaseListResponse> {
        let filter = build_filter(params)?;
        self.list_filtered(filter).await
    }

    pub async fn list_filtered(&self, mut filter: ReleaseFilter) -> AppResult<ReleaseListResponse> {
        let cap = filter.limit.clamp(1, MAX_RELEASE_ROWS);
        filter.limit = cap + 1;
        let mut records = self
            .repo
            .list(&filter)
            .await
            .map_err(|e| AppError::database(e.to_string()))?;
        let truncated = records.len() as u64 > cap;
        records.truncate(cap as usize);
        let releases: Vec<ReleaseResponse> = records.into_iter().map(Into::into).collect();
        Ok(ReleaseListResponse {
            start: filter.start,
            end: filter.end,
            kind: kind_label(filter.kind),
            variants: filter.include_variants,
            count: releases.len(),
            truncated,
            releases,
        })
    }

    pub async fn summary(&self, params: &ReleaseQueryParams) -> AppResult<ReleaseSummaryResponse> {
        let filter = build_filter(params)?;
        let days = self
            .repo
            .summary(&filter)
            .await
            .map_err(|e| AppError::database(e.to_string()))?;
        let total = days.iter().map(|d| d.comics + d.movies).sum();
        Ok(ReleaseSummaryResponse {
            start: filter.start,
            end: filter.end,
            kind: kind_label(filter.kind),
            variants: filter.include_variants,
            total,
            days,
        })
    }

    pub async fn get(&self, id: &Id) -> AppResult<ReleaseResponse> {
        self.repo
            .find_by_id(id)
            .await
            .map_err(|e| AppError::database(e.to_string()))?
            .map(Into::into)
            .ok_or_else(|| AppError::not_found(format!("release with id {} not found", id)))
    }

    pub async fn list_for_character(
        &self,
        character_id: &Id,
        params: &ReleaseQueryParams,
    ) -> AppResult<ReleaseListResponse> {
        let mut params = params.clone();
        params.start.get_or_insert_with(|| "1900-01-01".to_string());
        params.end.get_or_insert_with(|| "2100-12-31".to_string());
        params.character_id = Some(character_id.to_string());
        let start = parse_date("start", params.start.as_deref())?;
        let end = parse_date("end", params.end.as_deref())?;
        if start > end {
            return Err(invalid("end", "must not be before start"));
        }
        let filter = ReleaseFilter {
            start,
            end,
            kind: parse_kind(params.kind.as_deref())?,
            include_variants: params.variants.unwrap_or(false),
            include_cancelled: false,
            query: None,
            character_id: Some(*character_id),
            limit: MAX_RELEASE_ROWS,
        };
        self.list_filtered(filter).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params(start: &str, end: &str) -> ReleaseQueryParams {
        ReleaseQueryParams {
            start: Some(start.into()),
            end: Some(end.into()),
            ..Default::default()
        }
    }

    #[test]
    fn week_range_is_valid_with_defaults() {
        let filter = build_filter(&params("2026-12-13", "2026-12-19")).unwrap();
        assert_eq!(filter.kind, None);
        assert!(!filter.include_variants);
        assert!(!filter.include_cancelled);
        assert_eq!(filter.limit, MAX_RELEASE_ROWS);
    }

    #[test]
    fn start_after_end_is_rejected() {
        let err = build_filter(&params("2026-12-19", "2026-12-13")).unwrap_err();
        assert_eq!(err.status_code(), 400);
        assert_eq!(err.details()[0].field, "end");
    }

    #[test]
    fn leap_year_fits_but_367_days_do_not() {
        assert!(build_filter(&params("2028-01-01", "2028-12-31")).is_ok());
        let err = build_filter(&params("2026-01-01", "2027-01-02")).unwrap_err();
        assert!(err.details()[0].message.contains("367"));
    }

    #[test]
    fn missing_or_bad_dates_are_validation_errors() {
        let mut p = params("2026-12-13", "2026-12-19");
        p.start = None;
        assert_eq!(build_filter(&p).unwrap_err().details()[0].field, "start");
        let err = build_filter(&params("2026-02-30", "2026-03-01")).unwrap_err();
        assert_eq!(err.details()[0].field, "start");
    }

    #[test]
    fn kind_accepts_all_comic_movie() {
        let mut p = params("2026-12-13", "2026-12-19");
        p.kind = Some("all".into());
        assert_eq!(build_filter(&p).unwrap().kind, None);
        p.kind = Some("movie".into());
        assert_eq!(build_filter(&p).unwrap().kind, Some(ReleaseKind::Movie));
        p.kind = Some("tv".into());
        assert_eq!(build_filter(&p).unwrap_err().details()[0].field, "kind");
    }

    #[test]
    fn character_id_must_be_uuid_and_query_is_trimmed() {
        let mut p = params("2026-12-13", "2026-12-19");
        p.character_id = Some("nope".into());
        assert!(build_filter(&p).is_err());
        p.character_id = Some(Id::new().to_string());
        p.q = Some("  spider  ".into());
        let f = build_filter(&p).unwrap();
        assert!(f.character_id.is_some());
        assert_eq!(f.query.as_deref(), Some("spider"));
    }
}
