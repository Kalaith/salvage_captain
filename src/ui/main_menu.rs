//! Front door for a fresh career, saved checkpoint, or in-memory voyage.

use super::*;

pub(crate) fn load_title_art() -> Option<Texture2D> {
    match macroquad_toolkit::assets::decode_texture_bytes(
        include_bytes!("../../assets/art/title_scene.jpg"),
        FilterMode::Linear,
        None,
    ) {
        Ok(texture) => Some(texture),
        Err(error) => {
            warn!("Could not decode Salvage Captain title artwork: {error}");
            None
        }
    }
}

pub fn draw_main_menu(ctx: &UiContext<'_>, actions: &mut Vec<UiAction>) {
    draw_backdrop(ctx);
    let x = (ctx.size().x * 0.074).clamp(65.0, 150.0);
    let y = ctx.size().y * 0.5 - 238.0;
    draw_rectangle(x, y, 43.0, 3.0, visual_theme::amber());
    visual_theme::body(
        "SALVAGE",
        Rect::new(x, y + 18.0, 470.0, 85.0),
        79.0,
        visual_theme::text(),
    );
    visual_theme::body(
        "CAPTAIN",
        Rect::new(x, y + 91.0, 470.0, 85.0),
        79.0,
        visual_theme::text(),
    );
    visual_theme::body(
        "A small ship. A big wreck. Your call.",
        Rect::new(x, y + 185.0, 440.0, 34.0),
        23.0,
        visual_theme::text(),
    );
    draw_choices(ctx, actions, vec2(x, y + 244.0));
}

fn draw_backdrop(ctx: &UiContext<'_>) {
    let Some(art) = ctx.title_art else {
        visual_theme::draw_space_field(ctx.size(), 0.0);
        return;
    };
    let size = ctx.size();
    let source = art.size();
    let scale = (size.x / source.x).max(size.y / source.y);
    let drawn = source * scale;
    draw_texture_ex(
        art,
        (size.x - drawn.x) * 0.5,
        (size.y - drawn.y) * 0.5,
        WHITE,
        DrawTextureParams {
            dest_size: Some(drawn),
            ..Default::default()
        },
    );
    let shade = size.x * 0.62;
    const STRIPS: usize = 64;
    let step = shade / STRIPS as f32;
    for i in 0..STRIPS {
        let alpha = 0.86 * (1.0 - i as f32 / STRIPS as f32).powi(2);
        draw_rectangle(
            i as f32 * step,
            0.0,
            step,
            size.y,
            visual_theme::with_alpha(visual_theme::space(), alpha),
        );
    }
}

fn draw_choices(ctx: &UiContext<'_>, actions: &mut Vec<UiAction>, origin: Vec2) {
    let row = |y, w| Rect::new(origin.x, origin.y + y, w, 50.0);
    let has_live_run = ctx.resume_state != GameState::MainMenu;
    let (primary, primary_action) = if has_live_run {
        ("CONTINUE RUN", UiAction::ContinueGame)
    } else if ctx.save_exists {
        ("LOAD CHECKPOINT", UiAction::Load)
    } else {
        ("NEW CAREER", UiAction::NewGame)
    };
    if button(ctx, row(0.0, 360.0), primary, true, ButtonTone::Positive) {
        actions.push(primary_action);
    }

    let mut offset = 62.0;
    if has_live_run || ctx.save_exists {
        if button(
            ctx,
            row(offset, 360.0),
            "NEW CAREER",
            true,
            ButtonTone::Secondary,
        ) {
            actions.push(UiAction::NewGame);
        }
        offset += 62.0;
    }
    if has_live_run && ctx.save_exists {
        if button(
            ctx,
            row(offset, 360.0),
            "LOAD CHECKPOINT",
            true,
            ButtonTone::Secondary,
        ) {
            actions.push(UiAction::Load);
        }
        offset += 62.0;
    }
    if button(
        ctx,
        row(offset, 172.0),
        "SETTINGS",
        true,
        ButtonTone::Secondary,
    ) {
        actions.push(UiAction::OpenSettings);
    }
    #[cfg(not(target_arch = "wasm32"))]
    if button(
        ctx,
        Rect::new(origin.x + 188.0, origin.y + offset, 172.0, 50.0),
        "EXIT GAME",
        true,
        ButtonTone::Secondary,
    ) {
        actions.push(UiAction::ExitGame);
    }
    if ctx.feedback_warning {
        notifications::draw_feedback(
            ctx,
            Rect::new(origin.x, origin.y + offset + 62.0, 450.0, 68.0),
        );
    }
}
