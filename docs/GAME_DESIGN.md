# Salvage Captain: The Working Captain

**Status:** Proposed design, not implemented. This document is the forward design reference. [IMPLEMENTATION.md](../IMPLEMENTATION.md) records the earlier direction and is still useful for the existing systems.

## 1. What the game is about

Start with a patched workboat. Take jobs other captains pass on, recover real hardware, and earn the licence to buy the ship that suits how you work.

The story a player should be able to tell: “I went out for a pump, found a broken scanner, fixed it instead of selling it, and used it to chart a wreck I couldn't have worked before.” Every major upgrade should give the player a new option at a wreck, not just a bigger number.

| Keep | Question or remove |
| --- | --- |
| The side-on cutaway, visible tractor pull, bulky cargo and the choice to leave early. Wrecks remember what you took. The ship visibly changes when you fit hardware. | One hull forever; credits as both spending money and a shop unlock; every contract asking for a physical item; mandatory outbound and return scenes; all fitted gear eating cargo space; insurance, crew fatigue, refining and route familiarity all competing for the player's attention on day one. |

No combat tree, open-world flying, random affixes or simulated commodity markets are needed to prove the new loop.

## 2. A voyage

1. **Pick a contract.** Show a reliable job, a different type of work and at most one stretch offer on the board. Each says what counts as success, the biggest risk, operating cost, expected payout and what the current fit cannot do.
2. **Fit for it.** Compare two plausible builds against the chosen contract. Show one blocker at a time and the cheapest real fix: refit, rent, or take an alternate approach.
3. **Work the site.** Scan, pick an approach, use the right tool and act on visible signs of strain. Cargo shape matters for physical recovery, not for every job.
4. **Decide what to leave.** Return early, take a partial payout or risk another room for a tempting find. Only recovered items leave the wreck. Repeat scenery is skippable; meaningful hazards are not.
5. **Settle and refit.** One receipt for client payout, expenses, owned salvage and licence progress. Highlight the next consequential choice. Aim for a first usable salvage action within three minutes and standard jobs of five to nine minutes.

## 3. No skill tree: rank, cash and hardware

**Rank gives permission. Credits pay for the purchase. Hardware gives capabilities.** Earning a promotion does not make your beam stronger. Spending your savings does not relock the shop. A recovered part can be fitted before the shop sells it, if the ship supports it and the job permit allows its use.

| Rank | Cumulative qualifications (initial tuning) | Access |
| --- | --- | --- |
| Deckhand | Start | Patchwork, basic replacement gear, protected local jobs |
| Licensed Salvor | 2 first clears from 2 contract families | Dock Mule or Needle; commercial scanners, tow gear, shields |
| Recovery Specialist | 5 first clears from 3 families including Lift or Blackout | Switchback; industrial and quarantine gear; specialist tenders |
| Fleet Contractor | 9 first clears from 4 families plus a relief tender | Gantry and institutional permits; final Grand Claim |

A full first clear grants one endorsement per authored contract identity. Standard repeats pay money but don't supply endorsements. The board always shows a reachable contract for the next required family, rather than an unexplained progress number. Partial and failed jobs do not take away earned ranks. Retire the current spendable-credit shop threshold and reputation payout bonuses from the redesigned career, not from the live prototype before the new loop works.

### Shipyard: a better ship isn't better at everything

Power is continuous fitting capacity. Cargo is grid cells; hold shape, not just count, changes what will fit. Every hull has an integrated drive and a Tool mount unless noted.

| Hull | Price / rank | Power / hold | Mounts or handling trade-off |
| --- | --- | --- | --- |
| Patchwork | Free / Deckhand | 5 / 12 | One Utility, no Yoke. Cheap to run; narrow hold. |
| Dock Mule | 1,000 cr / Licensed | 7 / 20 | Utility and external Yoke; wide hold. +30 cr typical operating cost, clumsy in narrow sections. |
| Needle | 1,000 cr / Licensed | 6 / 9 | Two Utility mounts; precise pod guidance and tight passages; no heavy Yoke. |
| Switchback | 2,750 cr / Specialist | 9 / 16 | Two Tools, Utility and Yoke. Can bring cutter plus tractor; +60 cr typical operating cost. |
| Gantry | 5,500 cr / Fleet | 11 / 30 | Utility and twin external mounts. Oversized work at +110 cr typical operating cost, poor clearance. |

Own hulls permanently and swap at port at no cost. Save each hull's last fit. Shared storage tracks actual part instances, so swapping cannot clone a part; show when a saved fit's part is mounted elsewhere. Build only Mule and Needle beyond Patchwork in the first slice.

### Equipment you find, refurbish and fit

A gear model defines mount, draw, capability and (only for explicitly bulky fits) hold footprint. An owned instance has an ID and **Serviceable**, **Worn**, or **Offline** condition. Worn runs hotter or takes longer; Offline doesn't pass readiness. Refurbish at a quoted price. Start with one visible field heat gauge; overheat forces a clear cool-down, not hidden damage.

| Gear | Mount / draw | Source or price example | What changes in the field |
| --- | --- | --- | --- |
| Yard Tractor | Tool / 2 | Starter; replacement free | Reliable for local pickups, no assembled engine towing |
| Threadline Scanner | Utility / 2 | Optional find on first job; refurbish 120 cr or buy 280 at Licensed | Distinguish false signals at range and reveal diagnostic panels |
| Rigger's Yoke | Yoke / 3 | 380 cr at Licensed; loan on first tow | Brace and guide an assembled external load; reduces clearance |
| Soft-Capture Collar | Tool / 3 | 300 cr or Rescue reward | Handle fragile pods gently; trades away the tractor |
| Arc Shield | Utility / 2 | 260 cr or worn breaker-site find | Work during a telegraphed electrical pulse |
| Splitter Cutter | Tool / 4 | 650 cr at Specialist or wreck find | Open a new seam; may forfeit intact premiums |
| Guide Drone | Utility / 2 | 480 cr at Specialist | Holds a guide point while the player works elsewhere |
| Heavy Tractor | Tool / 5 | 820 cr at Specialist or recover a frame | Move heavy internal pieces; still needs space or an external tow fit |

Example fits: Patchwork Tractor + Scanner is 4/5 power and trades away the Shield mount. Mule Tractor + Yoke + Shield is 7/7 and excels at an intact lift. Needle Tractor + Shield + Scanner is 6/6, letting it survey a live relay from the short route. The Needle can't buy its way into heavy towing; offer a loaner or another route to career progress.

### Economy, ownership and recovery

Client property is handed over at settlement; the player keeps marked side salvage. Every recovered part can be stored, sold or refurbished; don't make the player process every piece into a second currency. Seed optional finds up front and put the first upgrade in an explicit wreck cradle, not a rare drop. Equivalent shop stock or a loan keeps selling a unique find from trapping the player.

Example: Start at 600 cr. Pump job pays 360 less 100 cost, leaving 860 plus the optional scanner. Refurbish for 120 → 740. Survey pays 480 less 120 → 1,100 and Licensed Salvor. Buy a 1,000 cr Mule → 100. The first tow has a restricted 140 cr expense advance and loan Yoke. Gross 680 less 140 repaid leaves 540 net → 640; buy a 380 cr Yoke → 260. The survey loan means selling the scanner is also viable. Buy a Needle instead, and take Survey/Rescue offers or use a loan tug for the heavy contract.

Reserve the quoted return cost at launch. Lock reward and loot quotes for that sortie. Hull loss means a tow home with no completion bonus and a capped charge. If broke, offer a protected loaner job with no up-front cost or resaleable loan gear. Keep at least one achievable, affordable contract on every board.

## 4. Missions should ask different questions

| Family | Goal and decision | Settlement |
| --- | --- | --- |
| Commissioned Recovery | Bring back a pump. Do you secure its awkward footprint first or investigate the optional scanner in the next bay? | Correct client pump handed over; side gear belongs to you. |
| Survey & Tag | Confirm three genuine signals and transmit the chart. Scanner identifies ghosts; close inspection is slower but always possible on this starter job. | Pay for verified tags, full at three. No cargo. |
| Intact Heavy Lift | Brace, attach and guide an engine through a wide safe route or a shorter live relay lane. Cutting it changes the job to scrap. | Intact at the specified condition earns the premium. |
| Rescue | Identify and cool the live pod, then guide it through a clear aperture. Collar stabilises it; slower in-place support is possible. | Safe transfer or lower-paying in-place handoff. |
| Blackout Repair | Route limited field power between junctions to restart a beacon. Taking one bypass can close another. | Verified beacon online. Optional bypass chart. |
| Debris Clearance | Move obstructions to safe bins in the right order and check the corridor width. | Paid for opening a route, not filling the hold. |
| Controlled Dismantle | Cut seams in order to preserve intact samples while managing support and heat. | Paid per intact sample, full at the required set. |
| Convoy Relief | Guide a crippled vessel through changing safe route nodes, then complete a tow or transmit a relay handoff. | Both routes can fully complete the tender. |

**Same wreck, different work:** In *Signal in the Rafters*, chart a damaged relay and leave with no cargo. In *The Relay's Heart*, return with a yoke, isolate two exits, then choose the wide lane or a risky short pulse window. The survey you did earlier marks the hazard. Variety comes from different verbs and win conditions, not themed copies of the same pickup.

No universal timer. Urgency is contract-specific, predictable and communicated by text plus visual/audio cues. The final Grand Claim links survey, corridor work and recovery at one site, with a refit between phases and two client paths. Completing it ends the career arc, not free play.

## 5. Data and interface rules

- Persist offer ID, seed, client, objective family, target IDs, constraints, prices and stage state. Persist wreck changes separately. Reloading cannot reroll offers or let two active claims promise the same unique target.
- Resolve offers through **Offered → Accepted → In progress → Ready to settle → Settled**. Full, partial and abandoned outcomes use one transactional settlement. Reload/repeat cannot duplicate an item, payout, licence endorsement or reserved fuel. If a named item is lost, surface a real option: partial, an approved substitute, or abandon.
- Put the wreck and what the player is doing in the foreground. The port answers “Can I do this job?” and “What does that fit give up?” Show the full draw, mount and cargo trade-off before purchase. Debrief shows the job outcome, net credits, one gear decision and the next rank condition.
- Preserve the existing play path and save while prototyping. Version the new career; migrate deliberately or reject old data recoverably without overwriting it. Keep touch interaction, reduced motion and the 960×540 landscape target.

## 6. Build order and playable gate

1. **Different work first.** Build three authored jobs on the existing board: pump recovery, survey, intact tow. Reuse wreck cutaway, tractor interaction and packing. Give each family its own success and partial outcome.
2. **Make a find matter.** Add the guaranteed optional scanner, dock keep/sell/refurbish and a visibly shorter survey route. Prove the no-find/loan route. Do not expand the part catalogue yet.
3. **Make rank matter.** Two distinct first clears open Mule and Needle. Preview a hull against real job constraints, buy and switch at the dock, then show the difference on a repeat site.
4. **Tune before adding content.** Try a failed job, a broken part and a cash-short return. Then pick Rescue or Blackout based on which decision players want more of. Defer the rest, including crew progression, complex insurance and refining.

**Acceptance:** At least four of five fresh players make a first pull within three minutes and can explain what their fit changed and how to earn the next licence. Survey completes without carrying cargo. The tow plays as a route and condition problem, not a large pickup. An affordable hull choice appears around jobs two to three without grinding repeats. Both hulls can advance. Repeat settlement cannot duplicate rewards. Check touch and mouse at 960×540 and 1920×1080, and verify every briefing quote against the corresponding receipt.
