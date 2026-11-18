//! Selectable cargo rows with one shared action set for the selected item.

use super::*;
use crate::state::CargoItem;
use crate::ui::decision_panel::navigation::{ManifestPage, PAGE_SIZE};

pub(super) fn draw_manifest(ctx: &UiContext<'_>, actions: &mut Vec<UiAction>) {
    let copy = &ctx.data.salvage_ui.inventory_copy;
    let bottom = inventory_bottom(ctx);
    let width = manifest_width(ctx);
    visual_theme::surface(Rect::new(
        manifest_left(ctx) - 20.0,
        84.0,
        width + 40.0,
        bottom - 84.0,
    ));
    visual_theme::body(
        &copy.cargo_title,
        Rect::new(manifest_left(ctx), 102.0, 320.0, 40.0),
        26.0,
        visual_theme::text(),
    );
    let count = ctx.session.inventory_cargo().count();
    let page = ctx.manifest_page.current(count);
    if count == 0 {
        visual_theme::body(
            &copy.empty,
            Rect::new(manifest_left(ctx) + 20.0, 272.0, width - 40.0, 40.0),
            30.0,
            visual_theme::text(),
        );
        visual_theme::body(
            &copy.empty_hint,
            Rect::new(manifest_left(ctx) + 20.0, 322.0, width - 60.0, 60.0),
            21.0,
            visual_theme::text_dim(),
        );
    } else {
        for (index, cargo) in ctx
            .session
            .inventory_cargo()
            .enumerate()
            .skip(page * PAGE_SIZE)
            .take(PAGE_SIZE)
        {
            draw_cargo_card(ctx, cargo, index, actions);
        }
    }
    if count > 0 {
        let visible = (count - page * PAGE_SIZE).min(PAGE_SIZE);
        let rows_end = 152.0 + visible as f32 * row_step(ctx);
        with_ui_offset(ctx, vec2(0.0, rows_end + 8.0 - 454.0), |lower| {
            draw_cargo_actions(lower, actions);
            draw_pagination(lower, actions, count);
        });
    }
    with_ui_offset(ctx, vec2(0.0, bottom - 672.0), |lower| {
        draw_navigation(lower, actions);
    });
}

fn manifest_left(ctx: &UiContext<'_>) -> f32 {
    hold_width(ctx) + 66.0
}

fn manifest_width(ctx: &UiContext<'_>) -> f32 {
    ctx.ui.logical_width - manifest_left(ctx) - 44.0
}

fn row_step(ctx: &UiContext<'_>) -> f32 {
    ((inventory_bottom(ctx) - 378.0) / PAGE_SIZE as f32).min(102.0)
}

fn draw_cargo_card(
    ctx: &UiContext<'_>,
    cargo: &CargoItem,
    index: usize,
    actions: &mut Vec<UiAction>,
) {
    let Some(object) = ctx.data.salvage_objects.get(&cargo.object_id) else {
        return;
    };
    let copy = &ctx.data.salvage_ui.inventory_copy;
    let step = row_step(ctx);
    let rect = Rect::new(
        manifest_left(ctx),
        152.0 + (index % PAGE_SIZE) as f32 * step,
        manifest_width(ctx),
        step - 6.0,
    );
    let selected = ctx.selected_inventory_item == Some(cargo.object_id.as_str());
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, visual_theme::panel_soft());
    if selected {
        draw_rectangle(rect.x, rect.y, 4.0, rect.h, visual_theme::cyan());
        draw_rectangle_lines(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            1.0,
            visual_theme::cyan_dim(),
        );
    }
    if ctx.interaction_enabled && ctx.dragged_item.is_none() && ctx.pointer.released_on(rect) {
        actions.push(UiAction::SelectInventoryItem(cargo.object_id.clone()));
    }
    let name = if object.workspace_name.is_empty() {
        &object.display_name
    } else {
        &object.workspace_name
    };
    visual_theme::body(
        &(index + 1).to_string(),
        Rect::new(rect.x + 14.0, rect.y + 14.0, 32.0, 32.0),
        24.0,
        visual_theme::amber(),
    );
    visual_theme::body(
        name,
        Rect::new(rect.x + 54.0, rect.y + 10.0, rect.w - 242.0, 30.0),
        24.0,
        visual_theme::text(),
    );
    let objective = ctx
        .session
        .expedition
        .as_ref()
        .filter(|expedition| expedition.contract_accepted)
        .and_then(|expedition| ctx.data.sites.get(&expedition.site_id))
        .and_then(|site| site.contract_target.as_deref())
        == Some(cargo.object_id.as_str());
    if objective {
        visual_theme::body(
            &copy.objective,
            Rect::new(rect.right() - 180.0, rect.y + 12.0, 166.0, 28.0),
            20.0,
            visual_theme::amber(),
        );
    }
    let rotation = if selected {
        ctx.inventory_move_rotation.unwrap_or(cargo.rotation)
    } else {
        cargo.rotation
    };
    let shape = object.footprint.rotated(rotation);
    let value = ctx
        .session
        .market_quote(&cargo.object_id, ctx.data)
        .map_or(object.sale_value, |quote| quote.sale_value);
    let detail = copy
        .value
        .replace("{value}", &value.to_string())
        .replace("{width}", &shape.width.to_string())
        .replace("{height}", &shape.height.to_string());
    let status = if cargo.status == CargoStatus::Pending {
        &copy.unplaced
    } else {
        &copy.secured
    };
    visual_theme::body(
        &format!("{detail}  /  {status}"),
        Rect::new(rect.x + 54.0, rect.y + 38.0, rect.w - 68.0, 26.0),
        19.0,
        visual_theme::text_dim(),
    );
}

fn draw_cargo_actions(ctx: &UiContext<'_>, actions: &mut Vec<UiAction>) {
    let Some((index, cargo)) = ctx
        .session
        .inventory_cargo()
        .enumerate()
        .find(|(_, cargo)| Some(cargo.object_id.as_str()) == ctx.selected_inventory_item)
    else {
        return;
    };
    let copy = &ctx.data.salvage_ui.inventory_copy;
    let moving = ctx.dragged_item.is_some();
    visual_theme::body(
        &copy.selected.replace("{number}", &(index + 1).to_string()),
        Rect::new(manifest_left(ctx), 454.0, manifest_width(ctx), 32.0),
        20.0,
        visual_theme::cyan(),
    );
    let rotatable = ctx
        .data
        .salvage_objects
        .get(&cargo.object_id)
        .is_some_and(|object| object.rotatable);
    let button_step = ((manifest_width(ctx) + 12.0) / 3.0).min(244.0);
    for (column, label, enabled, tone, action) in [
        (
            0,
            &copy.move_item,
            !moving,
            ButtonTone::Secondary,
            UiAction::BeginDrag(cargo.object_id.clone()),
        ),
        (
            1,
            &copy.rotate_item,
            rotatable,
            ButtonTone::Secondary,
            UiAction::Rotate(cargo.object_id.clone()),
        ),
        (
            2,
            &copy.discard_item,
            !moving,
            ButtonTone::Warning,
            UiAction::Discard(cargo.object_id.clone()),
        ),
    ] {
        if button(
            ctx,
            Rect::new(
                manifest_left(ctx) + column as f32 * button_step,
                489.0,
                button_step - 12.0,
                54.0,
            ),
            label,
            enabled,
            tone,
        ) {
            actions.push(action);
        }
    }
}

fn draw_pagination(ctx: &UiContext<'_>, actions: &mut Vec<UiAction>, count: usize) {
    let pages = ManifestPage::page_count(count);
    if pages <= 1 {
        return;
    }
    let copy = &ctx.data.salvage_ui.inventory_copy;
    let page = ctx.manifest_page.current(count);
    let label = copy
        .page
        .replace("{page}", &(page + 1).to_string())
        .replace("{pages}", &pages.to_string());
    visual_theme::body(
        &label,
        Rect::new(ctx.ui.logical_width - 210.0, 562.0, 166.0, 30.0),
        21.0,
        visual_theme::text_dim(),
    );
    for (next, x, label, enabled) in [
        (false, manifest_left(ctx), &copy.previous, page > 0),
        (
            true,
            manifest_left(ctx) + 172.0,
            &copy.next,
            page + 1 < pages,
        ),
    ] {
        if button(
            ctx,
            Rect::new(x, 551.0, 160.0, 54.0),
            label,
            enabled && ctx.dragged_item.is_none(),
            ButtonTone::Secondary,
        ) {
            actions.push(UiAction::ManifestPage(next));
        }
    }
}

fn draw_navigation(ctx: &UiContext<'_>, actions: &mut Vec<UiAction>) {
    let copy = &ctx.data.salvage_ui;
    let pending = ctx.session.pending_count();
    if pending > 0 {
        visual_theme::body(
            &copy.inventory_copy.pending_hint,
            Rect::new(
                ctx.ui.logical_width - 360.0,
                99.0 - inventory_bottom(ctx) + 672.0,
                316.0,
                49.0,
            ),
            17.0,
            visual_theme::amber(),
        );
    }
    if button(
        ctx,
        Rect::new(manifest_left(ctx), 615.0, 240.0, 54.0),
        &copy.back_to_wreck,
        ctx.dragged_item.is_none(),
        ButtonTone::Secondary,
    ) {
        actions.push(UiAction::ReturnToWorkspace);
    }
    let (label, action, tone) = if pending > 0 {
        (
            &copy.inventory_copy.leave_pending,
            UiAction::LeaveAll,
            ButtonTone::Warning,
        )
    } else {
        (
            &copy.return_with_haul,
            UiAction::ReturnWithHaul,
            ButtonTone::Positive,
        )
    };
    if button(
        ctx,
        Rect::new(ctx.ui.logical_width - 304.0, 615.0, 260.0, 54.0),
        label,
        ctx.dragged_item.is_none(),
        tone,
    ) {
        actions.push(action);
    }
}
