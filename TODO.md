# Salvage Captain TODO

## Desktop display validation

- [ ] Verify the windowed 1920x1080 client and pointer alignment on a display
  whose work area can contain the decorated window. This project requests
  1920x1080; on the current Windows host its default hidden window capture is
  1904x1022. The fullscreen capture reaches 1920x1080, and the compact
  1280x720 settings and port captures remain legible. Do not oversize or move
  a window off-screen to work around this host limit.
- [ ] Exercise applying and canceling the fullscreen setting through normal
  native input, then confirm its saved value on a fresh launch. This run
  reviewed hidden captures and settings routes in code, but did not click
  controls or alter the saved preference.

## UI Simplification

Use Carriage Run’s Routes screen as a composition reference. Give the current
choice room, show one selection in depth and leave the artwork exposed.
On dense views aim to cut roughly half the default facts and seven in ten
ornaments. Make lighter cuts on sparse views. Preserve the art, palette,
type, atmosphere, focus cues, danger signals and control sizes.

These are design findings from source and selected snapshots in
`docs/verification/`. Treat fit and input risks as checks pending live
reproduction. For each task compare before and after at desktop and minimum
size, including the embedded browser canvas. Try long translated labels and
enlarged text. Verify selection, disclosure, dismissal and recovery by touch
without hover. Reflow before shrinking anything. Leave options alone.

### P1

- [ ] **Wreck operations** (`src/ui/salvage_scene.rs`, `src/ui/salvage_scene/command_panel.rs`, `src/ui/scan_overlay.rs`, `src/ui/drone_command.rs`, `src/ui/extraction_panel.rs`).
  Collapse scan and drone readouts when inactive. Remove repeated command plates.
  Keep the cutaway, hazard, power and current recovery or extraction action
  together. Check electrical arcs, drone loss and forced abandonment.

- [ ] **Cargo** (`src/ui/port_panel/cargo_hold.rs`, `src/ui/salvage_items/manifest.rs`, `src/ui/workspace_placement.rs`, `src/ui/salvage_items.rs`).
  The manifest competes with placement instructions. Replace repeated item frames
  with names and footprints. Keep the hold grid, free cells, selected orientation
  and stow or leave visible. Check pending pickup, full hold and last page.

- [ ] **Contract and travel** (`src/ui/site_cards/board.rs`, `src/ui/site_cards.rs`, `src/ui/site_cards/preparation.rs`, `src/ui/loadout_panel.rs`, `src/ui/travel.rs`).
  Remove repeated site card surrounds and defer unselected briefs. Pair wreck
  portrait, payout, route danger and loadout gaps with departure. Switch to
  destination and active risk in transit. Check blocked voyage and return.

### P2

- [ ] **Port, yard, refinery and crew** (`src/ui/port_panel.rs`, `src/ui/port_panel/shipyard.rs`, `src/ui/service_panel.rs`, `src/ui/port_panel/refinery.rs`, `src/ui/crew_panel.rs`).
  Strip nested service summaries and defer inactive process details. Keep ship
  condition, selected mount or crew need, cost and projected repair together.
  Check damaged module and material shortage.

- [ ] **Decisions and debrief** (`src/ui/decision_panel.rs`, `src/ui/return_travel.rs`, `src/ui/voyage_archive.rs`, `src/ui/voyage_archive/records.rs`).
  Remove repeated receipt rules and archive routine manifest lines. Keep losses,
  emergency repair and net recovery beside the next port action. Verify empty
  logbook and damaged return.

### P3

- [ ] **Title** (`src/ui/main_menu.rs`).
  Protect the painted wreck. Remove secondary utility surrounds and defer captain
  metadata until load. Check fresh and resumed career.
