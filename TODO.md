# Salvage Captain TODO

- [ ] **Compact layouts (UI-03):** Replace whole-canvas shrinkage with phase-aware
  reflow at 960×540. Keep essential text at least 16 CSS px and touch areas at
  least 44 CSS px; move secondary content to pages/drawers before scaling.
  Add explicit landscape guidance for unsupported portrait/narrow canvases.
  Fix the captured clipping of header fuel/hull, card fuel costs, service/coverage
  copy and breakdown yields. Use toolkit transforms; check picking after resize.

- [ ] **Salvage composition and framing (UI-02/09):** Remove duplicate power/hold
  telemetry and overlapping bottom command content; keep scan/pull/reset costs,
  field-cell stock, return and cancellation visible. Reclaim the empty inspector
  for the wreck. Observe authored and four-target generated sections in motion
  before changing zoom or target pulsing; check drones, hazards, depleted power,
  full hold, section changes and reduced motion at normal/minimum sizes.

- [ ] **Inventory and placement (UI-08):** Replace repeated MOVE/ROTATE/DROP rows
  with selectable cargo and one contextual action set. Preserve grid numbers,
  objectives, values, pending cargo, pagination, return risk/fuel/policy and
  cancellation. Subordinate the detached placement footprint and validate
  valid/invalid/rotated cell feedback and touch occlusion.

- [ ] **Contextual help (UI-07):** Track completed tutorial steps so scan/selection,
  preparation and inventory lessons disappear after use while Help reopens them.
  Keep instructions for committing/cancelling placement discoverable. Verify
  market/checkpoint explanations are reachable by tap, and put new copy in JSON.

- [ ] **Phase actions and preparation (UI-04/05):** Separate Port/Back controls
  from menu utilities. Keep optional coverage editing inside Preparation with
  its active cost beside Depart. Verify low fuel/funds, inaccessible objectives,
  specialist locks, tired crew, empty archive and private-haul departure remain
  understandable without opening optional details.

- [ ] **Feedback presentation (UI-06):** Verify repair/refuel/purchase/intel/cargo
  results in live play, including pause/resume and successful retries. Make
  errors readable beside their action without clipping; ensure hangar and
  closed-drawer results remain visible and hover cannot obscure them. Confirm
  meaningful outcomes remain retrievable after notices expire.

- [ ] **Browser/touch acceptance (UI-10):** Run the complete touch-only haul and
  Save/Load path, including Help, Details, logs, Pause/Settings, cancellation,
  disposition and dense port/journal pages. Check actual 1280×720, 960×540 and
  1920×1080 canvases, 390×844/844×390 probes, 100%/150% scaling, embedded/fullscreen,
  long names and large balances. Review every UI_STYLE §9 criterion; replace
  matching captures in docs/verification and record evidence in ui_review.md.
  Declare minimum support in README only after interaction verification.
