# Teams Guide

This guide covers browsing and managing teams.

## Browsing Teams

### Accessing the Teams Page

1. Click **Teams** in the header navigation
2. Or click **Browse Teams** from the HomePage

The teams page displays all teams in a responsive grid layout.

### Team Card

Each team is displayed as a card with:
- **Team Name** (e.g., "Avengers") — large text
- **Description** (if available) — smaller, muted text
- **Characters Count** — number of characters affiliated with this team

### Loading State

While data is loading, skeleton placeholders are displayed.

### Empty State

If no teams exist, an empty state message is displayed.

## Viewing Team Details

> **Note**: The current UI displays team information within character cards and the character detail page. Full team detail pages are planned for future releases.

### Team Information

Teams are shown as affiliations on character detail pages:
- **Team Name**: Displayed as the character's affiliation
- **Team Description**: Shown when viewing character details

## Creating Teams

Team creation is managed through the API. See the [API Reference](../developer/api.md) for the `POST /teams` endpoint.

### Request Fields

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `name` | string | Yes | Team name (max 100 characters) |
| `description` | string | No | Team description |

## Editing Teams

Team editing is managed through the API. See the [API Reference](../developer/api.md) for the `PUT /teams/{id}` endpoint.

## Deleting Teams

Team deletion is managed through the API. See the [API Reference](../developer/api.md) for the `DELETE /teams/{id}` endpoint.

### Consequences

- Deleting a team sets the `affiliation_id` to NULL for all characters in that team (ON DELETE SET NULL)
- Characters previously affiliated with the team will show no affiliation
