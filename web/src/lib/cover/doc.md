# cover (web remote)

The now-playing cover, and the parallax of a layered one. Not here: how layers are packed
into a cover file and read out of it (`crates/pawse/src/cover_tilt/doc.md`, "Layered
covers"), or how the app finds them for a browser (`crates/pawse/src/doc.md`, "Web remote
reader and lyrics access").

## Files

- `Cover.svelte` — the cover, plain or layered. It asks `/api/cover/layers` for the layers
  of every current cover (an empty list for a plain one) and swaps them in once decoded.
- `tilt.ts` — pure maths: card and layer transforms, easing, `PhoneTilt`.
- `motion.svelte.ts` — `CoverMotion`: phone, finger and mouse into one eased pose.

## Behaviour

- `tilt.ts` follows `cover_tilt/warp.rs` (angle, depth, camera, zoom, easing): a number
  changes in both. Here CSS transforms do the drawing: the layers only move and scale
  inside the card, which clips them, and the card alone turns in 3D. The shading of the far
  side is left out.
- Only layered covers move; plain ones stay still, unlike on the desktop. With reduced
  motion no layers are fetched.
- The phone's attitude counts from how it is held: the rest follows it within seconds, and
  starts anew after a pause. A finger on the cover wins over it. Dragging up or down
  scrolls the page, so the finger mostly tilts sideways.
- Browsers send motion only to a page opened over HTTPS (the server speaks HTTP, so that
  takes a proxy in front). Safari also wants a tap: when no motion arrives within a second
  the cover offers one, until it is answered, for as long as the page lives. Without motion the finger still works.
