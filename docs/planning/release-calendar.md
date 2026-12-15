# Plan: Marvel Release Calendar (movies + comics)

Status: **Proposed**, not implemented
Date: 2026-12-15
Branch: `feature/release-calendar` (see section 0)

## 0. Branch and workflow

All work happens on a new feature branch, **`feature/release-calendar`**. It follows the `feature/<description>` convention in `AGENTS.md`.

**Base:** branch from the tip of `feature/transform-salvo-to-laravel-rust`, not `main`. As of 2026-12-15 that branch is 4 commits ahead of `main` (the dx/CSS and migrate-on-start fixes and the docs rewrite), and the calendar builds on them. If that branch is merged to `main` first, branch from `main` instead.

```bash
git fetch origin
git switch feature/transform-salvo-to-laravel-rust && git pull
git switch -c feature/release-calendar
git add docs/planning/release-calendar.md
git commit -m "docs: add release calendar plan"
git push -u origin feature/release-calendar
```

**Per phase:**

- Each phase in section 10 gets a short-lived branch off `feature/release-calendar`, named `feature/release-calendar-p<N>-<topic>` (e.g. `feature/release-calendar-p1-backend`). Use a hyphen, not a slash: Git can't have both `feature/release-calendar` and `feature/release-calendar/…`.
- Each phase branch is one PR into `feature/release-calendar`, with conventional commits (`feat:`, `test:`, `docs:`) and `just fmt-check`, `just clippy` and `just test` passing.
- When all phases are merged, one final PR takes `feature/release-calendar` into `main`.
- Keep `feature/release-calendar` up to date by merging `main` into it, not rebasing, since the branch is shared and pushed.
- `releases.enabled` (section 12.5) lets partly finished work sit on `main` turned off, if an earlier merge is ever wanted.

## 1. Goal

Add a release calendar to the Dioxus app (web and desktop, pure Rust, no JavaScript calendar library) that shows Marvel **movie** and **comic** releases in six views:

| View | Range shown | Notes |
|------|-------------|-------|
| Day | 1 day | Large cards with cover/poster, full details |
| 3 Days | anchor date + 2 days | Three columns |
| Work Week | Mon to Fri containing the anchor | Five columns |
| Week | Sun to Sat containing the anchor | Seven columns (same week shape as marvel.com, e.g. 2026-12-13 to 2026-12-19) |
| Month | 6 x 7 grid around the month | Chips per release, "+N more" overflow |
| Year | 12 mini months | Count per day as a heat dot, click a day or month to drill in |

The UX follows marvel.com's comics calendar (`/comics/calendar?dateStart=…&dateEnd=…&tab=comic&variants=false`):

- **Tabs**: Comics | Movies | All
- **Date range**: start and end pickers, plus Today and previous/next buttons
- **Variants toggle**: hide or show variant covers (comics only)
- The URL carries the state, so links can be shared and the back button works.

## 2. Where it fits in the current architecture

The feature follows the rules in `AGENTS.md` (core → domain → application → infrastructure → api, with traits defined in application and implemented in infrastructure).

| Layer / crate | What gets added |
|---|---|
| `marvel-domain` | `Release` entity, `ReleaseKind` enum (`Comic`, `Movie`), `ComicDetails` and `MovieDetails` value objects |
| `marvel-application` | `ReleaseRepository` trait, `MovieMetadataClient` trait, `ComicReleaseSource` trait, `ReleaseService` (queries), `ReleaseSyncService` (import and enrich), DTOs, range validation |
| `marvel-infrastructure` | `PostgresReleaseRepository`, `OmdbClient`, comic source adapters, new config fields |
| `migrations/` | `…000012_create_releases_table.rs`, `…000013_seed_releases.rs` |
| `marvel-api` | `release_handler.rs`, `GET /releases`, `GET /releases/{id}`, sync routes, wiring in `state.rs` |
| `marvel-cli` | `releases sync-movies` and `releases import-comics` subcommands |
| `marvel-app` | `/calendar` route, calendar components, `use_releases` hook, sidebar link, palette and shortcuts, `calendar.css` |
| `installer/docker` | OMDb key passed from `.env`, optional comic data volume |
| `docs/` | API contract, data model, configuration, user guide, ADR 0010, build prompt, roadmap |

Releases are a shared catalog: **one row per movie or comic**, linked to any number of characters through `release_characters`. Releases are fetched **per character** whenever a character is synced (section 3.3), and a release that already exists is only tagged with the new character, never duplicated. The existing `appearances` table (one row per character and title, so a team-up film is stored once per character) stays for now. Phase 4 backfills it into `releases` and `release_characters`, and `/characters/{id}/appearances` then reads from the new tables.

## 3. Data sources

### 3.1 Movies: curated IMDb ID list, enriched through OMDb

OMDb looks up one title by IMDb ID (`?i=tt…`) or by title (`?t=`), and searches by keyword (`?s=`, optionally `y=` and `type=movie`). It **has no release-date range query**, and search results carry no release date. So the calendar cannot ask OMDb "what comes out this week". The plan:

1. **Curated list** in the repo: `data/releases/movies.toml`. One entry per Marvel film: `imdb_id`, `title`, `characters` (SuperheroAPI ids and aliases, e.g. `["346", "Iron Man"]`), and an optional `release_date_override` and `status` (`released`, `announced`). The `characters` list is what makes per-character sync possible, because OMDb only lists actors, never the characters they play. Upcoming films often show `"Released": "N/A"` in OMDb, so the override is the source of truth until OMDb has a date.
2. **Seed migration** inserts these rows (id, title, date) so the calendar works offline and in CI without a key.
3. **Enrichment** (`ReleaseSyncService::enrich_movies`) calls OMDb by IMDb ID and fills poster, plot, runtime, rating, director, genre, and the `Released` date. It only overwrites the date when OMDb returns a real date and there is no override.
4. **Discovery helper** (optional, admin only): `marvel-cli releases discover --year 2027` runs `?s=marvel&type=movie&y=2027` and prints candidates for a person to add to the TOML. Nothing is added automatically, because keyword search returns non-Marvel titles.

### 3.3 Per-character sync and de-duplication

When `marvel-cli sync`, `search` or `sync-all` syncs a character, `SyncService::sync_character` saves the character as today, then calls `ReleaseSyncService::sync_for_character(character)`:

1. **Find the character's releases.**
   - Movies: curated entries whose `characters` list contains the character's `external_id` or alias. As a fallback, an OMDb title search on the alias (`?s=Spider-Man&type=movie`) is logged as *candidates* for review only. A title search misses team-ups such as *Avengers* and catches unrelated titles, so it is never trusted on its own.
   - Comics: the comic source's character filter (Metron issues by character, the Marvel API `/characters/{id}/comics`, or the `characters` field in the import file).
2. **Upsert each release on its natural key.** Movies are unique on `imdb_id`. Comics are unique on `(source, external_id)`, which is the issue or variant id. If the row exists it is reused as is, with no second OMDb call while `enriched_at` is fresh. If it is new it is inserted and enriched once.
3. **Tag the character.** `INSERT INTO release_characters (release_id, character_id) … ON CONFLICT DO NOTHING`. So when Iron Man and then Captain America are synced, *Avengers: Endgame* is one release with two tags.

Network calls (OMDb, comic source) happen **first, outside any database transaction**. The upserts and tags for that character are then written in one short transaction, so a failed call never leaves a half-tagged release and no transaction is held open while waiting on HTTP.

Per-character comic fetches are limited to the calendar window (default 8 weeks back, 26 weeks ahead, set by `--since` / `--until`). A major character such as Spider-Man has thousands of back issues, and pulling them all would take hours and fill the calendar with decades of data. The character sync still succeeds if release lookup fails. The failure is reported in the summary and logged.

De-duplication also saves OMDb quota: in a `sync-all` of 50 characters, a shared film is fetched once, not once per character.

A full `marvel-cli releases sync-all` (section 8) is still needed for the calendar's own range: comics and films with no synced character yet should still show on the calendar. Those rows get tagged later, when a matching character is synced.

OMDb parsing rules for `OmdbClient`:

- `Response: "False"` → map `Error` ("Movie not found!", "Invalid API key!", "Request limit reached!") to `AppError::not_found` or `AppError::external`.
- `"N/A"` → `None` for every optional field.
- `Released` uses the format `05 May 2017` → `NaiveDate::parse_from_str(s, "%d %b %Y")`.
- `Runtime` `"136 min"` → minutes as `i32`.
- The free tier allows 1,000 requests a day. Enrichment runs at most once a day per title (`enriched_at` column) and sleeps between calls.
- Verified 2026-12-15: `?i=tt3896198` returns Guardians of the Galaxy Vol. 2, released 05 May 2017, with poster and ratings.

TV series (Disney+) can come later with `type=series` and `MediaType::Tv`. They are out of scope for v1.

### 3.2 Comics: pluggable source, file import first

Comic release data needs title, issue number, on-sale date (FOC and in-store), creators, price, cover, and whether it is a variant. A `ComicReleaseSource` trait keeps the source swappable:

```rust
#[async_trait]
pub trait ComicReleaseSource: Send + Sync {
    async fn fetch_range(&self, start: NaiveDate, end: NaiveDate, include_variants: bool)
        -> AppResult<Vec<ComicReleaseRecord>>;
    fn name(&self) -> &'static str;
}
```

Adapters, in order of delivery:

1. **`FileComicSource` (v1, default)**: reads `data/releases/comics/*.json` (or a CSV) that a person maintains or exports. It works offline, is deterministic for tests, and needs no third-party terms.
2. **`MetronComicSource` (v1.1, optional)**: Metron (metron.cloud) is a community comic database with a REST API, filtering issues by publisher and store date, and needs a free account. Config: `MARVEL_EXTERNAL__METRON_USERNAME` / `__METRON_PASSWORD`.
3. **`MarvelApiComicSource` (optional)**: the Marvel developer API (`/v1/public/comics` with `dateRange`, `noVariants`, `formatType=comic`) maps one-to-one onto the marvel.com calendar filters. Its availability and key issuance have been unreliable, so it is behind config and checked in Phase 0 before any work.

Scraping marvel.com is **not** in the plan (terms of use and fragile markup).

`comic_source = "file" | "metron" | "marvel"` in config picks the adapter. Sync imports a date window (default: 8 weeks back, 26 weeks ahead) and upserts on `(source, external_id)`.

## 4. Data model

Migration `migrations/20240101000012_create_releases_table.rs` (forward-only, same style as the existing ones):

```sql
CREATE TABLE releases (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    kind            TEXT NOT NULL CHECK (kind IN ('comic', 'movie')),
    title           TEXT NOT NULL,
    release_date    DATE NOT NULL,
    source          TEXT NOT NULL,             -- 'seed', 'omdb', 'file', 'metron', 'marvel'
    external_id     TEXT NOT NULL,             -- imdb id or comic source id
    image_url       TEXT,
    description     TEXT,
    -- comic fields
    series          TEXT,
    issue_number    TEXT,
    is_variant      BOOLEAN NOT NULL DEFAULT false,
    creators        TEXT[] NOT NULL DEFAULT '{}',
    price_cents     INTEGER,
    foc_date        DATE,
    -- movie fields
    runtime_minutes INTEGER,
    rated           TEXT,
    director        TEXT,
    genres          TEXT[] NOT NULL DEFAULT '{}',
    imdb_rating     NUMERIC(3,1),
    status          TEXT NOT NULL DEFAULT 'released' CHECK (status IN ('released', 'announced', 'cancelled')),
    sync_state      TEXT NOT NULL DEFAULT 'ok' CHECK (sync_state IN ('ok', 'pending', 'needs_review', 'stale')),
    last_seen_at    TIMESTAMPTZ,
    enriched_at     TIMESTAMPTZ,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    imdb_id         TEXT UNIQUE,              -- movies only; natural de-dup key
    UNIQUE (source, external_id)
);

CREATE TABLE release_characters (
    release_id   UUID NOT NULL REFERENCES releases(id) ON DELETE CASCADE,
    character_id UUID NOT NULL REFERENCES characters(id) ON DELETE CASCADE,
    PRIMARY KEY (release_id, character_id)
);
CREATE INDEX idx_release_characters_character ON release_characters(character_id);
CREATE INDEX idx_releases_date ON releases(release_date);
CREATE INDEX idx_releases_kind_date ON releases(kind, release_date) WHERE NOT is_variant;
```


All dates are calendar dates (`NaiveDate`), not timestamps, so time zones never shift a release to another day.

## 5. API

All under `/api/v1`, protected by the existing `auth_middleware` like the other catalog routes.

| Method | Path | Purpose |
|---|---|---|
| GET | `/releases?start=2026-12-13&end=2026-12-19&kind=comic\|movie\|all&variants=false&q=&character_id=` | Releases in a closed date range, ordered by date then title. `start <= end`, range at most 366 days (enough for Year view). Defaults: `kind=all`, `variants=false` |
| GET | `/releases/summary?start=…&end=…&kind=…&variants=…` | Counts per day, used by Year view so it does not download a year of rows |
| GET | `/releases/{id}` | One release with details and its tagged characters |
| GET | `/characters/{id}/releases?start=&end=` | A character's releases (past and upcoming) |
| POST | `/sync/releases/movies` | Enrich curated movies via OMDb (admin) |
| POST | `/sync/releases/comics?start=…&end=…` | Import comics from the configured source (admin) |

Errors use the existing structured error format (`VALIDATION_ERROR` for a bad range). Responses are cached in the Moka cache keyed by the query string for 5 minutes. This is also the first real use of the cache, which the roadmap marks as unused.

## 6. Configuration and secrets

The OMDb key **never goes in source or committed config**.

- `ExternalApiConfig` gains `omdb_api_key: String` (default empty), `omdb_base_url` (default `https://www.omdbapi.com/`), and `comic_source`.
- Env vars: `MARVEL_EXTERNAL__OMDB_API_KEY`, `MARVEL_EXTERNAL__COMIC_SOURCE`.
- `.env.example` and `config/default.toml` get **empty placeholders** only. The real key goes in the developer's untracked `.env`.
- `docker-compose.yml` passes it through: `MARVEL_EXTERNAL__OMDB_API_KEY: ${OMDB_API_KEY:-}` (read from `installer/docker/.env`, which is git-ignored). It is not written into the file. The SuperheroAPI token already committed there should move to the same pattern at the same time.
- With no key, the API still starts. Enrichment is skipped with a `warn!` log, and the calendar shows seeded data without posters.
- `OmdbClient` must strip the key from error messages and logs (use `reqwest::Error::without_url`, as `SuperheroApiClientImpl` already does).

The key was pasted in chat, so treat it as shared. A fresh key from omdbapi.com before any deployment is worth the minute it takes.

## 7. Frontend (Dioxus, pure Rust)

### Route and state

```rust
#[route("/calendar?:view&:date&:start&:end&:tab&:variants")]
CalendarPage { view: String, date: String, start: String, end: String, tab: String, variants: bool },
```

- `view`: `day | 3day | workweek | week | month | year` (default `week`)
- `date`: anchor date (default today). `start`/`end` set an explicit range like marvel.com and override `view` math until the user picks a view again.
- `tab`: `comic | movie | all` (default `comic`, as on marvel.com)
- `variants`: default `false`

Changing a control pushes a new route, so the URL always matches the screen.

### Date math (pure, unit tested)

`crates/marvel-app/src/calendar/range.rs`, using `chrono` (add it to `marvel-app`, it already builds for wasm):

```rust
pub enum CalendarView { Day, ThreeDay, WorkWeek, Week, Month, Year }
pub fn visible_range(view: CalendarView, anchor: NaiveDate, week_start: Weekday) -> (NaiveDate, NaiveDate);
pub fn step(view: CalendarView, anchor: NaiveDate, dir: i32) -> NaiveDate;   // prev / next
pub fn month_grid(year: i32, month: u32, week_start: Weekday) -> [[NaiveDate; 7]; 6];
```

Week starts on Sunday by default (matches marvel.com). Work week is always Monday to Friday. A setting in `ui_store` can switch the week start to Monday later.

### Components (`crates/marvel-app/src/components/calendar/`)

| File | Role |
|---|---|
| `page.rs` | Reads route params, calls `use_releases`, lays out toolbar and the active view |
| `toolbar.rs` | Today, prev/next, range label ("Dec 13 – 19, 2026"), start/end `input[type=date]`, view switcher (segmented buttons) |
| `filters.rs` | Comics / Movies / All tabs (reuses `common/tab_bar.rs`), Variants toggle (hidden on Movies) |
| `columns_view.rs` | Shared by Day, 3 Days, Work Week and Week: one column per day, a header with weekday and date, and release cards stacked. Releases are all-day items, so no hourly time grid |
| `month_view.rs` | 6 x 7 grid, up to 3 chips per day, "+N more" opens a day popover (reuses `common/modal.rs`) |
| `year_view.rs` | 12 mini months from `/releases/summary`, intensity dot per day, click drills into Month or Day |
| `release_card.rs` | Cover or poster, title, issue #, creators or director, price or runtime, a Comic / Movie badge, a variant badge |
| `release_detail.rs` | Modal with full details and an IMDb link for movies |
| `agenda_list.rs` | Under 640px wide, every view except Year renders as a grouped list (the app already has a mobile layout) |

Also:

- `hooks/use_releases.rs`: fetches the visible range, keeps an in-memory cache keyed by `(start, end, kind, variants)`, and prefetches the next range so prev/next feels instant.
- `api/` client: `list_releases`, `release_summary`, `get_release`, plus types.
- Sidebar entry **Releases**, command palette entries ("Go to calendar", "Calendar: month view", "Jump to today"), and shortcuts in `layout/shortcuts.rs`: `t` today, `←/→` prev/next, `1`–`6` views, `v` variants toggle.
- `assets/css/components/calendar.css`, using existing tokens so light and dark themes work. Comic and movie colours come from new tokens in `tokens/colors.css`.
- Accessibility: grid uses `role="grid"` with `aria-label` per day, cards are buttons, focus is kept on view change.
- Skeleton loaders reuse `common/skeleton.rs`. Empty ranges use `common/empty_state.rs` ("No releases this week").

## 8. CLI

Yes, the CLI needs release support. It is the only way to trigger sync today, because the API has no background workers or scheduler. Like the existing `sync` / `search` / `sync-all` commands, the new commands call the API with the stored login token. They never touch the database or OMDb directly, so the OMDb key stays on the server.

`marvel-cli` gains a `releases` subcommand group (`Commands::Releases { command: ReleaseCommands }` in `main.rs`, handlers in a new `releases.rs`, client methods in `api_client.rs`):

```
marvel-cli releases sync-movies [--imdb-id tt…] [--force] [--delay-seconds 1]
                                                  # POST /sync/releases/movies; enrich all curated titles, or one
marvel-cli releases sync-comics --start 2026-12-01 --end 2027-03-01
                                                  # POST /sync/releases/comics; import from the configured comic source
marvel-cli releases sync-all [--delay-seconds 1]  # movies, then comics for the default window (8 weeks back, 26 ahead)
marvel-cli releases discover --year 2027          # OMDb search through the API, prints candidates only
marvel-cli releases list --view week --date 2026-12-15 --kind comic [--variants]
                                                  # GET /releases; prints a date-grouped table
```

- The existing `sync`, `search` and `sync-all` commands also fetch and tag each character's releases (section 3.3). They get a `--skip-releases` flag for a fast characters-only sync, and their summary adds releases created, reused and tagged.
- `--delay-seconds` matches `sync-all` and protects the OMDb free-tier limit.
- `--force` re-enriches titles even if `enriched_at` is less than a day old.
- Each sync prints a summary (created, updated, skipped, failed) and exits non-zero if any title failed, so it can run from cron or a systemd timer.
- Phase 2 adds `sync-movies` and `discover`. Phase 4 adds `sync-comics` and `sync-all`. `list` lands with Phase 1.
- Update `docs/user/cli.md` and add `just cli-sync-releases`.

A scheduled server-side job can replace the cron or timer approach later, if the API gets a worker runtime.

## 9. Testing

- **Range math**: every view across month, year and leap-year boundaries (2028-02-29), Sunday vs Monday week start, `step()` round trips.
- **OMDb parser**: JSON fixtures for a full movie, `N/A` fields, `Response: False`, a bad key, and rate-limit errors. No network in unit tests: a `MovieMetadataClient` test double.
- **Comic file source**: fixture files, variant filtering, malformed rows reported, not fatal.
- **Repository**: range query, variant filter, upsert idempotency (in the `marvel_test` DB, transaction rolled back).
- **De-duplication**: syncing two characters that share a film leaves one `releases` row with two `release_characters` tags and makes one OMDb call. Re-syncing the same character adds nothing.
- **API** (`crates/marvel-api/tests/`): range validation (start after end, more than 366 days), kind filter, summary counts.
- **Frontend**: pure functions unit tested. A `just e2e-calendar` script hits `/releases` for each view's range against a running stack.
- `just clippy` and `just fmt-check` clean.

## 10. Delivery phases

| Phase | Scope | Rough size |
|---|---|---|
| 0. Spike | Confirm OMDb fields for 5 titles, check whether Metron and the Marvel API are reachable and usable, pick the v1.1 comic source, write ADR 0010 | 0.5 day |
| 1. Backend core | Domain types, migration 12 (`releases` and `release_characters`), repository, `GET /releases` and `/summary`, config fields, seed migration 13 with curated movies and a small comic sample | 2 days |
| 2. Movies | `OmdbClient`, `ReleaseSyncService::enrich_movies` and `sync_for_character`, hook into `SyncService::sync_character`, `--skip-releases`, sync route, CLI `sync-movies` and `discover`, compose env pass-through | 1.5 days |
| 3. Calendar UI | Route, range math, toolbar, filters, all six views, card and detail modal, hook with prefetch, sidebar, palette, shortcuts, CSS, mobile agenda | 3–4 days |
| 4. Comics and links | `FileComicSource` import and CLI, optional Metron or Marvel adapter with per-character comics, backfill `appearances` into releases, "Releases" tab on character detail, character filter on the calendar | 2.5 days |
| 5. Failsafe hardening | Circuit breaker, daily budget, advisory locks, `release_sync_runs`, `releases status`, kill switch, wiremock tests (section 12). The basic timeouts and no-delete rule ship with Phases 1–2 | 1.5 days |
| 6. Docs | See section 11 | 0.5 day |

Each phase is one PR from its own `feature/release-calendar-p<N>-<topic>` branch into `feature/release-calendar` (section 0).

## 11. Documentation updates

- `docs/architecture/api-contract.md`: the release endpoints
- `docs/architecture/data-model.md`: the `releases` table and the source and enrichment flow
- `docs/operator/configuration.md`: `OMDB_API_KEY`, `COMIC_SOURCE`, the data file paths
- `docs/user/calendar.md` (new) and a screenshot in `docs/user/app-tour.md`
- `docs/architecture-decisions/0010-release-data-sources.md`: why curated IDs plus OMDb, why no scraping
- `docs/build-prompt.md`: a new part for the calendar so a from-scratch rebuild includes it
- `docs/planning/roadmap.md`: a Release calendar row
- `AGENTS.md`: new `just` tasks, if any

## 12. Failure handling (failsafes)

Rule of thumb: **sync can fail, the calendar must not.** The calendar always reads from Postgres, so an outside service being down only means data is stale, never a broken page.

### 12.1 External services (OMDb, comic source)

| Scenario | Behaviour |
|---|---|
| Timeout or network error | 10 s request timeout. Up to 3 retries with exponential backoff and jitter (1 s, 2 s, 4 s) on network errors and 5xx only, never on 4xx |
| Service keeps failing | Circuit breaker: after 5 consecutive failures, skip the remaining calls in this run, mark those items `pending`, and report it in the summary |
| OMDb `Request limit reached!` | Stop OMDb calls for the run at once (no retries), and leave the rest `pending` for the next run. Also a configurable daily budget (`omdb_daily_budget`, default 900) so the limit is never actually hit |
| OMDb `Invalid API key!` | Fail fast once with a clear message ("OMDb key rejected, check MARVEL_EXTERNAL__OMDB_API_KEY"). No retry loop |
| No key configured | Enrichment is skipped with one `warn!`. Seed data still shows |
| Comic source returns an error | That window is reported as failed, and nothing already stored is touched |
| Comic source returns **zero** rows for a window that had rows before | Treated as suspicious: logged as a warning, and nothing is deleted |

### 12.2 Data quality

- **Sync never deletes.** Rows get `last_seen_at`. A release missing from the source for 30 days is flagged `stale` for review, not removed.
- **Unparseable or `N/A` dates** keep the current date or the override. A release is never moved to a guessed date.
- **IMDb ID typos**: if OMDb's title differs a lot from the curated title, the row is flagged `needs_review` and its title isn't overwritten.
- **Date changes** (a film is delayed) are written to `release_date_history`, so the UI can show "moved from 1 May 2027".
- **Cancelled releases** get `status = cancelled` and are hidden by default, not deleted.
- **One comic, two sources** (file import and Metron): a secondary match on `(series, issue_number, is_variant, release_date)` flags it as a likely duplicate instead of inserting a second row.
- **Bad rows in an import file** are skipped and listed with line numbers. The rest of the file still imports.

### 12.3 Concurrency and partial runs

- Two syncs at once (two CLI runs, or cron overlapping a manual run): a Postgres advisory lock per sync type. The second run exits with "sync already running", not an error.
- Upserts use `ON CONFLICT`, so even a race can't create duplicates (backed by the unique constraints).
- **Idempotent and resumable**: re-running after a crash picks up the `pending` items. Each character's writes are one short transaction (section 3.3).
- The CLI exits `0` when everything succeeded, `2` on partial failure and `1` on total failure, so cron and systemd can alert on it.
- A `release_sync_runs` table records each run (start, end, counts, errors). `marvel-cli releases status` and `/health` show the last successful sync, so stale data is visible.

### 12.4 API and frontend

- Bad query parameters (invalid date, `start > end`, range over 366 days) return `400 VALIDATION_ERROR`. The UI falls back to the default view instead of a blank page.
- Invalid or hand-edited calendar URLs are corrected to defaults (this week, comics, no variants).
- If a fetch fails, the UI keeps the last loaded range on screen with a "Couldn't refresh. Retry" banner. It doesn't blank the calendar.
- Broken poster or cover images fall back to a placeholder (`onerror`), since they are hotlinked from outside hosts.
- Very busy days collapse to "+N more". Year view uses `/releases/summary` counts, not full rows.
- Results are cached for 5 minutes, and responses are capped (max 2,000 rows) so a huge range can't overload the API.

### 12.5 Rollout and kill switch

- `releases.enabled` config flag (default `true`). Setting it to `false` hides the sidebar link and makes the `/releases` routes return 404, without a code change or a rollback.
- Migrations are forward-only. The new tables are additive, so turning the feature off never needs a down migration.
- The OMDb key is redacted from every error and log line. A test asserts this.

### 12.6 Tests for the failsafes

A fake HTTP server (`wiremock`) drives timeouts, 5xx, `Request limit reached!`, `Invalid API key!` and malformed JSON. The tests check that retries stop, the circuit breaker trips, `pending` rows remain, nothing is deleted, exit codes are right, and the key never appears in output. An advisory-lock test runs two syncs at once.

## 13. Risks and open questions

1. **Comic data source** is the biggest risk. v1 ships with file import so the feature never depends on a third party. Phase 0 decides the automated source.
2. **OMDb has no date search**, so the movie list is only as complete as the curated TOML. That is acceptable for Marvel films (a few per year). Add a quarterly "update movies.toml" task to the roadmap.
3. **Upcoming dates move.** `release_date_override` plus `status = announced` shows a "Date may change" badge.
4. **OMDb free tier limit** (1,000 a day): enrichment is daily and incremental.
5. **Dioxus 0.8 alpha** query-string routing should be checked in Phase 3. Fallback: parse `use_route()` query manually.
6. **Public or signed-in?** The plan keeps `/releases` behind login like the rest of the catalog. Making it public is a one-line route move if wanted.
