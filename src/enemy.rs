use macroquad::{
    math::{Rect, Vec2},
    rand,
};
use rusty_skelform::Armature;

use crate::*;

#[derive(Default, Clone)]
pub struct Enemy {
    pub name: String,
    pub skf: String,
    pub speed: f32,
    pub accel: f32,
    pub speed_offset: f32,
    pub jump: f32,
    pub jump_offset: f32,
    pub health: u32,
    pub attacking: bool,
    pub attack_frame: u32,
    pub attack_rect: Rect,

    pub started_landing: bool,
    pub hurt: bool,
    pub facing_right: bool,
    pub armature: Armature,
    pub pos: Vec2,
    pub vel: Vec2,
    pub anims: Anims,
    pub noticed_frames: i32,
    pub room_index: i32,

    // when player is dead, enemies will randomly go in either
    // direction to look like they're moving on
    pub player_dead_dir: i32,

    // generates gold once, after death
    pub dead_gold: bool,

    // collision rect.
    // (x, y) - left-top offset
    // (w, h) - rect size
    pub hitbox: Rect,
}

impl Enemy {
    pub fn init(mut self) -> Enemy {
        self.speed += rand::gen_range(-1., 1.) * self.speed_offset;
        self.jump += rand::gen_range(-1., 1.) * self.jump_offset;
        self.facing_right = rand::gen_range(0., 1.) > 0.5;
        self.noticed_frames = -1;
        self
    }
}

pub fn enemy_controller(
    camera: &Vec2,
    player: &mut Player,
    enemies: &mut Vec<Enemy>,
    textures: &HashMap<String, Vec<Texture2D>>,
    cheats: &Cheats,
) {
    // remove dead enemies that are off-screen
    enemies.retain(|enemy| {
        let pos = enemy.pos - *camera;
        !(enemy.health <= 0 && (pos.x < -200. || pos.x > screen_width() + 200.))
    });

    for e in 0..enemies.len() {
        let enemy = &mut enemies[e];

        // process enemy depending on its type
        if enemy.name == "bandit" {
            bandit::run(enemy, player, cheats, camera);
        } else {
            ranger::run(enemy, player, cheats, camera);
        }

        // general enemy stuff
        let scale = 0.25;
        let dir = if enemy.facing_right { 1. } else { -1. };
        let position = Vec2::new(enemy.pos.x - camera.x, enemy.pos.y - camera.y);
        let options = &ConstructOptions {
            position,
            scale: Vec2::new(scale * dir, scale),
            velocity: Vec2::new(enemy.vel.x * dir, -enemy.vel.y),
        };
        construct(&mut enemy.armature, options);
        draw(
            &mut enemy.armature.constructed_bones,
            &enemy.armature.visuals,
            textures.get(&enemy.name).unwrap(),
            &vec![&enemy.armature.styles[0]],
        );
    }
}
