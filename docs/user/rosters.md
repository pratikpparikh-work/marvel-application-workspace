# Rosters Guide

This guide covers creating and managing custom rosters.

## What Are Rosters?

Rosters are custom collections of characters that you create. Think of them as custom teams or character lists for organizing your favorite characters.

## Viewing Your Rosters

### Accessing the Rosters Page

1. Click **Rosters** in the header navigation
2. The rosters page displays all your custom rosters

### Rosters List

Each roster is displayed as a card with:
- **Roster Name**
- **Character Count** — number of characters in the roster

### Loading State

While data is loading, skeleton placeholders are displayed.

### Empty State

If you haven't created any rosters yet:
- An empty state message is displayed: "No Rosters Found"
- The message reads: "You haven't created any rosters yet."

## Viewing Roster Details

### Accessing Roster Details

1. Click on a roster card from the rosters list
2. The roster detail page opens with full information

### Detail View

The roster detail page shows:
- **Roster Name**
- **Created Date**
- **Character List** — all characters in the roster
- **Add Character** button — opens a modal to add characters

### Loading State

While loading, skeleton placeholders are displayed.

### Error State

If the roster cannot be loaded, an error message is displayed.

## Creating Rosters

Roster creation is managed through the API. See the [API Reference](../developer/api.md) for the `POST /rosters` endpoint.

### Request Fields

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `name` | string | Yes | Roster name (max 100 characters) |

## Adding Characters to Rosters

### Steps

1. Navigate to the roster detail page
2. Click the **Add Character** button
3. An "Add Character to Roster" modal opens
4. The modal shows all characters not already in the roster
5. Check the checkbox next to each character you want to add
6. The character is added immediately upon checking

### Loading State

While loading the character list, skeleton placeholders are displayed.

### Error Handling

If adding a character fails:
- An error toast notification appears with details
- The character is not added to the roster

## Removing Characters from Rosters

### Steps

1. Navigate to the roster detail page
2. Find the character you want to remove in the character list
3. Click the **Remove** button next to the character

### Error Handling

If removing a character fails:
- An error toast notification appears with details
- The character remains in the roster

## Editing Rosters

Roster editing is managed through the API. See the [API Reference](../developer/api.md) for the `PUT /rosters/{id}` endpoint.

## Deleting Rosters

### Steps

1. Navigate to the roster detail page
2. Use the API to delete the roster: `DELETE /rosters/{id}`

### Consequences

- Deleting a roster also removes all roster-character associations (cascade delete)
- Characters are not deleted, only their association with the roster

## Notes

- Rosters are user-specific — each user has their own rosters
- You must be logged in to manage rosters
- A character can be in multiple rosters
- A character cannot be added to the same roster twice
