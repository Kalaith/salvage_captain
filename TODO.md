# Salvage Captain TODO

Reviewed 2026-11-16 against the current source and project plans. Agent-only work,
ordered by priority: P1 fixes/reliability, then P2 improvements. Verification uses
local builds and agent-driven input; investigation items are not confirmed bugs.

- [x] **P1 — Reproduce and fix canvas/picking mismatch.** Use local browser input to compare actual
  canvas coordinates with toolkit transforms at 1280x720, 960x540, 1920x1080, and after resize.
  Diagnose the previously observed fullscreen rendering mismatch without assuming the current
  inventory code is responsible.

- [ ] **P1 — Finish phase-aware compact reflow.** `src/ui.rs` still defines a 1280x720 logical
  frame. Reflow port, preparation, salvage, services, and breakdown content at 960x540; keep full
  descriptions, prices, shortages, return, and cancellation readable before scaling.

- [x] **P1 — Finish salvage framing and command hierarchy.** Refine `src/ui/salvage_scene.rs`,
  `scene_layout.rs`, and the extraction/decision panels so the wreck and selected beam target have
  space, telemetry has one home, and scan/pull/reset/return costs remain visible.

- [x] **P1 — Verify the implemented contextual cargo actions.** MOVE/ROTATE/DROP selection is
  already implemented. Exercise page changes, occupied/invalid/rotated cells, full hold, pending
  cargo, move cancellation, and return risk/fuel in `src/ui/ship_grid.rs` and the cargo action
  handlers; fix reproduced lost-selection or charging errors.

- [x] **P2 — Retire completed lessons and retain contextual Help.** Persist
  scan/selection/preparation/inventory teaching progress, and keep placement commitment/cancellation
  plus market/checkpoint explanations reachable by tap. Put new copy in the existing JSON catalogue.

- [x] **P2 — Make action feedback visible in every phase.** Exercise
  repair/refuel/purchase/intel/cargo results, retries, pause/resume, and closed drawers. Keep
  failures readable beside the action and important outcomes retrievable after notices expire.

- [ ] **P2 — Complete a local haul and recovery journey.** Use agent input for discovery,
  preparation/insurance, departure, scan/extraction, cargo handling, return/disposition, journal,
  Help, and save/load. Include private hauls, depleted power, drones/hazards, large balances, and
  reduced motion; refresh matching evidence.
