use macroquad::{math::Vec2, rand};
use rusty_skelform::Armature;

use crate::animator::Anims;

#[derive(Default, serde::Deserialize, Clone)]
#[serde(default)]
pub struct Enemy {
    pub name: String,
    pub skf: String,
    pub speed: f32,
    pub accel: f32,
    pub speed_offset: f32,
    pub jump: f32,
    pub jump_offset: f32,

    #[serde(skip)]
    pub started_landing: bool,
    #[serde(skip)]
    pub facing_right: bool,
    #[serde(skip)]
    pub armature: Armature,
    #[serde(skip)]
    pub pos: Vec2,
    #[serde(skip)]
    pub vel: Vec2,
    #[serde(skip)]
    pub anims: Anims,
}

impl Enemy {
    pub fn init(mut self) -> Enemy {
        self.speed += rand::gen_range(-1., 1.) * self.speed_offset;
        self.jump += rand::gen_range(-1., 1.) * self.jump_offset;
        self
    }
}
