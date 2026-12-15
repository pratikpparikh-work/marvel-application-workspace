# Favorites Guide

This guide covers managing your favorite characters.

## What Are Favorites?

Favorites allow you to mark characters as your personal favorites. Favorite characters appear in a dedicated list that you can quickly access from the navigation bar.

## Adding Characters to Favorites

### From the Characters Page

1. Navigate to the **Characters** page
2. On any character card, click **♥**, or click **Favorite** on the character's detail page
3. A success toast notification appears: "Added to favorites!"

### From Character Details

1. Click on a character card to view details
2. The favorite button is available on the character card in the list view

## Viewing Your Favorites

### Accessing the Favorites Page

1. Click **Favorites** in the header navigation
2. The favorites page displays all your favorited characters in a grid layout

### Favorites List

Each favorite is displayed as a character card with:
- Character alias and real name
- Alignment and status badges
- Click to navigate to character details

### Loading State

While data is loading, skeleton placeholders are displayed.

### Empty State

If you haven't favorited any characters yet:
- An empty state message is displayed: "No Favorites Yet"
- The message reads: "You haven't favorited any characters."
- A "Browse Characters" action button is available

## Removing from Favorites

### From the Favorites Page

The favorites list displays the same character cards as the characters page. Click ♥ on a card to remove it. A toast offers **UNDO** for 5 seconds.

### Error Handling

If adding or removing a favorite fails:
- An error toast notification appears with details
- The character's favorite status remains unchanged

## Notes

- Favorites are user-specific — each user has their own favorites list
- You must be logged in to manage favorites
- The favorites list is paginated (default: 20 items per page)
