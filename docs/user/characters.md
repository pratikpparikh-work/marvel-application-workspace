# Characters Guide

This guide covers browsing, searching, filtering, and managing characters.

## Browsing Characters

### Accessing the Characters Page

1. Click **Characters** in the header navigation
2. Or click **Browse Characters** from the HomePage

The characters page displays all characters in a responsive grid layout.

### Character Card

Each character is displayed as a card with:
- **Alias** (e.g., "Spider-Man") — large text
- **Real Name** (e.g., "Peter Parker") — smaller, muted text
- **Alignment Badge** — colored badge showing alignment:
  - Hero (blue badge)
  - Villain (red badge)
  - Anti-Hero (purple badge)
- **Status Badge** — colored badge showing status:
  - Active (green badge)
  - Retired (yellow badge)
  - Deceased (gray badge)
- **Favorite Button** (★) — click to add/remove from favorites

### Loading State

While data is loading, skeleton placeholders are displayed in the same grid layout.

### Empty State

If no characters match your filters, an empty state message is displayed.

## Searching and Filtering

The characters list supports the following filters (via query parameters):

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
- **Powers** list (name and category)
- **Edit** button — opens the character form
- **Delete** button — opens a confirmation modal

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
3. A confirmation modal appears: "Are you sure you want to delete this character?"
4. Click **Delete** to confirm or **Cancel** to abort

### Consequences

- Deleting a character also deletes all associated:
  - Appearances (cascade delete)
  - Character-power associations (cascade delete)
- The character's favorites entries are removed
- The character is removed from all rosters

## Managing Favorites from Characters

- Click the ★ **Favorite** button on any character card to add it to your favorites
- A success toast notification appears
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
