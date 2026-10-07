use macroquad::math::{Rect, Vec2};

use crate::{
    Platform,
    animator::{Anim, animation_controller},
    enemy::Enemy,
    player::Player,
};

pub fn run(chest: &mut Enemy, player: &Player, platforms: &Vec<Platform>) {
    if chest.health == 1 {
        chest.anims.new(Anim::new("Unlocked", 0, false));
        chest.anims.new(Anim::new("Spinning Lock", 0, false));
    } else if chest.health == 0 {
        chest.anims.new(Anim::new("Opening", 0, false));
    }

    // prevent being openable until player is in same room
    chest.notice_player(player, player.pos, "");

    chest.gravity(platforms);
    chest
        .rect
        .move_to([chest.pos.x - 50., chest.pos.y - 50.].into());
    chest.pos += chest.vel;
    animation_controller(&mut chest.armature, &mut chest.anims.anims);
}
