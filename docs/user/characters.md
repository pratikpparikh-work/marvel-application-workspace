# Characters Guide

This guide covers browsing, searching, filtering, and managing characters.

## Browsing Characters

### Accessing the Characters Page

1. Click **Characters** in the header navigation
2. Or press `g` then `c`, or pick *Characters* in the command palette (⌘K)

The characters page displays all characters in a responsive grid layout.

### Character Card

Each character is displayed as a portrait card with:
- **Portrait** — the SuperheroAPI image, or the character's initials on a coloured card when there is none
- **Alias** (e.g., "Spider-Man") and **Real Name**
- **Alignment Badge** — Hero, Villain or Anti-hero
- **♥** — add/remove from favorites
- **+** — add to a roster

![Character gallery](images/1-gallery-dark.jpg)

### Loading State

While data is loading, skeleton placeholders are displayed in the same grid layout.

### Empty State

If no characters match your filters, an empty state message is displayed.

## Searching and Filtering

In the UI, the gallery has a **Filter by name** box and **All / Heroes / Villains / Anti-heroes** buttons. For search across characters, teams and rosters, use the command palette (⌘K); see the [App Tour](app-tour.md#command-palette-search-everything).

The API's `GET /characters` supports these query parameters:

| Filter | Description |
|--------|-------------|
| **Search** | Search by alias or real name (partial match) |
| **Team** | Filter by team affiliation |
| **Power** | Filter by associated power |
| **Alignment** | Filter by alignment (Hero, Villain, Anti-Hero) |
| **Media Type** | Filter by appearance media type (Comic, Film, TV, Game) |

### Pagination

Characters are paginated with:
- **Default page size**: 20 items
- **Maximum page size**: 100 items
- Navigate between pages using pagination controls

## Viewing Character Details

### Accessing Details

1. Click on any character card
2. The character detail page opens with full information

### Detail View

The character detail page shows:
- **Alias** and **Real Name**
- **Alignment** and **Status** badges
- **Description** (if available)
- **Affiliation** (team name, if assigned)
- **Appearances count**
- **Powers** list and, for synced characters, **Power Stats** bars
- **Favorite** and **+ Add to roster** buttons
- **Your rosters** that include the character
- **Edit** button — opens the character form
- **Delete** button — deletes with a 5-second undo (no confirmation dialog)

### Loading State

While loading, skeleton placeholders are displayed.

### Error State

If the character cannot be loaded, an error message is displayed.

## Editing Characters

### Accessing the Edit Form

1. Navigate to the character detail page
2. Click the **Edit** button
3. The edit modal opens with the Character Form

### Character Form Fields

| Field | Description |
|-------|-------------|
| **Alias** | Character alias (e.g., "Spider-Man") — required |
| **Real Name** | Legal/real name — required |
| **Description** | Character biography — optional |
| **Alignment** | Hero, Villain, or Anti-Hero |
| **Status** | Active, Retired, or Deceased |
| **Affiliation** | Team to associate with — optional |
| **Powers** | Select one or more powers (checkboxes) |

### Saving Changes

1. Fill in the form fields
2. Click **Update** to save changes
3. Or click **Cancel** to discard changes

### Validation

- Alias and Real Name are required
- Alias and Real Name must not exceed 100 characters
- Alignment must be one of: hero, villain, anti_hero
- Status must be one of: active, retired, deceased

## Deleting Characters

### Steps

1. Navigate to the character detail page
2. Click the **Delete** button
3. The character disappears and a toast says *Deleted …* with **UNDO**
4. Click **UNDO** within 5 seconds to keep the character. The delete request is only sent to the API after the 5 seconds pass.

### Consequences

- Deleting a character also deletes all associated:
  - Appearances (cascade delete)
  - Character-power associations (cascade delete)
- The character's favorites entries are removed
- The character is removed from all rosters

## Managing Favorites from Characters

- Click ♥ on any character card, or **Favorite** on the detail page
- Removing a favorite shows an undo toast
- If the operation fails, an error toast appears with details

## Syncing Characters from SuperheroAPI

Administrators can sync character data from the [SuperheroAPI](https://superheroapi.com/) external service.

### Prerequisites

- SuperheroAPI access token configured in the server environment (`MARVEL_EXTERNAL__SUPERHERO_API_TOKEN`)

### Sync a Single Character

Use the API endpoint:

```bash
curl -X GET http://localhost:8080/api/v1/sync/id/{superhero_api_id} \
  -H "Authorization: Bearer $TOKEN"
```

This fetches a character by their SuperheroAPI ID and creates it in the local database with:
- Alias and real name from the API
- Alignment mapped (good→Hero, bad→Villain, neutral→Anti-Hero)
- Powerstats mapped to Power entities (Strength, Speed, Durability, Intelligence, Combat, Power)
- Publisher stored as an Appearance entry
- Appearance/biography details stored in the character description

### Search and Sync

```bash
curl -X GET "http://localhost:8080/api/v1/sync/search?q=spider" \
  -H "Authorization: Bearer $TOKEN"
```

This searches SuperheroAPI for characters matching the query and syncs all results.
