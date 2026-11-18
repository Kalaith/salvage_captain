//! Shared flight composition and deterministic motion independent of rendering.

use crate::ui::{REFERENCE_HEIGHT, REFERENCE_WIDTH};
use macroquad::prelude::*;

#[derive(Clone, Copy)]
pub struct TransitLayout {
    pub ship: Rect,
    pub destination: Rect,
    pub summary: Rect,
    pub commands: Rect,
    pub primary: Rect,
    pub details: Rect,
}

pub fn transit_layout(progress: f32, reduced_motion: bool) -> TransitLayout {
    transit_layout_for(
        vec2(REFERENCE_WIDTH, REFERENCE_HEIGHT),
        progress,
        reduced_motion,
    )
}

pub(super) fn transit_layout_for(size: Vec2, progress: f32, reduced_motion: bool) -> TransitLayout {
    let approach = if reduced_motion {
        1.0
    } else {
        approach_distance(progress)
    };
    let extra_height = size.y - REFERENCE_HEIGHT;
    let width_ratio = size.x / REFERENCE_WIDTH;
    let command = vec2(size.x - 400.0, size.y - 146.0);
    TransitLayout {
        ship: Rect::new(
            216.0 * width_ratio,
            298.0 + extra_height * 0.6,
            470.0,
            246.0,
        ),
        destination: Rect::new(
            (1230.0 - approach * 486.0) * width_ratio,
            254.0 - approach * 48.0 + extra_height * 0.4,
            340.0 + approach * 340.0,
            218.0 + approach * 124.0,
        ),
        summary: Rect::new(24.0, command.y, command.x - 40.0, 126.0),
        commands: Rect::new(command.x, command.y, 372.0, 126.0),
        primary: Rect::new(command.x + 18.0, command.y + 16.0, 336.0, 48.0),
        details: Rect::new(command.x + 18.0, command.y + 74.0, 336.0, 44.0),
    }
}

pub fn approach_distance(progress: f32) -> f32 {
    let bounded = progress.clamp(0.0, 1.0);
    bounded * (2.0 - bounded)
}

pub fn scenery_offset(progress: f32, layer: usize, reduced_motion: bool) -> f32 {
    if reduced_motion {
        0.0
    } else {
        approach_distance(progress) * (120.0 + layer as f32 * 340.0)
    }
}
