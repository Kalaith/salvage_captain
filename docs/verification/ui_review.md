# UI verification

## Browser canvas and picking — 2026-11-18

The current WASM build and generated host ran on local HTTP in Chrome. In
fullscreen, the canvas CSS dimensions and WebGL viewport agreed at 1280×720,
960×540 and 1920×1080 at both 1 and 1.5 device pixel ratios. Touching Browse
Wrecks and Preparation worked at their toolkit-mapped positions after each
resize, including a 1365×768 letterbox probe. The earlier shrunken scene did
not recur with the current toolkit.

The baseline called the browser's exitFullscreen API on startup with no
active fullscreen element. The game now applies only non-window effects in
WASM and directs players to the host's Play full screen and Done controls.
The startup fullscreen error disappeared in the rebuilt WASM. Third-party
widget requests were blocked during the local run.

A follow-up Chrome run found that the host's Done button intercepted the Port
menu at 1280×720 and 960×540. The WebGL headers now reserve the upper-right
corner for the host. Fullscreen touch checks covered Pause, Help, Close Help,
Resume, and Preparation from Port and the wreck board.

## Compact debrief rows — 2026-11-18

The 960×540 dense and low-funds captures show complete breakdown yields, exact
install credit shortages and 44-pixel action faces. The 1280×720 last-page
capture confirms the normal rows retain their cargo labels and full yields.
The shared hidden capture processes exited. Formatting, strict Clippy, the
source-size gate and three existing disposition and pagination tests passed.
These captures verify layout. The live disposition journey remains open.

## Compact wreck preparation — 2026-11-18

At 960×540, the open Preparation drawer puts Plan and Crew side by side and
expands the touch controls. The contract brief, equipment requirements and
reward have their own space. The low-fuel and low-credit captures show the exact
shortfall beside the trip fuel, reserve and insurance premium. The private-haul
Preparation capture at 1280×720 shows why coverage is disabled. The shared
hidden capture processes exited. Formatting, strict Clippy, the source gate and
six existing wreck selection tests passed.

## Compact Port and Service — 2026-11-18

The 960×540 Service drawer gives the repair scopes, material balances, fuel
quote and refinery actions more width. The dock shows its full labels and
keeps its touch areas distinct. Checked standard and low-funds compact
captures and the 1280×720 full-cell state. Formatting, strict Clippy, the
source gate and five existing Port checks passed.

The compact Equipment and Crew drawers use the same wider composition.
Reviewed the Heavy Tractor blueprint, full description and price, tired crew,
and the normal-size last equipment page. Chrome verified the landscape guide
on a 390×844 canvas and restored the same Port screen and touch controls after
resizing to 960×540. The current WASM build, strict Clippy and Port checks passed.

## Salvage framing and commands — 2026-11-18

The wreck and workboat share a clear beam path. The field notice sits below
the wreck. Power, hold and clamp use live in the header. The command strip shows
scan, reset and return costs, and each target shows its own pull cost and
transfer command. The compact scan, active pull, depleted power and placement
captures and the normal hazard and drone-order captures cover the revised
layout. Formatting, strict Clippy, the source gate, workspace-transfer and
existing mount checks passed.

## Contextual cargo actions — 2026-11-18

Chrome touch input exercised occupied placement, cancellation before a pull,
inventory move, a blocked move retry and cancellation. The insured haul
returned with its item intact and burned exactly two fuel. Five inventory
and five workspace-transfer tests exercised paging, dropping the last row,
pending and rotated placement, full berths and clamps, and rejection without
charging power. The move preview now uses the same capacity and grid checks as
the action. A failed move preserves the original layout and selected rotation.

## Lesson progress and contextual Help — 2026-11-18

An insured merchant haul in Chrome opened Help directly from hold placement,
closed it, cancelled a blocked placement, and later completed a cargo move.
The saved checkpoint contained all four completed lessons. Loading restored
those flags with the voyage, wreck board and disposition. Port Help explains
market quotes and checkpoint recovery. Formatting, strict Clippy, the source
gate, the existing save round-trip and the WASM release build passed.

## Action outcomes — 2026-11-18

At 960×540 in Chrome, the repair notice stayed visible after Service closed,
survived a pause longer than its active lifetime, and cleared during active
play. The menu retained the last action after expiry. Refuel and intel
displayed their receipts. Invalid placement and movement displayed errors,
and a valid placement or cancellation cleared the error. Formatting, strict
Clippy, the source gate, five feedback tests and the WASM release build passed.

## Local haul and checkpoint recovery — 2026-11-18

The current WebGL build completed two touch-driven Chrome runs:

- **1280×720, insured.** Discovered a free wreck, returned to the authored
  merchant site, purchased intel and coverage, scanned, reopened placement
  Help, retried an occupied cell, recovered the battery, and moved it after
  cancelling a blocked move. The journal recorded the insured voyage and
  two-fuel return burn. Breakdown yielded two alloy and three electronics.
  Loading the checkpoint restored the balances, discovery, voyage and lessons.
- **960×540, private.** Seeded a local checkpoint with a 2.1-billion-credit
  balance, then used the visible Service and Equipment controls to refuel,
  repair, buy a field cell and install a Drone Bay. Switched drone orders,
  attempted the electrical-arcs target, and used the cell after three
  cancelled pulls depleted the reserve. The completed haul recorded no
  contract or insurance, five electronics from breakdown and a two-fuel
  return burn. Reduced Motion held outbound scenery fixed while progress
  advanced.

The hidden capture harness refreshed matching placement, private debrief,
reduced-motion return, journal and drone-log scenes. Browser input used
emulated touch in Chrome.

The full Cargo suite passed all 283 checks after removing the obsolete
state-prompt copy tests. Formatting and strict Clippy also passed.

## Earlier verification — 2026-10-04

### Preparation and phase navigation

Port navigation now sits at the left of the standard header, separate from the
right-side menu. Header resource labels and values have separate lines. Coverage
editing lives inside Preparation, while its premium and effect remain beside
Depart. Private hauls explicitly disable coverage. Tired crew remains visible
with Preparation closed, and discovery block reasons return after notices expire.

Reviewed native 1280×720 and 960×540 captures for sites, open Preparation, private
Preparation, insured trips, tired crew, low fuel/credits, inaccessible salvage,
empty Archive, Transit and dense Debrief. The four preparation captures were
repeated after shortening coverage copy and reserving two fuel lines; 300-frame
captures verify the specialist explanation survives the four-second notice.
Final images replace the same stable files at 960×540. All capture processes
(30676, 30540, 21880, 23588) completed and exited.

Header fuel/hull, card fuel, coverage premium, coverage effect and return reserve
are now readable in these captures. Contract/access paragraphs and equipment
requirements still clip at 960×540; controls still need compact reflow. Dense
Debrief breakdown yields also remain clipped. Minimum support is not accepted.

Formatting, strict Clippy, 13 existing selection/board/source-size checks and
parameterless native/WebGL Preview publishing passed. Existing six-case suites
were retained because they separately cover selection geometry, state transitions,
departure authority, board pagination, discovery, journal filters and archives.
The final copy/lifetime correction passed Clippy and both publishing builds again.

Browser inspection used the actual published Preview files served locally. The
in-app browser entered the board via Browse Wrecks but then rendered the game in
the upper-left portion of a measured 1280×720 canvas; clicking visible Preparation
did not open it. This is not a passing interaction result. Chrome verification
and diagnosis of the resize/picking mismatch follow at the user's request.

UI_STYLE §9: departure focus, local costs/warnings, quiet menu separation and
coverage disclosure improved. Useful card area is preserved. Help completion,
touch-only operation, compact text/targets and durable transaction feedback remain
open; this batch does not claim acceptance of the entire interface.

### Feedback lifetime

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

### Native captures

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

### UI_STYLE review boundaries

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
