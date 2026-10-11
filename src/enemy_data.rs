use std::collections::HashMap;

use macroquad::{
    math::{Rect, Vec2},
    texture::Texture2D,
};
use rusty_skelform_macroquad::load_from_memory;

use crate::enemy::Enemy;

pub fn load_enemies(enemies: &mut Vec<Enemy>, texes: &mut HashMap<String, Vec<Texture2D>>) {
    // start of enemies

    // bandit
    enemies.push(Enemy::default());
    let bandit = &mut enemies[0];
    let textures;
    (bandit.armature, textures) = load_from_memory(include_bytes!("../assets/bandit.skf"));
    bandit.name = "bandit".to_string();
    bandit.speed = 6.;
    bandit.accel = 0.25;
    bandit.jump = 8.;
    bandit.speed_offset = 2.;
    bandit.jump_offset = 5.;
    bandit.rect = Rect::new(-25., -135., 50., 135.);
    bandit.health = 2;
    bandit.dead_gold_max = 1;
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
    ranger.rect = Rect::new(-25., -135., 50., 135.);
    ranger.health = 2;
    ranger.dead_gold_max = 1;
    texes.insert("ranger".to_string(), textures);

    // end of enemies
    // start of chests

    // chest (basic)
    enemies.push(Enemy::default());
    let chest = &mut enemies[2];
    let textures;
    (chest.armature, textures) = load_from_memory(include_bytes!("../assets/chest.skf"));
    chest.name = "chest".to_string();
    chest.rect = Rect::new(0., 0., 100., 50.);
    chest.health = 2;
    chest.facing_right = false;
    chest.is_static = true;
    chest.dead_gold_max = 2;
    chest.dead_gold_max = 6;
    texes.insert("chest".to_string(), textures);
}
