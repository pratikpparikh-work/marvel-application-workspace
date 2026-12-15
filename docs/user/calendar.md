# Release Calendar

The **Releases** page shows Marvel comic and movie releases by day, week, month or year, and which of your characters appear in each one.

Open it from **Releases** in the header, the sidebar, the command palette ("Release calendar"), or press `g` then `l`.

![Release calendar, week of Dec 13–19 2026](images/9-calendar-week.jpg)

## Views

| View | Key | What it shows |
|------|-----|---------------|
| Day | `1` | One day as a column, with variant covers if you turn them on |
| 3 Days | `2` | Three days side by side |
| Work Week | `3` | Monday to Friday |
| Week | `4` | Sunday to Saturday (the default) |
| Month | `5` | A month grid. Each day shows up to three releases; **+N more** opens the rest |
| Year | `6` | A heat map of the whole year. Darker days have more releases; a ring marks a movie. Click a day to open its month |

Use the arrows in the toolbar (or ← →) to move one view back or forward, and **Today** (or `t`) to come back.

![Month view with the "+N more" list open](images/10-calendar-month.jpg)

![Year view](images/11-calendar-year.jpg)

## Comics and Movies

The **Comics** and **Movies** tabs switch what the calendar shows. On the Comics tab, **Variants** (or `v`) adds variant covers, which are hidden by default.

Movies come from a curated list of Marvel Studios films. Announced films carry an **Announced** badge and a note that the date may change. If a sync finds that a film's date moved, its details show **Moved from** with the old date.

## Release details

Click any release to see its cover or poster, date, issue or runtime, price, creators or director, the characters in it, and for movies a link to IMDb.

![Movie details](images/12-calendar-detail.jpg)

## Characters

Each character's page has a **Releases** tab listing the films and comics they appear in, split into upcoming and released. **Open in calendar** shows the year view filtered to that character; clear the **Character** chip to see everything again.

Releases are linked to characters when an admin syncs a character (`marvel-cli sync`), imports comics, or syncs movies.

## Phones

Under 640 px wide the week and month views turn into a list grouped by day.

## The page is a link

The address bar keeps the view, date, tab, variants and character, for example `/calendar?view=month&date=2026-12-18&tab=movie`. Share it or bookmark it. A bad value in the link is corrected to the default.

## Where the data comes from

The calendar only reads the app's own database, so it works even when the outside services are down. An admin refreshes the data:

```bash
marvel-cli releases sync-movies     # films from data/releases/movies.toml, details from OMDb
marvel-cli releases sync-comics     # comics from data/releases/comics/*.json
marvel-cli releases status          # when each last ran, OMDb calls used today
```

See the [CLI guide](cli.md#releases) and [configuration](../operator/configuration.md#release-calendar).

## See Also

- [App Tour](app-tour.md)
- [Characters](characters.md)
- [CLI](cli.md)
