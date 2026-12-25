# spectrum_view

The spectrum in Cover view: one `SpectrumView` entity, held by `CoverModeView`, that reads the
active target's `SignalTap`, runs `spectrum::Analyzer` once per frame and paints one of nine
styles into whatever box the cover view gives it. Also its group of settings.

Not here: the analysis itself (`spectrum/src/doc.md`), the tap and its latency
(`audio_output/src/doc.md`, "Signal tap"), where the box sits in the cover stack and how
big it is (`pawse/src/doc.md`, "Cover mode and backdrop"), the toggle under Full
screen (`main_view.rs`, `pawse/src/doc.md`, "Main view").

## Files

- `mod.rs` — `SpectrumView`: frame loop, tap hand-over, latency refresh, settings, hover;
  `placement` (overlay on the cover, block in the stack, strip along the view's bottom or ring
  around the cover, each with its gap and height range) and the layout constants the cover view
  uses.
- `paint.rs` — the four curve styles (On the cover, Silhouette, Zones, Analyzer) drawn with
  paths, quads and shaped lines; what every style answers (`point_count`, `hover_index`,
  `range`, `has_readout`, `draws_peaks`); label formatting.
- `bars.rs` — Bars, Led, Mirror: the `Grid` of columns and their drawing.
- `rings.rs` — Rays, Circle: the `Contour` around the cover, the mapping between it and the
  frequency axis, and their drawing.
- `edge.rs` — `Edge`: the colours along the cover's edge, for the rings.
- `glow.rs` — `Glow`: the light behind the cover on a beat; `glow_under`, which places it.
- `halo.rs` — `halo`: the light around bars, rays and curves on a beat.
- `ramp.rs` — `Ramp`: the five-colour scale of the bars and rings.
- `settings.rs` — `settings_group`: Style (a dropdown grouped into curves, bars and rings: nine
  names do not fit a button row), Colour by frequency, Colours from the cover's edge, Exposure
  by level, Peak caps, Beat response, Tilt, Smoothing, Frame rate; Appearance shows it right
  under Cover view.

## Frame loop

- `set_wanted(true)` starts a task that calls `tick` and sleeps what it returns: to the
  next `frame_grid` tick while anything moves (`FASTEST`, `FAST` or `SLOW` by the Frame
  rate setting, `SLOWEST` with reduce motion), 250 ms when the tap has nothing new and the
  analyzer has settled. Karaoke wakes on the same `SLOW` ticks, so at 30 fps their frames
  coincide instead of adding up, and at 60 or 120 every karaoke frame is a spectrum frame;
  position ticks and the lyrics autoscroll animation still draw frames of their own. The
  ballistics run on the measured `dt`, so the curve moves at the same speed at any rate.
- An unfocused window takes `FAST` instead of `FASTEST`, matching the rest of the window:
  gpui's unfocused cap (`main.rs`) throttles only `on_next_frame` requests, never a timer's
  notify. Render records `is_window_active`; an activation change refreshes the window,
  so the record follows even a settled spectrum.
- The ticks are timers, not the display link: a frame is drawn on the first refresh after
  its notify, so 120 fps shows only on a 120 Hz screen and on a 60 Hz one costs double for
  nothing.
- The settled poll does not notify, so a paused track costs no frames; "settled" ignores peaks
  and zone levels for the styles that do not draw peaks (`draws_peaks`), and waits for the held
  peaks to fall for those that do, bars, LED and rings included unless their caps are off
  (`spectrum_peak_caps`). `set_wanted(false)` drops the task, deactivates the tap and resets
  the curve.
- Every notify redraws the window from the root down to this view: the main view, the
  cover view and the spectrum render each frame, while the cached header, footer, lyrics
  and queue panels are replayed (`pawse/src/doc.md`, "Cached blocks"). gpui has no visibility query, so the prepaint stamps `painted_at`: when
  no frame was painted for a second (minimized, covered, screen locked) the loop skips the
  analysis and only notifies every 250 ms, which draws as soon as the window is visible
  again. Leaving the settled poll restarts the stamp, so a resumed track is not taken for a
  hidden window.
- The cover view calls `set_wanted` from its render with "cover view active, spectrum on,
  a track, a tap" (a no-op unless the value changes), and with `false` from
  `set_active(false)`: an inactive cover view is not rendered, so its render could never
  stop the loop. Dropping the view deactivates the tap too.
- Every tick asks `Player::signal_tap` again: casting to AirPlay swaps to that output's tap,
  a renderer has none. The old tap is deactivated (its writer stops copying) before the new
  one is activated.
- While audio flows through the local `Output`'s tap, `Output::refresh_tap_latency` runs
  every 3 s on the background executor (CoreAudio property reads), so a device switch is
  picked up; a paused or settled spectrum asks nothing.
- The point count follows the plot width measured in the last prepaint (one point per 3 px for
  the minimal styles, 2 px for zones and analyzer). The silhouette's strip spans the whole
  view, so it spreads at most `SILHOUETTE_POINTS` over it: at 1/3-octave smoothing more points
  add work every frame, not detail. Bars, rays and the circle take one point each. In the one
  frame after a resize the analyzer still has the old count, and `sampled` picks the nearest
  point.
- Zone readouts are re-formatted at most every 125 ms, and only for the analyzer style.

## Beat response

- `spectrum_beat_response` (off by default): kick and bass hits brighten the picture for a
  moment. `tick` gives the window it just read to `spectrum::Beat` (`spectrum/src/doc.md`,
  "Beat") and `Frame::pulse` carries the result, 0 to 1. Off, nothing listens, and a pulse
  of 0 draws exactly as before.
- It changes colours only, never levels, peaks, heights or readouts. Bars and rings get half a
  stop more light (`PULSE_STOPS`, `Ramp::gain`), on a light background half a stop less:
  always away from the background, so they stand out more on every theme and with every colouring. An exposed colour
  gets no more than its brightest channel has room for, so it keeps its hue and does not turn
  pale; a peak at full level is already as bright as it gets. Caps, grid and text stay.
- That lift alone is hard to see, as the bars move with the same hit and exposed ones have no
  room for it. So the shapes also get a halo in their own colours (`halo.rs`), stronger the
  louder they are. gpui blurs boxes on the GPU (`paint_drop_shadows`) but no paths: a bar
  is one box per colour part, a slanted ray a row of squares as large as it (`beads`), a
  curve a row of columns under its line, dimmer (`CURVE_LIGHT`) and kept inside the plot's
  sides and floor. On the cover that is as much as leaves the line apart from its area.
- A soft light in the theme's accent comes up behind the cover with the pulse (`glow.rs`): the
  alpha of the cover as it is tilted (`cover_tilt::Outline`: the card with its rounded corners,
  whatever the picture's own transparency, like the shadow), blurred. It is one small image
  (`TEXEL`), baked off the UI thread per cover size, tilt and colour; else a pulse only changes
  its opacity, and between pulses nothing is drawn and no tilt is followed. While the cover
  turns the glow is a frame or two behind it.
  Its outermost texels are clipped: stretched, they take in a neighbour in the atlas. An
  accent that is a dark grey, as in the default light theme, gives no light (`shines`): it
  would be a second shadow.
  A cover up to `TOLERANCE` larger or smaller (the control bar sliding in) stretches it, and
  a new one replaces it when it is ready. It goes through `drop_atlas_tile` when replaced and
  when the response ends.
- The cover view places it first, `absolute`, so it takes no room: under the shadow, inside
  the cover's page, so it slides with it; under the rays for Rays, where it stays with
  them. On each side it fades out inside the free space (`StackLayout::room`): the view clips
  it at the title bar and the lyrics panel, and a cut would show. Where the blur would go on,
  it fades out over the last `FADE`.
- The cover itself never scales with a beat: a tilted one would be redrawn on the CPU.
- The analyzer style measures, so it does not answer (`shows_beats`) and the switch is
  disabled with it.
- No pulse at all with reduced motion: `App::reduce_motion` or the system's setting, read
  again every `MOTION_REFRESH`.
- It adds no timer and no frames while music plays. After a pause the loop also waits for the
  pulse to fade before it settles. A new track, tap or `set_wanted(false)` resets it.
- Where the output's latency is not known (see `audio_output/src/doc.md`) the pulse leads the
  sound by it, like the picture. No offset hides that.

## Painting

- The canvas paints inside `entity.update`, so it reads the analyzer in place and paints
  text with the same `cx`; nothing is cloned per frame except the shaped labels and paths.
- `trace` flattens the curve (quadratics through the point midpoints, `FLATNESS`) so
  `Plot::floor` and `Plot::on_arc` can clamp and trim it at the cover's rounded corners.
  Curves go through `PathBuilder`, and gpui bins every segment of a path into tiles on the
  CPU at each paint, so path cost follows the segment count; the stroke is the larger part.
  `fill_outline` closes the curve down to `Plot::floor` and walks back along the floor only
  where it bends (the cover's corners) and at the two ends of the flat stretch.
  `stroke_path` strokes the runs from `stroked_runs` with `LineJoin::MiterClip` at
  `MITER_LIMIT`, so a sharp peak is cut at that length rather than beveled at the joint.
- Accent, for the four curve styles, is the theme's primary (the cover skin's accent when the
  dynamic theme is on); grid and labels use foreground and muted foreground. On the cover style
  the cover view measures the mean luma of the same bottom `COVER_FRACTION` of the thumbnail
  the curve lies on (`bottom_edge_luma`), once per thumbnail; above `COVER_LIGHT_LUMA` the ink
  is dark, else light. The curve is the accent itself; only when it would not read on that side
  is its OKLCh lightness moved, to at most `COVER_INK_DARK_MAX_L` or at least
  `COVER_INK_LIGHT_MIN_L`, and always `COVER_INK_GAP` away from the bottom's own lightness, so
  a mid-tone cover near the split still gets a near-white or near-black curve. Hue is kept,
  chroma as far as sRGB allows (`cover_ink`, `cover_skin::color`). The hover dividers and zone
  names stay black or white.
- Cover style spans the whole cover width. Near the bottom corners every point is held
  above the corner arc (`Plot::floor`, `COVER_RADIUS` less half the stroke) and the fill's
  bottom edge follows the same arcs: gpui clips to rectangles only, and the curve stays
  inside the rounded image because every point it bends through is inside it. The
  stroke skips the curve where it rests on an arc (`Plot::on_arc`: below the corner's
  centre and within one stroke width of its circle, measured radially because the arc
  turns vertical at the edge, where the flattening's sag is large in y): quiet ends would
  otherwise trace the rounded corners as two hooks. The straight floor between them keeps
  its line.
- Silhouette fills its strip and draws its hover labels inside the plot along the bottom,
  at the cover style's offsets in foreground ink: the footer or the window edge is right
  under it. Its baseline is the strip's bottom pixel row, so the edge does not clip it.
- The box height is the cover view's choice (`Block::fit`), so plot heights are what is
  left after each style's fixed label rows (`ZONES_PLOT`, `ANALYZER_PLOT`); the dB range
  always spans the plot.
- Labels never overlap on a narrow plot: a zone name or level is drawn only when it fits
  its zone with `LABEL_PAD` on each side ("LOW MID" spans one octave), a frequency tick
  only clear of the end labels, and the analyzer's legend only clear of the hover
  readout.
- Hover shows zone names and dividers (cover, silhouette) or the readout — frequency, note,
  level, zone (every other style). Bars light the hovered column and keep a row above them for
  the text; rings put a dot on the ray nearest the pointer. Rays have the text in the margin
  above their box and show nothing over the cover; the circle has it in its middle. The
  analyzer's readout takes the right end of the legend row. The readout text is formatted on a
  new point or every 125 ms, like the zone levels, and only the hairline and dot follow the
  live curve: digits changing at frame rate cannot be read, and paint allocates no strings.
  Hover is set only by mouse moves and ends on `on_hover(false)` or when the pointer leaves the
  window (`MouseExitEvent`): gpui keeps the last position inside after the pointer leaves, so
  its next paint would report the strip on the window's bottom edge hovered again. Windows
  sends no such event, so render also drops the hover while `!is_window_hovered()` (not on
  macOS, where that flag means the window is active).
- A readout level below the bottom of the style's dB scale shows "—": the curve is pinned to
  the floor there, and leakage numbers like −170 dB only look like signal.
- dB values use the theme's mono font; zone names, Hz, dB and the legend are not translated.

## Bars (`bars.rs`)

- Bars: a column per band with a floating peak cap. Led: rows of lamps with the peak's lamp
  held. Mirror: rounded bars growing both ways from a centre line, a row of dots at silence, no
  peaks. All three are blocks under the caption.
- One analyzer point per bar, drawn as it is, so a bar's level is the mean power per bin that
  the tilt expects; summing a band's power would add another 3 dB per octave. When the bars
  stand further apart than the smoothing is wide, the smoothing is widened to their spacing
  (`band_settings`), so no frequency falls between two bars.
- The count follows the width: the pitch grows with it between a minimum and a maximum per
  style, and what still fits is the count. Pitch, bar and gap are whole device pixels and the
  origin is snapped to one, so all bars and gaps are equally wide at any scale factor.
- Bars and lamps are quads in one `paint_layer`: nothing in it overlaps, and gpui then orders
  the layer once instead of up to 1300 lamps one by one.

## Rings (`rings.rs`)

- Both rings go once around, clockwise from the middle of the bottom, 20 Hz to 20 kHz. At the
  bottom the two ends meet (`Seam`): with colours by frequency the treble's colour blends
  straight into the bass's, over the bottom edge from corner to corner for rays and over the
  bottom quarter for the circle, and the heights of the `SEAM_BARS` bars on each side are eased
  to the mean of the two that meet, peaks included. The readout still gives the measured level.
- Rays follow the cover's own rounded outline, not a circle: a circle around a rectangle would
  leave the cover 70 % of its side or less, and far less for a wide one, while the outline
  takes the same depth on every side of any shape.
- The box is the cover's plus `reach` on every side (`set_reach`, from the cover view). It is
  painted under the cover, so a tilted or sliding cover passes over the rays, and the tallest
  one ends at the box's edge.
- A ray grows both ways from the cover's edge. The inner half is hidden; a tilted cover, whose
  edge draws back by up to about 4 % of its longer side, uncovers more of the ray instead of a
  gap. A silent ray is not drawn. Both rings float the peak caps of Bars past their tips,
  inside the box and the cover also at full level.
- Rays on the straight edges are quads a whole number of device pixels apart, centred on the
  edge. The rest of each edge goes to the corner next to it, whose rays fan out from a
  `Contour` core and are paths of four points each. The core's radius is larger than the
  cover's, so neighbours never overlap at a corner: the hidden halves narrow towards the core
  and stop at `ROOT` from it, before those of two edges meet.
- Circle is a circle of bars over the middle of the cover, sized from its shorter side
  (`Placement::OnCover`), and like the cover style it stays flat while the cover tilts. Its
  bars cannot be quads, so each is a path. It lies on a dark record (`RECORD`, one quad with a
  thick round border) that starts where the bars do; its label is the cover itself. It takes
  its colours, caps and text for a black background whatever the theme is, so it reads on any
  artwork. At silence it rests as a ring of dots, once the peaks have fallen; the readout is in
  its middle.

## Colours (`ramp.rs`)

- Bars and rings run through five colours blended in OKLab (`Ramp`): the cover's main ones
  (`cover_skin::main_colors`) while the dynamic theme is on, else the theme's blue, cyan,
  green, yellow and red; also for a cover without colour. The curve styles keep the accent.
- Cover colours are ordered from the closest to the background to the furthest from it, and
  every shade is kept at least `COVER_GAP` or `THEME_GAP` away from the background in
  lightness, so a cover with fewer than five colours still gives a scale.
- `spectrum_color_by_frequency` (off by default) picks what the scale follows. Off, the level:
  columns and lamps are coloured by height, mirrored bars, rays and the circle whole by their
  level. On, the frequency axis.
- `spectrum_shade_by_level` ("Exposure by level", off by default) lights each colour by the
  level (`ramp::exposed`): `UNDER` stops under at the foot, then itself, then the brightest and
  purest the screen has in its hue. That is reached at `FULL_AT`, about where loud music gets,
  over a power `CURVE` that keeps the glow at the tips. Never towards white or another hue:
  pale peaks and peaks turned towards yellow were tried and dropped. It works on every
  colouring; with colours by level the colour then follows the height too, not the bar's level.
  A shade belongs to a place on the bar, never to its level, so a bar that grows reaches
  brighter shades and the rest of it stays as it was. A ray is darkest `RAY_DARK` under the
  cover and beyond. Lamps are shaded row by row.
- `spectrum_edge_colors` (off by default, Rays and Circle: `takes_edge_colors`) colours each
  bar by the cover's edge, in place of the other colours (`edge.rs`): a ray by the place it
  comes out at, a bar of the circle by the place it would hit if it went on. `Edge` averages
  `SAMPLES` thin cells per side of the shown cover once per cover and background; one too close
  to the background in lightness is moved `GAP` away.
- A gpui gradient has two stops, so a graded bar is painted in up to four `parts`, each running
  `OVERLAP` under the next so no seam shows.

## Decisions

Owner's calls; ask before changing.

- All four styles stay: On the cover, Silhouette (default), Zones, Analyzer.
- Silhouette spans the whole view along its bottom (window edge to the side panel), right
  above the footer, with its labels inside the plot. In Full screen it runs on under the
  lyrics panel, never under the queue.
- The toggle lives in Cover view under Full screen (stacked, not side by side: beside it,
  it landed on the cover); every other setting is a group in Appearance, right under
  Cover view, and its description does not say where the toggle is.
- The toggle icon is static: animating it would redraw the whole window.
- Frame rate defaults to 60 fps, marked as recommended in the description; 120 is an
  opt-in for 120 Hz screens, and the description says what it costs.
- Cover style curve is the accent as is, relit only when unreadable (2026-10-18, chosen on
  real covers over black/white, an accent-tinted near-white and the cover's own hue).
