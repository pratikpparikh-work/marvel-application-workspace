# Teams Guide

This guide covers browsing and managing teams.

## Browsing Teams

### Accessing the Teams Page

1. Click **Teams** in the header navigation
2. Or press `g` then `t`, or search for a team with ⌘K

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

Click a team card to open its detail page. It shows the team's name and description and a **Members** grid of every character affiliated with the team (or *No characters are affiliated with this team yet.*).

A character's detail page also shows their team in the **Team** panel.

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
