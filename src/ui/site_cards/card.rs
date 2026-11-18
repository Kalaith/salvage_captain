//! Quiet cards keep only the information needed to compare wrecks.

use super::*;

pub(super) fn draw(
    ctx: &UiContext<'_>,
    actions: &mut Vec<UiAction>,
    site: &crate::data::SiteData,
    rect: Rect,
    selected: bool,
) {
    visual_theme::surface(rect);
    let accent = if selected {
        visual_theme::cyan()
    } else {
        visual_theme::structure()
    };
    draw_rectangle(rect.x, rect.bottom() - 3.0, rect.w, 3.0, accent);
    if selected {
        draw_rectangle(rect.x, rect.y, rect.w, 3.0, accent);
    }
    draw_illustration(site, rect);
    draw_lifecycle(ctx, site, rect);
    let copy = &ctx.data.selection_ui;
    text(
        &site.display_name,
        rect.x + 18.0,
        (rect.bottom() - 112.0).max(rect.y + 26.0),
        rect.w - 34.0,
        35.0,
        23.0,
        visual_theme::text(),
    );
    text(
        &format!(
            "{} {}%",
            copy.danger,
            details::site_departure_danger(site, ctx.session, ctx.data, ctx.voyage_plan)
        ),
        rect.x + 18.0,
        rect.bottom() - 68.0,
        rect.w * 0.5 - 22.0,
        30.0,
        23.0,
        danger_color(details::site_departure_danger(
            site,
            ctx.session,
            ctx.data,
            ctx.voyage_plan,
        )),
    );
    text(
        &format!("{} {}", copy.fuel, fuel_required(ctx, site)),
        rect.center().x,
        rect.bottom() - 68.0,
        rect.w * 0.5 - 14.0,
        30.0,
        23.0,
        if ctx.session.economy.fuel < fuel_required(ctx, site) {
            visual_theme::warning()
        } else {
            visual_theme::text()
        },
    );
    let readiness = ctx.session.wreck_readiness(site, ctx.data);
    text(
        &readiness.label(ctx.data),
        rect.x + 18.0,
        rect.bottom() - 34.0,
        rect.w - 34.0,
        33.0,
        18.0,
        if readiness.remaining > 0 && readiness.accessible == 0 {
            visual_theme::warning()
        } else {
            visual_theme::text_dim()
        },
    );
    // The complete card is one touch target; release semantics match toolkit buttons.
    if ctx.interaction_enabled && ctx.pointer.released_on(rect) {
        actions.push(UiAction::WreckSelection(SelectionAction::Select(
            site.id.clone(),
        )));
    }
    text(
        if selected {
            &copy.selected
        } else {
            &copy.select
        },
        rect.right() - 126.0,
        rect.y + 6.0,
        118.0,
        25.0,
        18.0,
        if selected {
            accent
        } else {
            visual_theme::text_dim()
        },
    );
}

fn draw_illustration(site: &crate::data::SiteData, rect: Rect) {
    // A dark field, distant stars and loose fragments separate hull depth from the UI.
    let art_height = rect.h - 145.0;
    if art_height < 22.0 {
        return;
    }
    for index in 0..18 {
        let x = rect.x + 14.0 + ((index * 83 + 17) as f32).rem_euclid(rect.w - 28.0);
        let y = rect.y + 32.0 + ((index * 31) as f32).rem_euclid(art_height);
        draw_circle(x, y, 1.0, visual_theme::structure_light());
    }
    let hull_width = (rect.w - 48.0).min(art_height * 4.0);
    let hull_height = art_height.min(hull_width * 0.46);
    let hull = Rect::new(
        rect.center().x - hull_width * 0.5,
        rect.y + 32.0 + (art_height - hull_height) * 0.5,
        hull_width,
        hull_height,
    );
    wreck_silhouette::draw_wreck(hull, &site.visual_theme);
    draw_rectangle(
        rect.x + 22.0,
        hull.bottom() - 7.0,
        12.0,
        7.0,
        visual_theme::structure(),
    );
}

fn draw_lifecycle(ctx: &UiContext<'_>, site: &crate::data::SiteData, rect: Rect) {
    let status = ctx.session.site_recovery_status(&site.id, ctx.data);
    let copy = &ctx.data.discovery.copy;
    let lifecycle = if status.remaining_targets == 0 {
        copy.depleted.clone()
    } else if status.explored_sections > 0 || status.recovered_targets > 0 {
        copy.partial
            .replace("{remaining}", &status.remaining_targets.to_string())
    } else {
        copy.unexplored.clone()
    };
    text(
        &lifecycle,
        rect.x + 18.0,
        rect.y + 6.0,
        rect.w - 150.0,
        24.0,
        18.0,
        visual_theme::cyan(),
    );
}
