use macroquad::{
    color::{BLACK, WHITE},
    input::is_key_pressed,
    math::{Rect, Vec2},
    text::{Font, draw_text_ex},
};

use crate::{
    Platform,
    animator::{Anim, animation_controller},
    enemy::Enemy,
    player::Player,
};

pub fn run(chest: &mut Enemy, player: &Player, platforms: &Vec<Platform>, font: &Font) {
    if chest.health == 1 {
        chest.anims.new(Anim::new("Unlocked", 0, false));
        chest.anims.new(Anim::new("Spinning Lock", 0, false));
    } else if chest.health == 0 {
        chest.anims.new(Anim::new("Opening", 0, false));
    }

    // prevent being openable until player is in same room
    chest.notice_player(player, player.pos, "");

    chest.gravity(platforms);
    let pos = chest.pos;
    chest.rect.move_to([pos.x - 50., pos.y - 50.].into());
    chest.pos += chest.vel;
    animation_controller(&mut chest.armature, &mut chest.anims.anims);

    // if player is close to chest...
    if player.rect.intersect(chest.rect) != None {
        // press E to open it (if unlocked)
        if is_key_pressed(macroquad::input::KeyCode::E) && chest.health == 1 {
            chest.health = 0;
        }

        // show help text
        if chest.health > 0 {
            let x;
            let str;
            if chest.health == 2 {
                x = 800. / 2.;
                str = "Shoot the lock to remove it!"
            } else {
                x = 700. / 2.;
                str = "Press E to open this chest!"
            };
            crate::text(str, x, 600. / 2., 28, WHITE, BLACK, font);
        }
    }
}
