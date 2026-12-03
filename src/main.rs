//! Salvage Captain entry point and capture-aware window setup.

use macroquad::prelude::*;
use macroquad_toolkit::capture;
use macroquad_toolkit::menu::{self, PauseAction};
use macroquad_toolkit::settings::SettingsFeatures;

use salvage_captain::game::Game;

fn window_conf() -> Conf {
    capture::capture_window_conf("SALVAGE_CAPTAIN", "Salvage Captain", 1920, 1080)
}

#[macroquad::main(window_conf)]
async fn main() {
    menu::install(
        "salvage_captain",
        SettingsFeatures {
            fullscreen: true,
            effects: true,
            ..Default::default()
        },
    );
    if capture::capture_requested("SALVAGE_CAPTAIN") {
        set_fullscreen(false);
    }
    menu::set_pause_actions(&[
        PauseAction {
            id: "save",
            label: "Save (at port)",
        },
        PauseAction {
            id: "load",
            label: "Load",
        },
        PauseAction {
            id: "help",
            label: "Help",
        },
    ]);
    let mut game = Game::new().await;
    if let Some(configs) = capture::CaptureConfig::all_from_env("SALVAGE_CAPTAIN") {
        for config in configs {
            game.begin_capture_scene(&config.scene);
            capture::run_capture_once(&config, |dt| frame(&mut game, dt)).await;
        }
        return;
    }

    let mut analytics = macroquad_toolkit::analytics::GameAnalytics::start(
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/analytics.json")),
        env!("CARGO_PKG_VERSION"),
        true,
        option_env!("WEBHATCHERY_ANALYTICS_SOURCE"),
    )
    .await;

    loop {
        frame(&mut game, get_frame_time().min(0.1));
        analytics.observe_run(game.analytics_run_state());
        analytics.update(game.analytics_playing() && !menu::is_open());
        next_frame().await;
    }
}

/// One frame of the game under the shared menu.
fn frame(game: &mut Game, dt: f32) {
    menu::set_in_game(game.in_game());
    if menu::begin_frame() {
        game.frame(dt);
        menu::end_frame();
    }
    while let Some(event) = menu::take_event() {
        game.handle_menu(event);
    }
}
