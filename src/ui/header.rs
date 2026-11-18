//! Shared telemetry, operation, and footer chrome for every game screen.

use super::*;

// The generated WebGL host places its fullscreen exit over the top-right corner.
pub(crate) fn host_controls_inset(ctx: &UiContext<'_>) -> f32 {
    if cfg!(target_arch = "wasm32") {
        104.0 / ctx.ui.scale
    } else {
        0.0
    }
}

pub(super) fn draw_header(ctx: &UiContext<'_>, actions: &mut Vec<UiAction>) {
    let screen = active_screen(ctx);
    if matches!(screen, GameState::Travel | GameState::ReturnTravel) {
        transit::draw_header(ctx, actions);
        return;
    }
    if screen == GameState::SiteSelection {
        site_cards::draw_header(ctx, actions);
        return;
    }
    if screen == GameState::SalvageWorkspace {
        draw_salvage_header(ctx, actions);
        return;
    }
    if screen == GameState::Port {
        port_panel::draw_header(ctx, actions);
        return;
    }
    let (title, status, nav_label, nav_action) = match screen {
        GameState::SiteSelection => (
            "SITES // SC-07",
            "ROUTE PLANNING",
            "PORT",
            UiAction::GoToPort,
        ),
        GameState::Travel => (
            "TRANSIT // SC-07",
            "ROUTE ACTIVE",
            "PORT",
            UiAction::GoToPort,
        ),
        GameState::ReturnTravel => ("RETURN // SC-07", "DOCKING RUN", "PORT", UiAction::GoToPort),
        GameState::SalvageWorkspace => (
            "WORKSPACE // SC-07",
            "SALVAGE ACTIVE",
            "LOG",
            UiAction::ToggleWorkspaceLog,
        ),
        GameState::CargoInventory => (
            "INVENTORY",
            "SECURED CARGO",
            "",
            UiAction::ReturnToWorkspace,
        ),
        GameState::Results => (
            "DEBRIEF // SC-07",
            "RETURN RESOLVED",
            "PORT",
            UiAction::GoToPort,
        ),
        _ => (
            "SALVAGE // SC-07",
            "SYSTEM READY",
            "PORT",
            UiAction::GoToPort,
        ),
    };
    draw_standard_header(
        ctx,
        actions,
        title,
        status,
        HeaderNavigation {
            label: nav_label,
            action: nav_action,
            enabled: true,
            pause_enabled: true,
        },
    );
}

pub(crate) struct HeaderNavigation<'a> {
    pub label: &'a str,
    pub action: UiAction,
    pub enabled: bool,
    pub pause_enabled: bool,
}

pub(crate) fn draw_menu_header(ctx: &UiContext<'_>) {
    panel(
        Rect::new(0.0, 0.0, ctx.ui.logical_width, 68.0),
        visual_theme::panel(),
    );
    visual_theme::body(
        "SALVAGE CAPTAIN",
        Rect::new(28.0, 10.0, 360.0, 27.0),
        23.0,
        visual_theme::text(),
    );
    visual_theme::body(
        "COMMAND DECK",
        Rect::new(42.0, 38.0, 240.0, 23.0),
        17.0,
        visual_theme::safe(),
    );
}

/// The standard 68 px telemetry bar; the port owns its compact variant.
pub(crate) fn draw_standard_header(
    ctx: &UiContext<'_>,
    actions: &mut Vec<UiAction>,
    title: &str,
    status: &str,
    nav: HeaderNavigation<'_>,
) {
    panel(
        Rect::new(0.0, 0.0, ctx.ui.logical_width, 68.0),
        visual_theme::panel(),
    );
    let title_x = if nav.label.is_empty() { 28.0 } else { 124.0 };
    visual_theme::body(
        title,
        Rect::new(title_x, 10.0, 218.0, 27.0),
        21.0,
        visual_theme::text(),
    );
    draw_circle(title_x + 4.0, 48.0, 3.0, visual_theme::safe());
    visual_theme::body(
        status,
        Rect::new(title_x + 14.0, 38.0, 204.0, 23.0),
        17.0,
        visual_theme::safe(),
    );
    draw_resources(ctx);
    if !nav.label.is_empty()
        && button(
            ctx,
            Rect::new(24.0, 12.0, 86.0, 44.0),
            nav.label,
            nav.enabled,
            ButtonTone::Secondary,
        )
    {
        actions.push(nav.action.clone());
    }
    if nav.pause_enabled {
        draw_menu_button(ctx, actions);
    }
}

fn draw_menu_button(ctx: &UiContext<'_>, actions: &mut Vec<UiAction>) {
    let rect = Rect::new(
        ctx.ui.logical_width - 82.0 - host_controls_inset(ctx),
        12.0,
        54.0,
        44.0,
    );
    if button(ctx, rect, "", true, ButtonTone::Secondary) {
        actions.push(UiAction::TogglePause);
    }
    for y in [25.0, 34.0, 43.0] {
        draw_line(
            rect.x + 16.0,
            y,
            rect.x + 38.0,
            y,
            2.0,
            visual_theme::text(),
        );
    }
}

fn draw_resources(ctx: &UiContext<'_>) {
    let resources = [
        (
            364.0,
            258.0,
            ctx.data.port_ui.credits.as_str(),
            grouped_credits(ctx.session.economy.credits),
            visual_theme::amber(),
        ),
        (
            642.0,
            96.0,
            ctx.data.port_ui.fuel.as_str(),
            format!(
                "{}/{}",
                ctx.session.economy.fuel,
                ctx.session.max_fuel(ctx.data)
            ),
            visual_theme::cyan(),
        ),
        (
            754.0,
            94.0,
            ctx.data.selection_ui.hull.as_str(),
            format!(
                "{}/{}",
                ctx.session.hull,
                ctx.session.max_hull_with_modules(ctx.data)
            ),
            if ctx.session.hull < ctx.session.max_hull_with_modules(ctx.data) {
                visual_theme::warning()
            } else {
                visual_theme::text()
            },
        ),
        (
            864.0,
            90.0,
            ctx.data.selection_ui.cargo.as_str(),
            format!(
                "{}/{}",
                ctx.session.internal_cargo_count(ctx.data, None),
                ctx.session.internal_cargo_capacity()
            ),
            visual_theme::text(),
        ),
        (
            970.0,
            108.0,
            ctx.data.selection_ui.clamps.as_str(),
            format!(
                "{}/{}",
                ctx.session.external_cargo_count(ctx.data, None),
                ctx.session.external_capacity(ctx.data)
            ),
            visual_theme::text_dim(),
        ),
    ];
    let resource_start = 364.0;
    let menu_left = ctx.ui.logical_width - 82.0 - host_controls_inset(ctx);
    let fit = ((menu_left - 12.0 - resource_start) / 714.0).min(1.0);
    for (start, span, label, value, color) in resources {
        let x = resource_start + (start - resource_start) * fit;
        let width = span * fit;
        draw_line(
            x - 14.0,
            13.0,
            x - 14.0,
            55.0,
            1.0,
            visual_theme::structure(),
        );
        visual_theme::body(
            label,
            Rect::new(x, 9.0, width, 22.0),
            17.0,
            visual_theme::text_dim(),
        );
        visual_theme::body(&value, Rect::new(x, 34.0, width, 28.0), 22.0, color);
    }
}

pub(crate) fn grouped_credits(value: i64) -> String {
    let digits = value.to_string();
    let mut result = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) && digit != '-' {
            result.push(',');
        }
        result.push(digit);
    }
    result
}

fn active_screen(ctx: &UiContext<'_>) -> GameState {
    if ctx.state == GameState::Pause {
        ctx.resume_state
    } else {
        ctx.state
    }
}

pub(super) fn draw_footer(ctx: &UiContext<'_>) {
    notifications::draw_feedback(
        ctx,
        Rect::new(
            24.0,
            ctx.ui.logical_height - 44.0,
            ctx.ui.logical_width - 48.0,
            38.0,
        ),
    );
}

fn draw_salvage_header(ctx: &UiContext<'_>, actions: &mut Vec<UiAction>) {
    panel(
        Rect::new(0.0, 0.0, ctx.ui.logical_width, 68.0),
        visual_theme::panel(),
    );
    visual_theme::body(
        "WORKSPACE",
        Rect::new(28.0, 10.0, 210.0, 27.0),
        23.0,
        visual_theme::text(),
    );
    draw_circle(32.0, 48.0, 3.0, visual_theme::safe());
    visual_theme::body(
        "SALVAGE ACTIVE",
        Rect::new(42.0, 38.0, 185.0, 23.0),
        17.0,
        visual_theme::safe(),
    );
    draw_salvage_resources(ctx);
    if button(
        ctx,
        Rect::new(
            ctx.ui.logical_width - 170.0 - host_controls_inset(ctx),
            12.0,
            74.0,
            44.0,
        ),
        "LOG",
        true,
        ButtonTone::Secondary,
    ) {
        actions.push(UiAction::ToggleWorkspaceLog);
    }
    draw_menu_button(ctx, actions);
}

fn draw_salvage_resources(ctx: &UiContext<'_>) {
    let (power, power_capacity) = ctx.session.workspace_energy().unwrap_or((0, 0));
    let cargo = ctx.session.internal_cargo_count(ctx.data, None);
    let cargo_capacity = ctx.session.internal_cargo_capacity();
    let clamps = ctx.session.external_cargo_count(ctx.data, None);
    let clamp_capacity = ctx.session.external_capacity(ctx.data);
    let resources = [
        (
            246.0,
            130.0,
            format!(
                "FUEL {}/{}",
                ctx.session.economy.fuel,
                ctx.session.max_fuel(ctx.data)
            ),
            visual_theme::cyan(),
        ),
        (
            390.0,
            130.0,
            format!(
                "HULL {}/{}",
                ctx.session.hull,
                ctx.session.max_hull_with_modules(ctx.data)
            ),
            if ctx.session.hull < ctx.session.max_hull_with_modules(ctx.data) {
                visual_theme::warning()
            } else {
                visual_theme::text()
            },
        ),
        (
            534.0,
            160.0,
            format!("POWER {power}/{power_capacity}"),
            if power <= 1 {
                visual_theme::warning()
            } else {
                visual_theme::text()
            },
        ),
        (
            706.0,
            120.0,
            format!("HOLD {cargo}/{cargo_capacity}"),
            visual_theme::text(),
        ),
        (
            838.0,
            120.0,
            format!("CLAMP {clamps}/{clamp_capacity}"),
            visual_theme::text_dim(),
        ),
    ];
    let fit = ((ctx.ui.logical_width - 190.0 - host_controls_inset(ctx) - 246.0) / 712.0).min(1.0);
    for (start, span, label, color) in resources {
        let x = 246.0 + (start - 246.0) * fit;
        let width = span * fit;
        draw_line(
            x - 12.0,
            13.0,
            x - 12.0,
            55.0,
            1.0,
            visual_theme::structure(),
        );
        visual_theme::body(&label, Rect::new(x, 23.0, width, 28.0), 17.0, color);
    }
}
