use macroquad::{
    math::{Rect, Vec2},
    rand,
};
use rusty_skelform::Armature;

use crate::animator::{Anim, Anims};

#[derive(Default, Clone)]
pub struct Enemy {
    pub name: String,
    pub skf: String,
    pub speed: f32,
    pub accel: f32,
    pub speed_offset: f32,
    pub jump: f32,
    pub jump_offset: f32,
    pub center_offset: Vec2,
    pub health: u32,
    pub attacking: bool,
    pub attack_frame: u32,
    pub attack_rect: Rect,

    // generates gold once, after death
    pub dead_gold: bool,

    pub started_landing: bool,
    pub hurt: bool,
    pub facing_right: bool,
    pub armature: Armature,
    pub pos: Vec2,
    pub vel: Vec2,
    pub anims: Anims,
    pub noticed_frames: i32,
    pub room_index: i32,
}

impl Enemy {
    pub fn init(mut self) -> Enemy {
        self.speed += rand::gen_range(-1., 1.) * self.speed_offset;
        self.jump += rand::gen_range(-1., 1.) * self.jump_offset;
        self.noticed_frames = -1;
        self
    }
}
