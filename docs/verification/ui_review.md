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
`ui_sites.png` and `ui_results_many.png` directly in this directory. All six
were visually inspected. The wrapper finished successfully and its launched
process (22228) exited. Requested 1280×720, but the actual PNGs are 1920×1080;
this is not evidence of minimum-size support.

Repair feedback is visible below the Service drawer. Wreck selection has
on-demand Preparation and a single Depart control. Inventory and debrief
retain cargo values and disposition costs. Outstanding visible issues include
the field-log Summary label wrapping, page text behind navigation buttons,
placement feedback overlapping the generic grid usage label, repeated inventory
action rows and stronger Sell emphasis than the other valid debrief choices.

These deterministic captures do not exercise live touch, browser canvas sizes,
resizing, portrait, reduced-motion sequences or the feedback timer in play.
Those acceptance checks remain open; screenshots alone do not close UI-03,
UI-09 or UI-10.

The parameterless publisher passed Windows and WebGL release builds and deployed
to Preview, including successful Project Roost tracking.
