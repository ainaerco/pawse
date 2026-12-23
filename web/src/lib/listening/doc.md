# listening (web remote)

The remote's Home and History pages: loading them, keeping them fresh and splitting the
history into days. Not here: what is on a shelf, how a search ranks and which queue a tap
makes (`crates/pawse/src/library_views/doc.md`, "Home and History"), the endpoints
(`crates/pawse/src/doc.md`, "Web remote reader and lyrics access").

## Files

- `page.svelte.ts` — `LivePage`: one searchable page, its debounced search and reloads.
- `days.ts` — `groupByDay`, `dayLabel` (pure); `days.test.ts` runs with `npm test`.
- `../HomeBrowser.svelte` — the shelves, and History when it is open.
  `../HistoryBrowser.svelte` — the history. `../SearchField.svelte` — their search field.

## Loading

- The app holds the whole of both pages and searches there, so a search is a request
  (200 ms after the last key) and reaches albums and plays the page does not show.
- A page loads only while it is on screen (`wanted`) and only when its key changed: the
  connection, `library_rev` (likes, catalog), `history_rev` (saved plays, moved added
  dates), the search, the history's limit. It waits for a socket's first state, as the
  lyrics feed does, since that state brings the revisions.
- A refresh that fails keeps the page on screen and is tried again when the key next changes
  or the page is next shown. The error screen is for a page or a search with nothing to show.
- `shown` is the search the data on screen answers. The scroll goes to the top when it
  changes, not on each key, and stays put on every other reload.
- History asks for 200 plays, and "Show more" doubles that up to the app's own limit. It
  always asks from the newest play: an offset would slip whenever a play is saved.
- A play saved while the history is scrolled lands above the rows in view, and
  `HistoryBrowser` moves the scroll by as much. The browser's own scroll anchoring is off
  there: Safari has none, and the two would add up.

## Decisions

- Days are split in the browser's time zone, not the player's. "Today" and "Yesterday" have
  to agree with the clock on the device being looked at. The app sends `started_at` in
  UTC seconds. On a phone in another zone than the player, a play near midnight can sit
  under another day than on the desktop.
- An album opened from Home goes back to Home, unless a tab was picked in between (the
  desktop panel keeps its tabs in view).
- Home is always there; the desktop's `home_enabled` is not looked at.
- The web app opens on the player, not on Home (owner's call): it is a remote first. Home is
  where the phone's Library button leads; the desktop panel still starts on Queue.
- Unavailable tracks are always listed: the desktop's "show unavailable" is a choice for
  its own track lists.
