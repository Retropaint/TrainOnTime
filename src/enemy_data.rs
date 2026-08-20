use std::collections::HashMap;

use macroquad::texture::Texture2D;
use rusty_skelform_macroquad::load_from_memory;

use crate::enemy::Enemy;

pub fn load_enemies(enemies: &mut Vec<Enemy>, texes: &mut HashMap<String, Vec<Texture2D>>) {
    // bandit
    enemies.push(Enemy::default());

    let bandit = &mut enemies[0];
    let mut textures;
    (bandit.armature, textures) = load_from_memory(include_bytes!("../assets/bandit.skf"));
    bandit.name = "bandit".to_string();
    bandit.speed = 5.;
    bandit.accel = 0.25;
    bandit.jump = 10.;
    bandit.speed_offset = 2.;
    bandit.jump_offset = 5.;

    texes.insert("bandit".to_string(), textures);
}
