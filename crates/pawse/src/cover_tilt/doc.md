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
- `warp.rs` — pure perspective drawing on the CPU (projection, layers, rounded edges,
  lighting).
- `tuning.rs` — `TuningPanel`, the depth and tilt rulers in the corner of Cover view.
  Temporary, until the values are settled; not saved, so a restart brings the defaults back.
- `../cover_layers.rs` — reads the layers out of a cover file.

## Layered covers

- The layers travel inside the cover picture: a zip of 2 to 8 pictures appended to
  `cover.jpg` (`copy /b cover.jpg + layers.zip`). Any viewer shows the plain cover, and a
  Subsonic server passes the file on. The embedded picture of a file works the same way.
- The pictures are ordered by the numbers in their names, the lowest in front; if only the
  first of them is opaque it is the back and the order is reversed. Different sizes are
  stretched to the first one's.
- The front layer lies on the card and never slides. The others stand evenly behind it, the
  last one `depth` long sides away, and slide as the card turns. Each grows just enough
  that its edges stay out of sight; the growth follows the pose's `strength`, so at rest the
  cover is the flat picture. At steep tilts the depth eases off (`warp::spread`), so the
  back never slides further than `MAX_SLIDE`.
- Layers are drawn front to back, and a pixel stops at the first opaque one.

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
