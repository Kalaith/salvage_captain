//! Illustrated wreck choices with one shared preparation inspector.

use super::*;
mod board;
mod card;
pub use board::{BoardAction, BOARD_PAGE_SIZE};
mod details;
mod preparation;
mod selection;
pub use selection::{SelectionAction, WreckSelection};

pub fn draw_site_selection(ctx: &UiContext<'_>, actions: &mut Vec<UiAction>) {
    let blocked = ctx
        .session
        .discovery_block_reason(crate::data::discovery::LeadKind::Local, ctx.data)
        .or_else(|| {
            ctx.session
                .discovery_block_reason(crate::data::discovery::LeadKind::Specialist, ctx.data)
        });
    let message = if ctx.message.is_empty()
        || ctx.message == crate::game::prompts::state_prompt(GameState::SiteSelection)
    {
        blocked.as_deref().unwrap_or("")
    } else {
        ctx.message
    };
    if ctx.feedback_warning {
        notifications::draw_feedback(
            ctx,
            Rect::new(24.0, 80.0, ctx.ui.logical_width - 48.0, 40.0),
        );
    } else if !message.is_empty() {
        visual_theme::body(
            message,
            Rect::new(28.0, 86.0, ctx.ui.logical_width - 56.0, 36.0),
            21.0,
            visual_theme::text_dim(),
        );
    }
    board::draw_toolbar(ctx, actions);
    let selected = ctx.wreck_selection.selected_on_board(ctx.session, ctx.data);
    if selected.is_none() {
        board::draw_empty(ctx);
        return;
    }
    for (index, site) in ctx
        .wreck_selection
        .visible_sites(ctx.session, ctx.data)
        .into_iter()
        .enumerate()
    {
        card::draw(
            ctx,
            actions,
            site,
            board_card(ctx, index),
            selected.is_some_and(|s| s.id == site.id),
        );
    }
    if let Some(site) = selected {
        let top = ctx.ui.logical_height - 304.0;
        visual_theme::surface(Rect::new(24.0, top, ctx.ui.logical_width - 48.0, 284.0));
        with_ui_offset(ctx, vec2(0.0, top - 416.0), |lower| {
            draw_inspector(lower, actions, site);
        });
    }
}

fn draw_inspector(ctx: &UiContext<'_>, actions: &mut Vec<UiAction>, site: &crate::data::SiteData) {
    let right_offset = ctx.ui.logical_width - REFERENCE_WIDTH;
    let middle_offset = right_offset * 0.5;
    if ctx.wreck_selection.details_open || ctx.wreck_selection.archived {
        details::draw(ctx, site);
    } else {
        preparation::draw_contract(ctx, actions, site);
    }
    with_ui_offset(ctx, vec2(middle_offset, 0.0), |middle| {
        if ctx.wreck_selection.details_open || ctx.wreck_selection.archived {
            details::draw_record(middle, site);
        } else {
            preparation::draw(middle, actions, site);
        }
        if !ctx.wreck_selection.archived {
            draw_inspector_toggle(middle, actions);
        }
    });
    with_ui_offset(ctx, vec2(right_offset, 0.0), |right| {
        if ctx.wreck_selection.archived {
            text(
                &ctx.data.discovery.copy.depleted_departure,
                948.0,
                486.0,
                288.0,
                90.0,
                27.0,
                visual_theme::text_dim(),
            );
        } else {
            preparation::draw_departure(right, actions, site);
        }
    });
}

fn draw_inspector_toggle(ctx: &UiContext<'_>, actions: &mut Vec<UiAction>) {
    let copy = &ctx.data.selection_ui;
    let (label, action) = if ctx.wreck_selection.details_open {
        (copy.back.as_str(), SelectionAction::ToggleDetails)
    } else if ctx.wreck_selection.preparation_open {
        (
            copy.close_preparation.as_str(),
            SelectionAction::TogglePreparation,
        )
    } else {
        (copy.details.as_str(), SelectionAction::ToggleDetails)
    };
    let width = preparation_width(ctx);
    if button(
        ctx,
        Rect::new(
            484.0 + width * 0.5,
            428.0,
            width * 0.5 - 8.0,
            preparation::preparation_button_height(ctx),
        ),
        label,
        true,
        ButtonTone::Secondary,
    ) {
        actions.push(UiAction::WreckSelection(action));
    }
}

fn contract_width(ctx: &UiContext<'_>) -> f32 {
    400.0 + ((ctx.ui.logical_width - REFERENCE_WIDTH) * 0.5).min(0.0)
}

fn preparation_width(ctx: &UiContext<'_>) -> f32 {
    440.0 + ((ctx.ui.logical_width - REFERENCE_WIDTH) * 0.5).min(0.0)
}

fn board_card(ctx: &UiContext<'_>, index: usize) -> Rect {
    let width = (ctx.ui.logical_width - 80.0) / 3.0;
    let top = 184.0;
    Rect::new(
        24.0 + index as f32 * (width + 16.0),
        top,
        width,
        ctx.ui.logical_height - 322.0 - top,
    )
}

pub fn card_rect(index: usize) -> Rect {
    Rect::new(24.0 + index as f32 * 416.0, 184.0, 400.0, 214.0)
}

pub fn draw_header(ctx: &UiContext<'_>, actions: &mut Vec<UiAction>) {
    crate::ui::header::draw_standard_header(
        ctx,
        actions,
        "SITES // SC-07",
        "ROUTE PLANNING",
        crate::ui::header::HeaderNavigation {
            label: "PORT",
            action: UiAction::GoToPort,
            enabled: true,
            pause_enabled: true,
        },
    );
}

fn text(value: &str, x: f32, y: f32, width: f32, height: f32, size: f32, color: Color) {
    visual_theme::body(value, Rect::new(x, y, width, height), size, color);
}

fn fuel_required(ctx: &UiContext<'_>, site: &crate::data::SiteData) -> i32 {
    ctx.session
        .departure_fuel_required_with_plan(&site.id, ctx.data, ctx.voyage_plan)
        .unwrap_or(site.fuel_cost)
}
