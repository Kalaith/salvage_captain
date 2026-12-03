//! Help overlay and quiet interaction messaging.

use super::*;

pub(super) fn draw_feedback(ctx: &UiContext<'_>, rect: Rect) {
    if ctx.message.is_empty() {
        return;
    }
    panel(rect, visual_theme::panel_soft());
    visual_theme::body(
        ctx.message,
        Rect::new(rect.x + 14.0, rect.y + 4.0, rect.w - 28.0, rect.h - 6.0),
        17.0,
        if ctx.feedback_warning {
            visual_theme::warning()
        } else {
            visual_theme::text()
        },
    );
}

pub fn draw_help(ctx: &UiContext<'_>, actions: &mut Vec<UiAction>) {
    draw_rectangle(
        0.0,
        0.0,
        ctx.ui.logical_width,
        ctx.ui.logical_height,
        visual_theme::with_alpha(visual_theme::space(), 0.88),
    );
    let frame = Rect::new(
        (ctx.ui.logical_width - 836.0) * 0.5,
        (ctx.ui.logical_height - 528.0) * 0.5,
        836.0,
        528.0,
    );
    panel_title(frame, "HELP // TOUCH PATH");
    let copy = match ctx.state {
        GameState::Port => &ctx.data.salvage_ui.help.port,
        GameState::SiteSelection => &ctx.data.salvage_ui.help.selection,
        GameState::Travel | GameState::ReturnTravel => &ctx.data.salvage_ui.help.travel,
        GameState::SalvageWorkspace if ctx.workspace_placement_rotation.is_some() => {
            &ctx.data.salvage_ui.help.placement
        }
        GameState::SalvageWorkspace => &ctx.data.salvage_ui.help.salvage,
        GameState::CargoInventory => &ctx.data.salvage_ui.help.inventory,
        GameState::Results => &ctx.data.salvage_ui.help.results,
        GameState::MainMenu => &ctx.data.salvage_ui.help.port,
    };
    visual_theme::body(
        "CURRENT PHASE",
        Rect::new(frame.x + 42.0, frame.y + 76.0, 250.0, 30.0),
        18.0,
        visual_theme::amber(),
    );
    visual_theme::body(
        copy,
        Rect::new(frame.x + 42.0, frame.y + 122.0, frame.w - 84.0, 300.0),
        20.0,
        visual_theme::text(),
    );
    if button(
        ctx,
        Rect::new(frame.x + 42.0, frame.bottom() - 76.0, 300.0, 48.0),
        &ctx.data.salvage_ui.help.close,
        true,
        ButtonTone::Positive,
    ) {
        actions.push(UiAction::CloseHelp);
    }
}
