# UI verification — 2026-09-23

## Feedback lifetime

Replaced message-text heuristics with explicit transient notices and persistent
errors. Ordinary outcomes expire after four active seconds. Pause and Help
suspend that timer; returning from Pause preserves the remaining reading time.
Phase transitions clear unrelated feedback. Action failures are classified at
the result handler, including save/load, services, cargo and departure failures.
Salvage's separate five-second world notice remains unchanged.

Validation in the actual checkout: package formatting, strict Clippy, the full
Cargo test suite and its 800-line source gate passed. Five feedback regressions
cover wording-independent expiry, error persistence, paused time, retry results
and clearing on phase changes. No tests were run between individual edits.

## Native captures

The shared hidden-window wrapper refreshed `ui_port_repaired.png`,
`ui_salvage_log.png`, `ui_salvage_placement.png`, `ui_inventory_full.png`,
`ui_sites.png` and `ui_results_many.png` directly in this directory.

The first requested 1280×720 run produced 1920×1080 images. Startup reapplied
saved fullscreen settings after the capture-aware window configuration. Capture
startup now leaves window ownership with the toolkit wrapper; the next run
produced exact 1280×720 PNGs. All six were visually inspected. Both completed
capture processes (22228 and 8964) exited.

The field-log Summary control now fits on one line and page numbers sit beside,
instead of behind, Older/Newer. Placement uses readable equipment labels and
omits the redundant grid-usage text that overlapped feedback. Debrief gives
Sell, Install and Break Down equal visual emphasis while preserving their exact
values, costs and yields. Repair feedback remains visible below Service;
wreck selection has on-demand Preparation and a single Depart control.

The final capture run requested and produced exact 960×540 PNGs for the same
six scenes, replacing the normal-size evidence in place. All six were inspected;
the capture process (28212) exited. The log and placement overlap fixes hold at
both sizes. The smaller canvas still clips header fuel/hull values, wreck-card
fuel costs, some service/coverage copy and debrief breakdown yields. Buttons
with 44 logical-pixel faces also shrink below the 44 CSS-pixel target. These are
confirmed compact-layout defects, not an accepted minimum support declaration.

## UI_STYLE review boundaries

| Criterion | Observation / remaining verification |
| --- | --- |
| Decision and focus | The captured port, selection, placement and debrief decisions are identifiable; inventory still repeats action sets. |
| Useful play area | Placement grid and hangar remain prominent; live dense salvage framing remains unverified. |
| Relevant facts | Cargo values, return risk/fuel and disposition costs remain present; salvage repeats operating telemetry. |
| Quiet utilities | Field-log controls no longer overlap; phase navigation still shares header utility space. |
| Progressive disclosure | Preparation and log Summary are on demand; insurance and repeated instructions still need refinement. |
| Reopenable help | Help exists; completed tutorial-step dismissal and touch-only rediscovery remain open. |
| Touch interactions | Capture scenes are deterministic setup, not live touch. No interaction pass is claimed. |
| Readability | Log/placement overlaps are corrected at both sizes. Minimum-size fuel/hull, card costs and breakdown yields clip; compact reflow and long-label coverage remain open. |
| Durable feedback | Five regressions cover lifetime/retry behavior; live transaction/history checks remain open. |
| Composition after subtraction | Grid usage duplication was removed without reducing the grid or hiding placement feedback. |

These captures do not verify actual browser canvas sizes, resizing, portrait,
reduced-motion sequences or feedback timing in play. Screenshot checks alone do
not establish minimum-size support or close UI-03, UI-09 or UI-10.

Both implementation batches passed parameterless Windows/WebGL release
publishing to Preview, including successful Project Roost tracking. Final
formatting and strict Clippy passed. The second batch reran 15 relevant checks
(feedback, debrief, field-log pagination, workspace transfer and source size),
all passing; the first batch ran the full suite. No capture process remains.
