//! Shared contract, preparation controls and a single departure action.

use super::*;
use crate::data::selection_ui::SelectionUiCopy;

pub(super) fn draw(ctx: &UiContext<'_>, actions: &mut Vec<UiAction>, site: &crate::data::SiteData) {
    if !ctx.wreck_selection.preparation_open {
        draw_collapsed_summary(ctx, actions, site);
        return;
    }
    draw_open_controls(ctx, actions, site);
}

fn draw_collapsed_summary(
    ctx: &UiContext<'_>,
    actions: &mut Vec<UiAction>,
    site: &crate::data::SiteData,
) {
    let copy = &ctx.data.selection_ui;
    if button(
        ctx,
        Rect::new(
            476.0,
            428.0,
            preparation_width(ctx) * 0.5 - 8.0,
            preparation_button_height(ctx),
        ),
        &copy.preparation,
        true,
        ButtonTone::Secondary,
    ) {
        actions.push(UiAction::WreckSelection(SelectionAction::TogglePreparation));
    }
    text(
        &format!(
            "{}: {}  ·  {}: {}",
            copy.plan,
            ctx.voyage_plan.label(),
            copy.crew,
            ctx.session.crew_role().short_label()
        ),
        476.0,
        494.0,
        preparation_width(ctx),
        30.0,
        20.0,
        visual_theme::text(),
    );
    text(
        if ctx.session.reconnaissance_level(&site.id) > 0 {
            &copy.intel_active
        } else {
            &copy.intel_standard
        },
        476.0,
        532.0,
        preparation_width(ctx),
        30.0,
        19.0,
        visual_theme::text_dim(),
    );
    let is_tired = ctx.session.crew_fatigue() > 0;
    if ctx.session.lessons.opened_preparation && !is_tired {
        return;
    }
    text(
        if is_tired {
            &copy.tired
        } else {
            &copy.preparation_hint
        },
        476.0,
        570.0,
        preparation_width(ctx),
        64.0,
        18.0,
        if is_tired {
            visual_theme::warning()
        } else {
            visual_theme::text_dim()
        },
    );
}

fn draw_open_controls(
    ctx: &UiContext<'_>,
    actions: &mut Vec<UiAction>,
    site: &crate::data::SiteData,
) {
    let copy = &ctx.data.selection_ui;
    text(
        &copy.preparation,
        476.0,
        434.0,
        210.0,
        34.0,
        27.0,
        visual_theme::text(),
    );
    let compact = ctx.compact();
    for (row, label, action) in [
        (
            0,
            format!("{}: {}", copy.plan, ctx.voyage_plan.label()),
            UiAction::CycleVoyagePlan,
        ),
        (
            1,
            format!("{}: {}", copy.crew, ctx.session.crew_role().short_label()),
            UiAction::CycleCrew,
        ),
    ] {
        let rect = if compact {
            Rect::new(
                476.0 + row as f32 * (preparation_width(ctx) * 0.5 + 4.0),
                496.0,
                preparation_width(ctx) * 0.5 - 4.0,
                59.0,
            )
        } else {
            Rect::new(
                476.0,
                486.0 + row as f32 * 56.0,
                preparation_width(ctx),
                44.0,
            )
        };
        if button(ctx, rect, &label, true, ButtonTone::Secondary) {
            actions.push(action);
        }
    }
    let quote = ctx.session.reconnaissance_quote(&site.id, ctx.data);
    let label = quote.as_ref().map_or_else(
        || copy.intel_max.clone(),
        |quote| format!("{} · ¢{}", copy.intel, quote.cost),
    );
    let intel_rect = if compact {
        Rect::new(476.0, 566.0, preparation_width(ctx) * 0.5 - 4.0, 59.0)
    } else {
        Rect::new(476.0, 598.0, 212.0, 44.0)
    };
    if button(
        ctx,
        intel_rect,
        &label,
        ctx.session.can_buy_reconnaissance(&site.id, ctx.data),
        ButtonTone::Secondary,
    ) {
        actions.push(UiAction::BuyReconnaissance(site.id.clone()));
    }
    draw_insurance_control(ctx, actions, site);
    text(
        if ctx.session.crew_fatigue() > 0 {
            &copy.tired
        } else {
            ctx.voyage_plan.description()
        },
        476.0,
        if compact { 634.0 } else { 654.0 },
        preparation_width(ctx),
        if compact { 54.0 } else { 30.0 },
        18.0,
        if ctx.session.crew_fatigue() > 0 {
            visual_theme::warning()
        } else {
            visual_theme::text_dim()
        },
    );
}

pub(super) fn draw_contract(
    ctx: &UiContext<'_>,
    actions: &mut Vec<UiAction>,
    site: &crate::data::SiteData,
) {
    let copy = &ctx.data.selection_ui;
    let private_haul = ctx.wreck_selection.private_haul;
    draw_contract_heading(ctx, copy, private_haul);
    let progress = ctx.session.site_progress.get(&site.id);
    let completed = progress.is_some_and(|p| p.contract_completed);
    let failed = progress.is_some_and(|p| p.contract_failed);
    if private_haul {
        draw_private_contract(ctx, copy);
    } else if completed || failed || site.contract_target.is_none() {
        draw_contract_status(ctx, copy, completed, failed);
    } else {
        draw_active_contract(ctx, copy, site);
    }
    draw_private_toggle(ctx, actions);
}

fn draw_contract_heading(ctx: &UiContext<'_>, copy: &SelectionUiCopy, private_haul: bool) {
    text(
        if private_haul {
            &copy.private_haul
        } else {
            &copy.contract
        },
        44.0,
        425.0,
        contract_width(ctx),
        36.0,
        28.0,
        visual_theme::text(),
    );
}

fn draw_private_contract(ctx: &UiContext<'_>, copy: &SelectionUiCopy) {
    text(
        &copy.private_hint,
        44.0,
        486.0,
        contract_width(ctx),
        110.0,
        24.0,
        visual_theme::text_dim(),
    );
}

fn draw_contract_status(
    ctx: &UiContext<'_>,
    copy: &SelectionUiCopy,
    completed: bool,
    failed: bool,
) {
    let status = if completed {
        &copy.completed
    } else if failed {
        &copy.failed
    } else {
        &copy.no_contract
    };
    text(
        status,
        44.0,
        486.0,
        contract_width(ctx),
        45.0,
        24.0,
        visual_theme::text(),
    );
    text(
        &copy.no_contract,
        44.0,
        542.0,
        contract_width(ctx),
        70.0,
        22.0,
        visual_theme::text_dim(),
    );
}

fn draw_active_contract(ctx: &UiContext<'_>, copy: &SelectionUiCopy, site: &crate::data::SiteData) {
    let readiness = ctx.session.wreck_readiness(site, ctx.data);
    let target = site
        .contract_target
        .as_deref()
        .and_then(|id| ctx.data.salvage_objects.get(id));
    if let Some(target) = target {
        text(
            &target.display_name,
            44.0,
            461.0,
            contract_width(ctx),
            38.0,
            22.0,
            visual_theme::text(),
        );
    }
    text(
        if readiness.contract_accessible {
            &site.contract_brief
        } else if readiness.accessible == 0 {
            &ctx.data.discovery.copy.no_access_hint
        } else {
            &ctx.data.discovery.copy.contract_blocked
        },
        44.0,
        498.0,
        contract_width(ctx),
        56.0,
        18.0,
        if readiness.contract_accessible {
            visual_theme::text_dim()
        } else {
            visual_theme::warning()
        },
    );
    text(
        &ctx.data
            .discovery
            .copy
            .requirements
            .replace("{equipment}", &ctx.session.wreck_equipment(site, ctx.data)),
        44.0,
        552.0,
        contract_width(ctx),
        49.0,
        17.0,
        visual_theme::text_dim(),
    );
    text(
        &format!(
            "{} ¢{}",
            copy.contract_reward,
            site.contract_reward
                + ctx.session.contract_reward_bonus(site.contract_reward)
                + ctx.session.next_contract_streak_bonus()
        ),
        44.0,
        609.0,
        contract_width(ctx),
        24.0,
        18.0,
        visual_theme::text(),
    );
}

fn draw_private_toggle(ctx: &UiContext<'_>, actions: &mut Vec<UiAction>) {
    let copy = &ctx.data.selection_ui;
    let label = format!(
        "{}: {}",
        copy.private_haul,
        if ctx.wreck_selection.private_haul {
            &copy.on
        } else {
            &copy.off
        }
    );
    if button(
        ctx,
        Rect::new(
            44.0,
            640.0,
            contract_width(ctx),
            preparation_button_height(ctx),
        ),
        &label,
        true,
        ButtonTone::Secondary,
    ) {
        actions.push(UiAction::WreckSelection(SelectionAction::TogglePrivate));
    }
}

pub(super) fn draw_departure(
    ctx: &UiContext<'_>,
    actions: &mut Vec<UiAction>,
    site: &crate::data::SiteData,
) {
    let copy = &ctx.data.selection_ui;
    let can_depart = ctx
        .session
        .can_depart_with_plan(&site.id, ctx.data, ctx.voyage_plan);
    let insured = ctx.wreck_selection.insured;
    let readiness = ctx.session.wreck_readiness(site, ctx.data);
    let can_pay = !insured
        || ctx
            .session
            .can_depart_insured_with_plan(&site.id, ctx.data, ctx.voyage_plan);
    let shortage;
    let status = if ctx.session.wreck_depleted(&site.id, ctx.data) {
        &ctx.data.discovery.copy.depleted_departure
    } else if !can_depart && ctx.session.economy.fuel < fuel_required(ctx, site) {
        shortage = copy.fuel_short.replace(
            "{fuel}",
            &(fuel_required(ctx, site) - ctx.session.economy.fuel).to_string(),
        );
        &shortage
    } else if !can_pay {
        let needed = ctx
            .session
            .insurance_quote_with_plan(&site.id, ctx.data, ctx.voyage_plan)
            .map_or(0, |quote| {
                quote.premium.saturating_sub(ctx.session.economy.credits)
            });
        shortage = copy.credits_short.replace("{credits}", &needed.to_string());
        &shortage
    } else if readiness.accessible == 0 {
        &ctx.data.discovery.copy.wasted_trip
    } else if ctx.wreck_selection.details_open && ctx.session.crew_fatigue() > 0 {
        &copy.tired
    } else {
        &copy.ready
    };
    text(
        status,
        948.0,
        434.0,
        288.0,
        44.0,
        22.0,
        if can_depart
            && can_pay
            && readiness.accessible > 0
            && !(ctx.wreck_selection.details_open && ctx.session.crew_fatigue() > 0)
        {
            visual_theme::text()
        } else {
            visual_theme::warning()
        },
    );
    draw_insurance_status(ctx, site);
    draw_fuel(ctx, site);
    if button(
        ctx,
        Rect::new(948.0, 640.0, 288.0, preparation_button_height(ctx)),
        &copy.depart,
        can_depart && can_pay,
        ButtonTone::Primary,
    ) {
        actions.push(ctx.wreck_selection.departure_to(&site.id));
    }
}

pub(super) fn preparation_button_height(ctx: &UiContext<'_>) -> f32 {
    if ctx.compact() {
        59.0
    } else {
        46.0
    }
}

fn draw_fuel(ctx: &UiContext<'_>, site: &crate::data::SiteData) {
    let copy = &ctx.data.selection_ui;
    let trip = ctx
        .session
        .effective_fuel_cost_with_plan(&site.id, ctx.data, ctx.voyage_plan)
        .unwrap_or(site.fuel_cost);
    let fuel = copy
        .fuel_hint
        .replace("{trip}", &trip.to_string())
        .replace("{required}", &fuel_required(ctx, site).to_string());
    text(
        &fuel,
        948.0,
        566.0,
        288.0,
        68.0,
        20.0,
        visual_theme::text_dim(),
    );
}

fn draw_insurance_control(
    ctx: &UiContext<'_>,
    actions: &mut Vec<UiAction>,
    site: &crate::data::SiteData,
) {
    let copy = &ctx.data.selection_ui;
    let label = format!(
        "{}: {}",
        copy.cover,
        if ctx.wreck_selection.insured {
            &copy.on
        } else {
            &copy.off
        }
    );
    let compact = ctx.compact();
    if button(
        ctx,
        if compact {
            Rect::new(
                480.0 + preparation_width(ctx) * 0.5,
                566.0,
                preparation_width(ctx) * 0.5 - 4.0,
                59.0,
            )
        } else {
            Rect::new(700.0, 598.0, 216.0, 44.0)
        },
        &label,
        !ctx.wreck_selection.private_haul
            && ctx
                .session
                .insurance_quote_with_plan(&site.id, ctx.data, ctx.voyage_plan)
                .is_some(),
        ButtonTone::Secondary,
    ) {
        actions.push(UiAction::WreckSelection(SelectionAction::ToggleInsurance));
    }
}

fn draw_insurance_status(ctx: &UiContext<'_>, site: &crate::data::SiteData) {
    let copy = &ctx.data.selection_ui;
    let quote = ctx
        .session
        .insurance_quote_with_plan(&site.id, ctx.data, ctx.voyage_plan);
    let label = if ctx.wreck_selection.insured {
        format!(
            "{} · ¢{}",
            copy.cover_on,
            quote.as_ref().map_or(0, |q| q.premium)
        )
    } else {
        format!("{} · ¢0", copy.cover_off)
    };
    text(
        &label,
        948.0,
        486.0,
        288.0,
        36.0,
        23.0,
        visual_theme::text(),
    );
    let hint = if ctx.wreck_selection.private_haul {
        copy.coverage_unavailable.clone()
    } else if !ctx.wreck_selection.insured {
        copy.cover_off_hint.clone()
    } else {
        copy.cover_hint.replace(
            "{percent}",
            &ctx.data.config.insurance.coverage_percent.to_string(),
        )
    };
    text(
        &hint,
        948.0,
        528.0,
        288.0,
        52.0,
        20.0,
        visual_theme::text_dim(),
    );
}
