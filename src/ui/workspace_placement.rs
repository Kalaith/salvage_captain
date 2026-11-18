//! Touch-accessible hold destination picker over the selected wreck target.

use super::*;

pub(super) fn draw(ctx: &UiContext<'_>, actions: &mut Vec<UiAction>) {
    let Some(target_id) = ctx.workspace_selected_target else {
        return;
    };
    let Some(target) = ctx.data.salvage_objects.get(target_id) else {
        return;
    };
    let rotation = ctx.workspace_placement_rotation.unwrap_or(0);
    draw_rectangle(
        0.0,
        0.0,
        ctx.ui.logical_width,
        ctx.ui.logical_height,
        visual_theme::with_alpha(BLACK, 0.8),
    );
    let offset = ctx.center_offset();
    let shrink = (REFERENCE_HEIGHT - ctx.ui.logical_height).max(0.0);
    with_ui_offset(ctx, vec2(offset.x, offset.y.max(0.0)), |local| {
        draw_sheet(local, target, rotation, shrink, actions);
    });
}

fn draw_sheet(
    ctx: &UiContext<'_>,
    target: &crate::data::SalvageObjectData,
    rotation: u8,
    shrink: f32,
    actions: &mut Vec<UiAction>,
) {
    let frame = Rect::new(166.0, 82.0, 948.0, 624.0 - shrink);
    draw_placement_frame(ctx, target, rotation, frame);
    let grid_bounds = Rect::new(250.0, 236.0, 780.0, 350.0 - shrink);
    draw_ship_grid(ctx, grid_bounds, false, actions);
    with_ui_offset(ctx, vec2(0.0, -shrink), |footer| {
        draw_placement_footer(footer, target, actions);
    });
    draw_placement_ghost(ctx, target, rotation, grid_bounds, actions);
}

fn draw_placement_frame(
    ctx: &UiContext<'_>,
    target: &crate::data::SalvageObjectData,
    rotation: u8,
    frame: Rect,
) {
    let copy = &ctx.data.salvage_ui;
    panel_title(frame, &copy.placement_title);
    visual_theme::body(
        &format!(
            "{}  /  {} x {}",
            target.display_name,
            target.footprint.rotated(rotation).width,
            target.footprint.rotated(rotation).height
        ),
        Rect::new(frame.x + 32.0, frame.y + 52.0, frame.w - 204.0, 40.0),
        24.0,
        visual_theme::text(),
    );
    draw_shape_thumbnail(target.footprint.rotated(rotation), frame);
    visual_theme::body(
        &copy.placement_hint,
        Rect::new(frame.x + 32.0, frame.y + 92.0, frame.w - 64.0, 58.0),
        20.0,
        visual_theme::text_dim(),
    );
}

fn draw_shape_thumbnail(shape: crate::data::Footprint, frame: Rect) {
    let cell = 14.0_f32
        .min(100.0 / shape.width.max(1) as f32)
        .min(38.0 / shape.height.max(1) as f32);
    let sample_origin = vec2(frame.right() - 132.0, frame.y + 52.0);
    for y in 0..shape.height {
        for x in 0..shape.width {
            draw_rectangle(
                sample_origin.x + x as f32 * cell,
                sample_origin.y + y as f32 * cell,
                cell - 2.0,
                cell - 2.0,
                visual_theme::structure_light(),
            );
        }
    }
}

fn draw_placement_ghost(
    ctx: &UiContext<'_>,
    target: &crate::data::SalvageObjectData,
    rotation: u8,
    grid_bounds: Rect,
    actions: &mut Vec<UiAction>,
) {
    let layout = &ctx.session.ship_layout;
    let grid = ship_grid::grid_rect(grid_bounds, layout.width, layout.height);
    let Some(position) =
        ship_grid::cell_at(grid, ctx.pointer.position, layout.width, layout.height)
    else {
        return;
    };
    let valid = ctx
        .session
        .validate_workspace_placement(target.id.as_str(), position, rotation, ctx.data)
        .is_ok();
    let ghost = ship_grid::item_rect(
        grid,
        position,
        target.footprint.rotated(rotation),
        layout.width,
        layout.height,
    );
    let color = if valid {
        visual_theme::safe()
    } else {
        visual_theme::warning()
    };
    draw_rectangle(
        ghost.x,
        ghost.y,
        ghost.w,
        ghost.h,
        visual_theme::with_alpha(color, 0.25),
    );
    draw_rectangle_lines(ghost.x, ghost.y, ghost.w, ghost.h, 3.0, color);
    visual_theme::body(
        if valid {
            &ctx.data.salvage_ui.placement_valid
        } else {
            &ctx.data.salvage_ui.placement_invalid
        },
        Rect::new(700.0, grid_bounds.bottom() + 8.0, 356.0, 44.0),
        17.0,
        color,
    );
    if ctx.interaction_enabled && ctx.pointer.released_on(grid) {
        actions.push(UiAction::PlaceWorkspaceTarget(position));
    }
}

fn draw_placement_footer(
    ctx: &UiContext<'_>,
    target: &crate::data::SalvageObjectData,
    actions: &mut Vec<UiAction>,
) {
    let copy = &ctx.data.salvage_ui;
    visual_theme::body(
        ctx.message,
        Rect::new(222.0, 594.0, 470.0, 38.0),
        18.0,
        if ctx.feedback_warning {
            visual_theme::warning()
        } else {
            visual_theme::amber()
        },
    );
    if button(
        ctx,
        Rect::new(222.0, 639.0, 220.0, 59.0),
        &copy.rotate_placement,
        target.rotatable,
        ButtonTone::Secondary,
    ) {
        actions.push(UiAction::RotateWorkspacePlacement);
    }
    if button(
        ctx,
        Rect::new(504.0, 639.0, 220.0, 59.0),
        &copy.help.open,
        true,
        ButtonTone::Secondary,
    ) {
        actions.push(UiAction::ToggleHelp);
    }
    if button(
        ctx,
        Rect::new(780.0, 639.0, 278.0, 59.0),
        &copy.cancel_placement,
        true,
        ButtonTone::Secondary,
    ) {
        actions.push(UiAction::CancelWorkspacePlacement);
    }
}
