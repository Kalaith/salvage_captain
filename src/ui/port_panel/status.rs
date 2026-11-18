//! Thin port status strip; materials live in Service and market copy in its hover hint.

use super::*;
use crate::ui::header::host_controls_inset;

fn log_rect(ctx: &UiContext<'_>) -> Rect {
    Rect::new(menu_rect(ctx).x - 96.0, 4.0, 88.0, 44.0)
}

pub(super) fn menu_rect(ctx: &UiContext<'_>) -> Rect {
    Rect::new(
        ctx.ui.logical_width - 72.0 - host_controls_inset(ctx),
        4.0,
        48.0,
        44.0,
    )
}
pub(super) const TITLE_RECT: Rect = Rect::new(24.0, 4.0, 204.0, 44.0);

pub fn draw_header(ctx: &UiContext<'_>, actions: &mut Vec<UiAction>) {
    draw_rectangle(
        0.0,
        0.0,
        ctx.ui.logical_width,
        HEADER_HEIGHT,
        visual_theme::panel(),
    );
    draw_line(
        0.0,
        HEADER_HEIGHT,
        ctx.ui.logical_width,
        HEADER_HEIGHT,
        1.0,
        visual_theme::cyan_dim(),
    );
    draw_circle(27.0, 26.0, 2.5, visual_theme::safe());
    visual_theme::body(
        &ctx.data.port_ui.title_short,
        Rect::new(38.0, 16.0, 190.0, 24.0),
        20.0,
        visual_theme::text(),
    );
    let hull_max = ctx.session.max_hull_with_modules(ctx.data);
    for (x, width, label, color) in [
        (
            248.0,
            if ctx.compact() { 250.0 } else { 344.0 },
            format!(
                "{} {}",
                ctx.data.port_ui.credits,
                crate::ui::header::grouped_credits(ctx.session.economy.credits)
            ),
            visual_theme::amber(),
        ),
        (
            if ctx.compact() { 516.0 } else { 608.0 },
            132.0,
            format!(
                "FUEL {}/{}",
                ctx.session.economy.fuel,
                ctx.session.max_fuel(ctx.data)
            ),
            visual_theme::cyan(),
        ),
        (
            if ctx.compact() { 648.0 } else { 760.0 },
            132.0,
            format!("HULL {}/{}", ctx.session.hull, hull_max),
            if ctx.session.hull < hull_max {
                visual_theme::warning()
            } else {
                visual_theme::text()
            },
        ),
    ] {
        visual_theme::body(&label, Rect::new(x, 17.0, width, 23.0), 19.0, color);
    }
    let log_label =
        voyage_archive::archive_button_label(ctx.session.voyage_log.len(), ctx.voyage_archive_open);
    let log = log_rect(ctx);
    let menu = menu_rect(ctx);
    if chrome::edge_button(ctx, log, ctx.voyage_archive_open, false) {
        actions.push(UiAction::ToggleVoyageArchive);
    }
    visual_theme::body(
        &log_label,
        Rect::new(log.x + 12.0, 17.0, 76.0, 23.0),
        18.0,
        visual_theme::text(),
    );
    if chrome::edge_button(ctx, menu, false, false) {
        actions.push(UiAction::TogglePause);
    }
    for y in [20.0, 26.0, 32.0] {
        draw_line(
            menu.x + 15.0,
            y,
            menu.x + 33.0,
            y,
            1.5,
            visual_theme::text(),
        );
    }
}
