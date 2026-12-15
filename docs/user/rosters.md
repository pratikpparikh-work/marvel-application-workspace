# Rosters Guide

This guide covers creating and managing custom rosters.

## What Are Rosters?

Rosters are your own collections of characters, like custom teams. Each user has their own rosters, a character can be in several rosters, and a character can't be in the same roster twice.

## Viewing Your Rosters

1. Click **Rosters** in the header navigation (or press `g` then `r`)
2. The page lists your rosters with their member counts
3. Click a roster to open it

If you have none yet, the page shows *No rosters yet* with a **Browse characters** button.

## Creating a Roster

Either:

- On the **Rosters** page, type a name in the *Name a new roster* box and press Enter, or
- On any character card or detail page, click **+ / Add to roster** and create a new roster from there. The character is added to it straight away.

## Roster Detail Page

![Roster detail with an undo toast](images/5-roster-undo-toast.jpg)

| Action | How |
|--------|-----|
| Rename | Click the roster name and type a new one |
| Add a character | Type in **Quick add** and pick the character; or use **+ Add to roster** on a character |
| Remove a character | Click **Remove** under the character. A toast offers **UNDO** for 5 seconds |
| Delete the roster | Click **Delete roster**. A toast offers **UNDO** for 5 seconds |

Character cards in a roster keep their ♥ (favorite) and + (add to another roster) buttons.

Deleting a roster removes only the roster and its memberships; the characters stay.

## Rosters in Search

The command palette (⌘K) lists matching rosters under **Rosters**, so you can jump to one by name. A character's detail page shows which of your rosters include them.

## API

Rosters can also be managed through the API: `GET/POST /rosters`, `GET/PUT/DELETE /rosters/{id}`, `POST /rosters/{id}/characters`, `DELETE /rosters/{id}/characters/{character_id}`. See the [API Reference](../developer/api.md#rosters).

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `name` | string | Yes | Roster name (max 100 characters) |

## Notes

- You must be logged in to manage rosters
- If an action fails, an error toast explains why and the change is rolled back in the UI
