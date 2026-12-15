# App Tour

A guided look at the Marvel Character Manager interface: the character gallery, global search, keyboard shortcuts, themes, rosters with undo, and the mobile and desktop layouts.

The web app runs at `http://localhost:3000` during development (`just dev-app-web`) or `http://localhost:8081` in Docker (`just docker-up`). The desktop app (`just dev-app`) has the same interface in a native window.

## Header

Every page shares one header:

| Element | What it does |
|---------|--------------|
| **Characters · Teams · Powers · Favorites · Rosters · Releases** | Main navigation |
| **Search** (⌘K) | Opens the command palette |
| Moon / sun button | Switches between dark and light theme |
| **?** | Shows the keyboard shortcuts |
| Avatar initial · **Sign out** | Your account; signing out revokes your token |

## Character Gallery

![Character gallery, dark theme](images/1-gallery-dark.jpg)

The **Characters** page shows every character as a portrait card with an alignment badge (Hero, Villain, Anti-hero), alias and real name. Characters without a portrait show their initials on a coloured card.

- **Filter by name** narrows the grid as you type.
- **All · Heroes · Villains · Anti-heroes** filters by alignment.
- Hover a card for the **♥** (favorite) and **+** (add to roster) buttons.
- **Search everything** opens the command palette.

Portraits come from SuperheroAPI when a character is synced.

## Command Palette (Search Everything)

![Command palette searching for "hul"](images/2-search-palette.jpg)

Open it with **⌘K** / **Ctrl K**, **/**, or the Search button. One box searches:

- **Characters**, **Teams** and **Rosters** in your universe
- **Go to** shortcuts for each page
- **Actions**: *Switch theme*, *Keyboard shortcuts*
- **Superhero API**: *Search the Superhero API for "…"* imports matching characters into your universe. This is how new characters are added.

Use **↑ ↓** to move, **↵** to open, **Esc** to close.

## Character Detail

![Character detail page](images/3-character-detail.jpg)

The detail page shows the portrait, alignment and status chips, alias and real name, and these actions:

- **Favorite** toggles the character in your favorites.
- **+ Add to roster** adds the character to an existing roster or a new one.
- **Edit** opens the edit form (alias, real name, description, alignment, status, team, powers).
- **Delete** removes the character. An undo toast appears for 5 seconds.

Below the header: **About** (the description), real name, appearance and power counts, the character's **Team**, and which of **your rosters** include them.

![Power stats](images/4-power-stats.jpg)

Synced characters also show **Power Stats** bars (strength, speed, durability, intelligence, combat, power) imported from SuperheroAPI.

## Rosters and Undo

![Roster detail with an undo toast](images/5-roster-undo-toast.jpg)

- Create a roster on the **Rosters** page by typing a name, or from a character's **+ Add to roster**.
- On a roster's page, click the name to rename it, and use **Quick add** to add a character by typing their name.
- **Remove** takes a character out of the roster.
- **Delete roster** removes the whole roster.

Destructive actions (removing a roster member, deleting a roster or character, removing a favorite) show a toast with **UNDO** for 5 seconds. Error toasts stay longer.

## Teams, Powers and Favorites

- **Teams** lists every team; a team's page shows its members.
- **Powers** lists powers with their category.
- **Favorites** shows the characters you've hearted. Removing one can be undone.

## Release Calendar

![Release calendar, week view](images/9-calendar-week.jpg)

**Releases** shows Marvel comic and movie releases by day, 3 days, work week, week, month or year, with Comics and Movies tabs and a detail view for each release. A character's page has a **Releases** tab. See [Release Calendar](calendar.md).

## Light and Dark Theme

![Character gallery, light theme](images/6-gallery-light.jpg)

The theme follows your system setting until you choose one with the moon/sun button or the palette's *Switch theme* action. Your choice is remembered in the browser's local storage.

## Keyboard Shortcuts

| Keys | Action |
|------|--------|
| ⌘K / Ctrl K, or / | Open search |
| ? | Show the shortcuts help |
| Esc | Close overlays |
| g then c | Go to Characters |
| g then t | Go to Teams |
| g then p | Go to Powers |
| g then f | Go to Favorites |
| g then r | Go to Rosters |
| g then l | Go to the release calendar |
| t, v, ← →, 1–6 | Calendar: today, variants, previous/next, change view |
| ↑ ↓ ↵ | Move through and open search results |

The footer shows the most common shortcuts as a reminder.

## Mobile Layout

<img src="images/7-mobile.jpg" alt="Mobile layout" width="320">

On narrow screens the navigation becomes a scrollable tab bar, the header keeps the search, theme and help buttons, and the gallery switches to two columns. The favorite and roster buttons stay visible on each card.

## Desktop App

![Desktop app with the command palette open](images/8-desktop-app-palette.jpg)

The desktop app has the same interface and shortcuts. Start it with `just dev-app` (it must run through `dx`, or it opens without styles).

## See Also

- [Quick Start](quick-start.md)
- [Release Calendar](calendar.md)
- [Characters](characters.md)
- [Rosters](rosters.md)
- [Favorites](favorites.md)
