//! Optional cargo inventory: hold layout, capacity, and return controls.

use super::*;
mod manifest;

pub fn draw_inventory(ctx: &UiContext<'_>, actions: &mut Vec<UiAction>) {
    draw_hold(ctx, actions);
    manifest::draw_manifest(ctx, actions);
}

fn draw_hold(ctx: &UiContext<'_>, actions: &mut Vec<UiAction>) {
    let copy = &ctx.data.salvage_ui.inventory_copy;
    let bottom = inventory_bottom(ctx);
    let hold = Rect::new(24.0, 84.0, hold_width(ctx), bottom - 84.0);
    visual_theme::surface(hold);
    visual_theme::body(
        &copy.hold_title,
        Rect::new(44.0, 102.0, 410.0, 32.0),
        26.0,
        visual_theme::text(),
    );
    let capacity = copy
        .capacity
        .replace(
            "{used}",
            &ctx.session.internal_cargo_count(ctx.data, None).to_string(),
        )
        .replace(
            "{capacity}",
            &ctx.session.internal_cargo_capacity().to_string(),
        )
        .replace(
            "{external}",
            &ctx.session.external_cargo_count(ctx.data, None).to_string(),
        )
        .replace(
            "{clamps}",
            &ctx.session.external_capacity(ctx.data).to_string(),
        );
    visual_theme::body(
        &capacity,
        Rect::new(44.0, 144.0, 410.0, 28.0),
        20.0,
        visual_theme::cyan(),
    );
    draw_ship_grid(
        ctx,
        Rect::new(52.0, 186.0, hold.w - 56.0, bottom - 352.0),
        true,
        actions,
    );
    with_ui_offset(ctx, vec2(0.0, bottom - 672.0), |lower| {
        draw_hold_commands(lower, actions);
    });
}

fn draw_hold_commands(ctx: &UiContext<'_>, actions: &mut Vec<UiAction>) {
    let copy = &ctx.data.salvage_ui.inventory_copy;
    if ctx.dragged_item.is_some() {
        visual_theme::body(
            &copy.placing_hint,
            Rect::new(44.0, 508.0, 410.0, 53.0),
            17.0,
            visual_theme::text(),
        );
        if button(
            ctx,
            Rect::new(44.0, 610.0, hold_width(ctx) - 40.0, 59.0),
            &copy.cancel_move,
            true,
            ButtonTone::Secondary,
        ) {
            actions.push(UiAction::CancelDrag);
        }
    } else if !ctx.session.lessons.moved_cargo && ctx.session.inventory_cargo().next().is_some() {
        visual_theme::body(
            &copy.move_hint,
            Rect::new(44.0, 508.0, 410.0, 53.0),
            17.0,
            visual_theme::text_dim(),
        );
    }
    draw_return_controls(ctx, actions);
}

fn draw_return_controls(ctx: &UiContext<'_>, actions: &mut Vec<UiAction>) {
    let copy = &ctx.data.salvage_ui.inventory_copy;
    let risk = ctx
        .session
        .expedition_risk_preview(ctx.data)
        .map_or(0, |risk| risk.danger_score);
    visual_theme::body(
        &copy.return_risk.replace("{risk}", &risk.to_string()),
        Rect::new(44.0, 558.0, 210.0, 28.0),
        20.0,
        danger_color(risk),
    );
    visual_theme::body(
        &copy.return_fuel.replace(
            "{fuel}",
            &ctx.data.config.safe_return_buffer.max(0).to_string(),
        ),
        Rect::new(266.0, 558.0, 188.0, 28.0),
        20.0,
        visual_theme::text_dim(),
    );
    let policy = ctx.session.return_policy().unwrap_or_default();
    let policy_label = copy.policy.replace("{policy}", policy.label());
    if ctx.dragged_item.is_some() {
        visual_theme::body(
            &policy_label,
            Rect::new(44.0, 586.0, 410.0, 24.0),
            18.0,
            visual_theme::text_dim(),
        );
    } else if button(
        ctx,
        Rect::new(44.0, 610.0, hold_width(ctx) - 40.0, 59.0),
        &policy_label,
        true,
        ButtonTone::Secondary,
    ) {
        actions.push(UiAction::CycleReturnPolicy);
    }
}

fn hold_width(ctx: &UiContext<'_>) -> f32 {
    (ctx.ui.logical_width * 0.36).clamp(450.0, 680.0)
}

fn inventory_bottom(ctx: &UiContext<'_>) -> f32 {
    ctx.ui.logical_height - 48.0
}

pub(super) fn draw_grid_label(
    ctx: &UiContext<'_>,
    item: &crate::engine::packing::PlacedItem,
    rect: Rect,
) {
    let label = if item.permanent {
        ctx.data.modules.get(&item.id).map_or_else(
            || short_label(&item.id),
            |module| module.display_name.clone(),
        )
    } else {
        let object_id = item.id.strip_prefix("cargo:").unwrap_or(&item.id);
        ctx.session
            .inventory_cargo()
            .position(|cargo| cargo.object_id == object_id)
            .map_or_else(String::new, |index| (index + 1).to_string())
    };
    if !item.permanent
        && item.id.strip_prefix("cargo:") == ctx.selected_inventory_item
        && ctx.selected_inventory_item.is_some()
    {
        draw_rectangle_lines(
            rect.x + 2.0,
            rect.y + 2.0,
            rect.w - 4.0,
            rect.h - 4.0,
            3.0,
            visual_theme::cyan(),
        );
    }
    visual_theme::body(
        &label,
        Rect::new(rect.x + 6.0, rect.y + 10.0, rect.w - 12.0, rect.h - 16.0),
        if item.permanent { 18.0 } else { 24.0 },
        visual_theme::text(),
    );
}
