# ADR-0010: Release Calendar Data Sources

## Status

Accepted (2026-12-15). Phase 0 spike of the [release calendar plan](../planning/release-calendar.md).

## Context

The release calendar shows Marvel **movie** and **comic** releases by day, week, month and year. It needs, for each release, a title and a calendar date, plus details (poster or cover, runtime or issue number, creators) and the characters that appear in it, so a release can be tagged when a character is synced.

Candidate sources were checked on 2026-12-15 from the development machine:

| Source | What was checked | Result |
|---|---|---|
| OMDb (`www.omdbapi.com`) | `?i=` lookups for Iron Man (`tt0371746`), The Avengers (`tt0848228`), Avengers: Endgame (`tt4154796`), Guardians of the Galaxy Vol. 2 (`tt3896198`) and The Fantastic Four: First Steps (`tt10676052`); a bad key | All five return `Released` (`02 May 2008` style), `Runtime`, `Rated`, `Director`, `Genre`, `imdbRating` and `Poster`. A bad key returns `{"Response":"False","Error":"Invalid API key!"}` with HTTP 401. There is no date-range query |
| OMDb title lookup | `?t=<title>&y=<year>&type=movie` for 40 Marvel Studios films, 2008 to 2027 | Every title resolved to one IMDb ID. Upcoming films (Avengers: Doomsday 18 Dec 2026, Avengers: Secret Wars 17 Dec 2027) already have dates |
| Metron (`metron.cloud/api/`) | Anonymous `GET /api/issue/` | HTTP 401. The API is up but needs a registered account (HTTP Basic). No account is configured for this project |
| Marvel developer API (`gateway.marvel.com/v1/public/comics`) | Anonymous `GET` | HTTP 500 `{"message": "Internal server error"}`. Not usable; key issuance has been unreliable for some time |
| marvel.com calendar pages | Not tried | Scraping is ruled out by the terms of use and fragile markup |

## Decision

1. **Movies** come from a curated list, `data/releases/movies.toml`: one entry per Marvel Studios film with its IMDb ID, title, status (`released` / `announced`), an optional `release_date_override`, and the SuperheroAPI ids and aliases of its main characters. Every IMDb ID in the file was verified against OMDb on 2026-12-15. Migration 13 seeds these rows so the calendar works offline and without a key.
2. **Enrichment** uses OMDb by IMDb ID (`?i=`), on the server only. The key is read from `MARVEL_EXTERNAL__OMDB_API_KEY` and is never committed.
3. **Comics** ship with **`FileComicSource` only** in v1: JSON files in `data/releases/comics/` (`comic_source = "file"`). It is offline, deterministic for tests, and needs no third-party terms.
4. **Metron** and the **Marvel developer API** adapters are **not built** in this round. Metron needs an account the project does not have yet; the Marvel API is returning 500. The `ComicReleaseSource` trait keeps the slot open, and `comic_source = "metron"` or `"marvel"` is rejected with a clear startup warning and falls back to `file`.
5. **No scraping** of marvel.com.

## Consequences

- The movie list is only as complete as `movies.toml`. A quarterly "update movies.toml" task goes on the roadmap; `marvel-cli releases discover --year N` prints OMDb candidates to help.
- Comic data needs a person (or an export job) to drop JSON files in `data/releases/comics/`. The calendar's comic tab shows only what has been imported.
- Revisit Metron when an account exists: the adapter needs `MARVEL_EXTERNAL__METRON_USERNAME` / `__METRON_PASSWORD` and maps `store_date` and `foc_date` onto the existing `releases` columns. No schema change is expected.
- OMDb's free tier (1,000 requests a day) is protected by de-duplication (one call per film, however many characters share it), a daily budget and a once-a-day `enriched_at` check.

## Implementation notes (where the build differs from the plan)

- **Run lock is a table row, not an advisory lock.** Laravel-Rust hands out pooled connections per query, so a session-level `pg_advisory_lock` could be released on a different connection than it was taken on. `release_sync_runs` has a unique partial index on `(kind) WHERE status = 'running'`; `INSERT … ON CONFLICT DO NOTHING` takes the lock, finishing the run releases it, and a run still `running` after 2 hours is marked `abandoned` by the next sync. The run table doubles as the sync history behind `GET /sync/releases/status`.
- **Appearance backfill** matches `appearances.title` to `releases.title` (trimmed, case-insensitive) and maps `media_type` `film` → movie and `comic` → comic. It only adds tags; it never creates releases.
- **One stylesheet.** The calendar styles live in `assets/css/main.css` (the only stylesheet the app ships) instead of a separate `calendar.css`.
- **Calendar URL parameters are strings.** `/calendar?view=&date=&start=&end=&tab=&variants=&character=` parses every value as a string and corrects bad values with a `replace` navigation, because a typed `bool` that fails to parse would make the route not match at all. Unused parameters can show as empty (`&start=&end=`).
- **Per-character comic lookup** uses the same file source; the trait's default `fetch_for_character` filters the window by character refs.

