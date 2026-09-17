use std::collections::HashMap;

use macroquad::{
    math::{Rect, Vec2},
    texture::Texture2D,
};
use rusty_skelform_macroquad::load_from_memory;

use crate::enemy::Enemy;

pub fn load_enemies(enemies: &mut Vec<Enemy>, texes: &mut HashMap<String, Vec<Texture2D>>) {
    // bandit
    enemies.push(Enemy::default());
    let bandit = &mut enemies[0];
    let textures;
    (bandit.armature, textures) = load_from_memory(include_bytes!("../assets/bandit.skf"));
    bandit.name = "bandit".to_string();
    bandit.speed = 5.;
    bandit.accel = 0.25;
    bandit.jump = 8.;
    bandit.speed_offset = 2.;
    bandit.jump_offset = 5.;
    bandit.hitbox = Rect::new(-25., -135., 50., 135.);
    bandit.health = 2;
    texes.insert("bandit".to_string(), textures);

    // ranger
    enemies.push(Enemy::default());
    let ranger = &mut enemies[1];
    let textures;
    (ranger.armature, textures) = load_from_memory(include_bytes!("../assets/ranger.skf"));
    ranger.name = "ranger".to_string();
    ranger.speed = 5.;
    ranger.accel = 0.25;
    ranger.jump = 8.;
    ranger.speed_offset = 2.;
    ranger.jump_offset = 5.;
    ranger.hitbox = Rect::new(-25., -135., 50., 135.);
    ranger.health = 2;
    texes.insert("ranger".to_string(), textures);
}
