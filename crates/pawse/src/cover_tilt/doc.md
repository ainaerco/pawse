# cover_tilt

The 3D pointer tilt of the cover in Cover view: the card turns to face the pointer, with a
soft highlight under it and shading by depth, and eases back to flat when the pointer
leaves the window. One `CoverTilt` entity, held by `CoverModeView`; the mini player has no tilt.

## Files

- `mod.rs` — `CoverTilt`: the pointer, the eased pose, the prepared copy of the cover and
  the drawn frame; `layer`, the canvas over the cover's box.
- `shadow.rs` — the cover's shadow as a half-resolution image: the card floating under a
  fixed light above it, its rounded outline cast straight down, further, softer and
  fainter where it stands higher. It replaces gpui's box shadows, which cannot follow a
  tilted outline and round their edges to whole pixels, which jitters.
- `warp.rs` — pure perspective drawing on the CPU (projection, rounded edges, lighting).

## Behaviour

- gpui has no 3D transform for images, so the tilted cover is drawn on the CPU into a new
  `RenderImage` each time the pose or size changes; the previous one is released with
  `drop_atlas_tile`. At rest no card is drawn, only the prepared copy and the shadow
  image are held, and the view paints its usual flat layers.
- The cover is first scaled once, off the UI thread, to the drawn size (at most
  `MAX_SIDE`); the card stays flat until that copy is ready. The warp runs in `render` on
  up to `MAX_THREADS` scoped threads.
- The pointer is read across the whole window, from the flat box's centre, reaching full
  tilt at the window's edges; it eases flat when the pointer leaves the window.
- Off while a track change slides, and with reduced motion: `App::reduce_motion` or the OS
  setting (`window_level::system_reduce_motion`, read as the pointer enters).
- The cover-style spectrum is painted over the box and stays flat.
