use std::collections::BTreeMap;
use std::sync::Arc;

use chrono::{Datelike, Duration, Local, NaiveDate, Weekday};
use clap::{Subcommand, ValueEnum};
use serde::Deserialize;

use crate::api_client::{ApiClient, ReleaseStatus, SyncReport};
use crate::auth::TokenStore;

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum View {
    Day,
    #[value(name = "3day")]
    ThreeDay,
    Workweek,
    Week,
    Month,
    Year,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum KindArg {
    Comic,
    Movie,
    All,
}

impl KindArg {
    fn as_str(self) -> &'static str {
        match self {
            Self::Comic => "comic",
            Self::Movie => "movie",
            Self::All => "all",
        }
    }
}

#[derive(Debug, Subcommand)]
pub enum ReleaseCommands {
    #[command(about = "List releases for a calendar view (GET /releases)")]
    List {
        #[arg(long, value_enum, default_value_t = View::Week)]
        view: View,

        #[arg(long, help = "Anchor date, YYYY-MM-DD (default: today)")]
        date: Option<NaiveDate>,

        #[arg(long, help = "Explicit start date; overrides --view")]
        start: Option<NaiveDate>,

        #[arg(long, help = "Explicit end date; overrides --view")]
        end: Option<NaiveDate>,

        #[arg(long, value_enum, default_value_t = KindArg::All)]
        kind: KindArg,

        #[arg(long, help = "Include variant covers")]
        variants: bool,

        #[arg(short, long, help = "Filter by title or series")]
        query: Option<String>,
    },

    #[command(about = "Load the curated movie list and enrich it from OMDb (admin)")]
    SyncMovies {
        #[arg(long, help = "Only this IMDb ID (e.g. tt4154796)")]
        imdb_id: Option<String>,

        #[arg(long, help = "Refetch even if enriched recently")]
        force: bool,

        #[arg(
            long,
            default_value_t = 0,
            help = "Seconds between OMDb calls (max 10)"
        )]
        delay_seconds: u64,
    },

    #[command(about = "Show the last release syncs, OMDb usage and data freshness")]
    Status,

    #[command(about = "Import comics from the configured comic source (admin)")]
    SyncComics {
        #[arg(long, help = "Window start, YYYY-MM-DD (default: 8 weeks ago)")]
        start: Option<NaiveDate>,

        #[arg(long, help = "Window end, YYYY-MM-DD (default: 26 weeks ahead)")]
        end: Option<NaiveDate>,
    },

    #[command(about = "Sync movies, then comics for the default window (admin)")]
    SyncAll {
        #[arg(
            long,
            default_value_t = 0,
            help = "Seconds between OMDb calls (max 10)"
        )]
        delay_seconds: u64,
    },

    #[command(
        about = "Search OMDb for Marvel films in a year that are not in the catalog (admin)"
    )]
    Discover {
        #[arg(long, help = "Release year to search")]
        year: i32,
    },
}

pub fn render_report(report: &SyncReport) -> String {
    let mut out = format!(
        "=== Release sync: {} ({}) ===\n  Total:        {}\n  Created:      {}\n  Updated:      {}\n  Enriched:     {}\n  Skipped:      {}\n  Pending:      {}\n  Needs review: {}\n  Failed:       {}\n  Tagged:       {}\n  OMDb calls:   {}\n",
        report.kind,
        report.outcome,
        report.total,
        report.created,
        report.updated,
        report.enriched,
        report.skipped,
        report.pending,
        report.needs_review,
        report.failed,
        report.tagged,
        report.omdb_calls
    );
    for message in &report.messages {
        out.push_str(&format!("  ! {}\n", message));
    }
    out
}

pub fn render_status(status: &ReleaseStatus) -> String {
    let mut out = String::from("=== Release sync status ===\n");
    out.push_str(&format!(
        "  OMDb:         {} ({} of {} calls used today)\n",
        if status.omdb_configured {
            "configured"
        } else {
            "no key, enrichment off"
        },
        status.omdb_calls_today,
        status.omdb_daily_budget
    ));
    out.push_str(&format!(
        "  Comic source: {}\n",
        status.comic_source.as_deref().unwrap_or("none")
    ));
    for kind in ["movies", "comics"] {
        out.push_str(&format!(
            "  Last {:<7} {}\n",
            format!("{kind}:"),
            status
                .last_success
                .get(kind)
                .map(String::as_str)
                .unwrap_or("never")
        ));
    }
    if !status.running.is_empty() {
        out.push_str(&format!("  Running now:  {}\n", status.running.join(", ")));
    }
    if !status.recent_runs.is_empty() {
        out.push_str("\n  Recent runs:\n");
        for run in &status.recent_runs {
            out.push_str(&format!(
                "    {}  {:<7} {:<9} total {:>3}  new {:>3}  updated {:>3}  failed {:>3}  pending {:>3}  omdb {:>3}\n",
                run.started_at.get(..19).unwrap_or(&run.started_at),
                run.kind,
                run.status,
                run.total,
                run.created,
                run.updated,
                run.failed,
                run.pending,
                run.omdb_calls
            ));
        }
    }
    out
}

pub fn combined_exit_code(codes: &[i32]) -> i32 {
    if codes.contains(&1) {
        1
    } else if codes.contains(&2) {
        2
    } else {
        0
    }
}

pub fn exit_code(outcome: &str) -> i32 {
    match outcome {
        "partial" => 2,
        "failed" => 1,
        _ => 0,
    }
}

pub fn visible_range(view: View, anchor: NaiveDate) -> (NaiveDate, NaiveDate) {
    match view {
        View::Day => (anchor, anchor),
        View::ThreeDay => (anchor, anchor + Duration::days(2)),
        View::Workweek => {
            let monday = anchor - Duration::days(anchor.weekday().num_days_from_monday() as i64);
            (monday, monday + Duration::days(4))
        }
        View::Week => {
            let sunday = anchor - Duration::days(anchor.weekday().num_days_from_sunday() as i64);
            (sunday, sunday + Duration::days(6))
        }
        View::Month => {
            let first = anchor.with_day(1).expect("day 1 exists");
            let next = if first.month() == 12 {
                NaiveDate::from_ymd_opt(first.year() + 1, 1, 1)
            } else {
                NaiveDate::from_ymd_opt(first.year(), first.month() + 1, 1)
            }
            .expect("first of next month exists");
            (first, next - Duration::days(1))
        }
        View::Year => (
            NaiveDate::from_ymd_opt(anchor.year(), 1, 1).expect("jan 1"),
            NaiveDate::from_ymd_opt(anchor.year(), 12, 31).expect("dec 31"),
        ),
    }
}

#[derive(Debug, Deserialize)]
pub struct CharacterRef {
    pub alias: String,
}

#[derive(Debug, Deserialize)]
pub struct ReleaseItem {
    pub kind: String,
    pub title: String,
    pub release_date: NaiveDate,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub is_variant: bool,
    pub price_cents: Option<i32>,
    pub runtime_minutes: Option<i32>,
    pub director: Option<String>,
    #[serde(default)]
    pub characters: Vec<CharacterRef>,
}

#[derive(Debug, Deserialize)]
pub struct ReleaseList {
    pub start: NaiveDate,
    pub end: NaiveDate,
    pub count: usize,
    pub truncated: bool,
    pub releases: Vec<ReleaseItem>,
}

fn describe(item: &ReleaseItem) -> String {
    let mut parts = Vec::new();
    if item.kind == "movie" {
        if let Some(minutes) = item.runtime_minutes {
            parts.push(format!("{} min", minutes));
        }
        if let Some(director) = &item.director {
            parts.push(director.clone());
        }
        if item.status == "announced" {
            parts.push("date may change".to_string());
        }
    } else {
        if let Some(cents) = item.price_cents {
            parts.push(format!("${}.{:02}", cents / 100, cents % 100));
        }
        if item.is_variant {
            parts.push("variant".to_string());
        }
    }
    if !item.characters.is_empty() {
        let names: Vec<&str> = item.characters.iter().map(|c| c.alias.as_str()).collect();
        parts.push(names.join(", "));
    }
    parts.join(" · ")
}

pub fn render_list(list: &ReleaseList) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "Releases {} to {} ({} found{})\n",
        list.start,
        list.end,
        list.count,
        if list.truncated { ", truncated" } else { "" }
    ));
    if list.releases.is_empty() {
        out.push_str("  (no releases in this range)\n");
        return out;
    }
    let mut by_day: BTreeMap<NaiveDate, Vec<&ReleaseItem>> = BTreeMap::new();
    for item in &list.releases {
        by_day.entry(item.release_date).or_default().push(item);
    }
    for (day, items) in by_day {
        out.push_str(&format!("\n{} ({})\n", day, weekday_name(day.weekday())));
        for item in items {
            let badge = if item.kind == "movie" {
                "MOVIE"
            } else {
                "COMIC"
            };
            let detail = describe(item);
            if detail.is_empty() {
                out.push_str(&format!("  [{}] {}\n", badge, item.title));
            } else {
                out.push_str(&format!("  [{}] {} — {}\n", badge, item.title, detail));
            }
        }
    }
    out
}

fn weekday_name(day: Weekday) -> &'static str {
    match day {
        Weekday::Mon => "Mon",
        Weekday::Tue => "Tue",
        Weekday::Wed => "Wed",
        Weekday::Thu => "Thu",
        Weekday::Fri => "Fri",
        Weekday::Sat => "Sat",
        Weekday::Sun => "Sun",
    }
}

fn require_token(token_store: &TokenStore) -> Result<String, Box<dyn std::error::Error>> {
    Ok(token_store
        .load()
        .ok_or_else(|| "Not authenticated. Run 'marvel-cli login' first.".to_string())?
        .access_token)
}

pub async fn run(
    api_client: &Arc<ApiClient>,
    token_store: &Arc<TokenStore>,
    command: &ReleaseCommands,
) -> Result<i32, Box<dyn std::error::Error>> {
    match command {
        ReleaseCommands::List {
            view,
            date,
            start,
            end,
            kind,
            variants,
            query,
        } => {
            let token = require_token(token_store)?;
            let anchor = date.unwrap_or_else(|| Local::now().date_naive());
            let (mut s, mut e) = visible_range(*view, anchor);
            if let Some(start) = start {
                s = *start;
            }
            if let Some(end) = end {
                e = *end;
            }
            let list = api_client
                .list_releases(&token, s, e, kind.as_str(), *variants, query.as_deref())
                .await?;
            print!("{}", render_list(&list));
            Ok(0)
        }
        ReleaseCommands::SyncMovies {
            imdb_id,
            force,
            delay_seconds,
        } => {
            let token = require_token(token_store)?;
            let report = api_client
                .sync_movies(&token, imdb_id.as_deref(), *force, *delay_seconds)
                .await?;
            print!("{}", render_report(&report));
            Ok(exit_code(&report.outcome))
        }
        ReleaseCommands::Status => {
            let token = require_token(token_store)?;
            let status = api_client.release_status(&token).await?;
            print!("{}", render_status(&status));
            Ok(0)
        }
        ReleaseCommands::SyncComics { start, end } => {
            let token = require_token(token_store)?;
            let report = api_client.sync_comics(&token, *start, *end).await?;
            print!("{}", render_report(&report));
            Ok(exit_code(&report.outcome))
        }
        ReleaseCommands::SyncAll { delay_seconds } => {
            let token = require_token(token_store)?;
            let mut codes = Vec::new();
            match api_client
                .sync_movies(&token, None, false, *delay_seconds)
                .await
            {
                Ok(report) => {
                    print!("{}", render_report(&report));
                    codes.push(exit_code(&report.outcome));
                }
                Err(e) => {
                    eprintln!("Movie sync failed: {}", e);
                    codes.push(1);
                }
            }
            match api_client.sync_comics(&token, None, None).await {
                Ok(report) => {
                    print!("{}", render_report(&report));
                    codes.push(exit_code(&report.outcome));
                }
                Err(e) => {
                    eprintln!("Comic sync failed: {}", e);
                    codes.push(1);
                }
            }
            Ok(combined_exit_code(&codes))
        }
        ReleaseCommands::Discover { year } => {
            let token = require_token(token_store)?;
            let candidates = api_client.discover_movies(&token, *year).await?;
            if candidates.is_empty() {
                println!("No OMDb results for {}.", year);
            }
            for c in &candidates {
                println!(
                    "{}  {:<6} {}{}",
                    c.imdb_id,
                    c.year,
                    c.title,
                    if c.in_catalog { "  (in catalog)" } else { "" }
                );
            }
            println!("Add new films to data/releases/movies.toml by hand after checking them.");
            Ok(0)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    #[test]
    fn outcome_maps_to_exit_code() {
        assert_eq!(exit_code("success"), 0);
        assert_eq!(exit_code("skipped"), 0);
        assert_eq!(exit_code("partial"), 2);
        assert_eq!(exit_code("failed"), 1);
        assert_eq!(combined_exit_code(&[0, 0]), 0);
        assert_eq!(combined_exit_code(&[0, 2]), 2);
        assert_eq!(combined_exit_code(&[2, 1]), 1);
    }

    #[test]
    fn week_runs_sunday_to_saturday() {
        assert_eq!(
            visible_range(View::Week, d(2026, 12, 15)),
            (d(2026, 12, 13), d(2026, 12, 19))
        );
    }

    #[test]
    fn workweek_runs_monday_to_friday() {
        assert_eq!(
            visible_range(View::Workweek, d(2026, 12, 13)),
            (d(2026, 12, 7), d(2026, 12, 11))
        );
    }

    #[test]
    fn month_and_year_cover_whole_periods() {
        assert_eq!(
            visible_range(View::Month, d(2028, 2, 10)),
            (d(2028, 2, 1), d(2028, 2, 29))
        );
        assert_eq!(
            visible_range(View::Month, d(2026, 12, 31)),
            (d(2026, 12, 1), d(2026, 12, 31))
        );
        assert_eq!(
            visible_range(View::Year, d(2026, 6, 1)),
            (d(2026, 1, 1), d(2026, 12, 31))
        );
        assert_eq!(
            visible_range(View::ThreeDay, d(2026, 12, 30)),
            (d(2026, 12, 30), d(2027, 1, 1))
        );
    }

    #[test]
    fn render_groups_by_day() {
        let list: ReleaseList = serde_json::from_value(serde_json::json!({
            "start": "2026-12-13", "end": "2026-12-19", "count": 2, "truncated": false,
            "releases": [
                {"kind": "comic", "title": "Spider-Man Demo Comic #8", "release_date": "2026-12-16",
                 "status": "released", "is_variant": false, "price_cents": 499,
                 "runtime_minutes": null, "director": null, "characters": [{"alias": "Spider-Man"}]},
                {"kind": "movie", "title": "Avengers: Doomsday", "release_date": "2026-12-18",
                 "status": "announced", "is_variant": false, "price_cents": null,
                 "runtime_minutes": null, "director": null, "characters": []}
            ]
        }))
        .unwrap();
        let text = render_list(&list);
        assert!(text.contains("2026-12-16 (Wed)"));
        assert!(text.contains("[COMIC] Spider-Man Demo Comic #8 — $4.99 · Spider-Man"));
        assert!(text.contains("[MOVIE] Avengers: Doomsday — date may change"));
    }
}
