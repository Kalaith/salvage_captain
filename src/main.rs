//! Salvage Captain entry point and capture-aware window setup.

use macroquad::prelude::*;
use macroquad_toolkit::capture;

use salvage_captain::game::Game;

fn window_conf() -> Conf {
    capture::capture_window_conf("SALVAGE_CAPTAIN", "Salvage Captain", 1920, 1080)
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = Game::new().await;
    if let Some(configs) = capture::CaptureConfig::all_from_env("SALVAGE_CAPTAIN") {
        for config in configs {
            game.begin_capture_scene(&config.scene);
            capture::run_capture_once(&config, |dt| {
                game.frame(dt);
            })
            .await;
        }
        return;
    }

    loop {
        let dt = get_frame_time().min(0.1);
        game.frame(dt);
        if game.exit_requested() {
            break;
        }
        next_frame().await;
    }
}
