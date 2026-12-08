# Powers Guide

This guide covers browsing and managing powers.

## Browsing Powers

### Accessing the Powers Page

1. Click **Powers** in the header navigation
2. Or click **Browse Powers** from the HomePage

The powers page displays all powers in a responsive grid layout.

### Power Card

Each power is displayed as a card with:
- **Power Name** (e.g., "Super Strength") — large text
- **Category Badge** — colored badge showing the power category:
  - Physical
  - Energy
  - Mental
  - Cosmic
  - Tech
- **Description** (if available) — smaller, muted text
- **Characters Count** — number of characters who have this power

### Loading State

While data is loading, skeleton placeholders are displayed.

### Empty State

If no powers exist, an empty state message is displayed.

## Filtering Powers

Powers can be filtered by category:

| Category | Description |
|----------|-------------|
| **Physical** | Physical abilities (strength, speed, durability) |
| **Energy** | Energy manipulation (blasts, projection) |
| **Mental** | Mental abilities (telepathy, telekinesis) |
| **Cosmic** | Cosmic-level powers |
| **Tech** | Technology-based abilities |

## Viewing Power Details

> **Note**: The current UI displays power information within character cards and the character detail page. Full power detail pages are planned for future releases.

### Power Information

Powers are shown on character detail pages:
- **Power Name**: Displayed in the character's powers list
- **Power Category**: Shown alongside the power name
- **Description**: Shown when viewing character details

## Creating Powers

Power creation is managed through the API. See the [API Reference](../developer/api.md) for the `POST /powers` endpoint.

### Request Fields

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `name` | string | Yes | Power name (max 100 characters) |
| `description` | string | No | Power description |
| `category` | string | Yes | One of: `physical`, `energy`, `mental`, `cosmic`, `tech` |

## Editing Powers

Power editing is managed through the API. See the [API Reference](../developer/api.md) for the `PUT /powers/{id}` endpoint.

## Deleting Powers

Power deletion is managed through the API. See the [API Reference](../developer/api.md) for the `DELETE /powers/{id}` endpoint.

### Consequences

- Deleting a power removes it from all characters that had it (cascade delete on `character_powers` table)
- Characters that had the power will no longer show it in their powers list
