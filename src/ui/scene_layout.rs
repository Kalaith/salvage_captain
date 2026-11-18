//! Shared scene rectangles for drawing and pointer hit-testing.

use super::{REFERENCE_HEIGHT, REFERENCE_WIDTH};
use macroquad::prelude::*;

#[derive(Debug, Clone, Copy)]
pub struct SalvageLayout {
    pub viewport: Rect,
    pub ship: Rect,
    pub wreck: Rect,
    pub command: Rect,
    pub target_panel: Rect,
    pub power_relay: Rect,
    pub navigation_core: Rect,
    pub engine_assembly: Rect,
    generated_mounts: [Rect; 4],
}

impl SalvageLayout {
    pub(crate) fn command_button(self, column: u8, row: u8) -> Rect {
        let left_width = 162.0;
        let (x, width) = if column == 0 {
            (self.command.x + 12.0, left_width)
        } else {
            (
                self.command.x + 20.0 + left_width,
                self.command.w - 32.0 - left_width,
            )
        };
        Rect::new(x, self.command.y + 31.0 + row as f32 * 62.0, width, 54.0)
    }

    pub fn target_rect(self, target_id: &str) -> Option<Rect> {
        if target_id.starts_with("wreck:") {
            let (_, slot) = target_id.rsplit_once(':')?;
            let index = slot.parse::<usize>().ok()?;
            return self.generated_mounts.get(index).copied();
        }
        match target_id {
            "industrial_battery" | "quantum_lens" | "medical_supplies" | "shield_generator" => {
                Some(self.power_relay)
            }
            "navigation_computer" => Some(self.navigation_core),
            "engine_assembly" | "damaged_reactor" | "experimental_sensor" | "military_crate" => {
                Some(self.engine_assembly)
            }
            "titanium_plating" | "sealed_container" | "trade_crate" => Some(self.navigation_core),
            _ => None,
        }
    }
}

pub fn salvage_layout() -> SalvageLayout {
    salvage_layout_for(vec2(REFERENCE_WIDTH, REFERENCE_HEIGHT))
}

pub(super) fn salvage_layout_for(size: Vec2) -> SalvageLayout {
    let command_y = size.y - 168.0;
    let command_width = 420.0;
    let target_width = (size.x - command_width - 66.0).min(900.0);
    let target_x = size.x - target_width - 28.0;
    // Reserve the fixed control bands. Only the cutaway and its mounts expand.
    let world_top = 188.0;
    let world_height = command_y - world_top - 60.0;
    let scale = vec2(
        size.x / REFERENCE_WIDTH,
        (world_height / 304.0).min(size.x / REFERENCE_WIDTH),
    );
    let top = world_top + (world_height - 304.0 * scale.y) * 0.5;
    let world = |rect: Rect| {
        Rect::new(
            rect.x * scale.x,
            top + (rect.y - world_top) * scale.y,
            rect.w * scale.x,
            rect.h * scale.y,
        )
    };
    SalvageLayout {
        viewport: Rect::new(0.0, 84.0, size.x, size.y - 84.0),
        ship: world(Rect::new(32.0, 282.0, 304.0, 159.0)),
        wreck: world(Rect::new(310.0, 188.0, 928.0, 304.0)),
        command: Rect::new(24.0, command_y, command_width, 152.0),
        target_panel: Rect::new(target_x, command_y, target_width, 152.0),
        power_relay: world(Rect::new(472.0, 300.0, 140.0, 88.0)),
        navigation_core: world(Rect::new(728.0, 280.0, 154.0, 96.0)),
        engine_assembly: world(Rect::new(1010.0, 336.0, 166.0, 96.0)),
        generated_mounts: std::array::from_fn(|index| {
            world(Rect::new(430.0 + index as f32 * 195.0, 310.0, 150.0, 96.0))
        }),
    }
}
