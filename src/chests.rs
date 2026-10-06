use macroquad::math::{Rect, Vec2};

use crate::enemy::Enemy;

pub fn run(chest: &mut Enemy) {
    chest
        .rect
        .move_to([chest.pos.x - 50., chest.pos.y - 30.].into());
}
