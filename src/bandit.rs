use animator::{Anim, animation_controller};
use player::Player;

use crate::*;

const IDLE: &str = "Idle";
const BREATH: &str = "Breath";
const BLINK: &str = "Blink";
const RUN: &str = "Running";
const TURN: &str = "Turning";
const LAND: &str = "Landing";
const SQUASH: &str = "Squash";
const JUMP: &str = "Jumping";
const ATTACK: &str = "Attacking";
const HURT: &str = "Hurt";
const DEAD: &str = "Dead";
const IDLE1: &str = "Idle1";
const NOTICED: &str = "Noticed";

pub fn run(
    enemy: &mut Enemy,
    player: &mut Player,
    cheats: &Cheats,
    platforms: &Vec<Platform>,
    camera: &Vec2,
) {
    // pick a random direction if player is dead
    if player.life <= 0 && enemy.player_dead_dir == 0 {
        enemy.player_dead_dir = if rand::gen_range(0., 1.) > 0.5 { -1 } else { 1 };
    }

    // enemy will target player if they're alive
    let target = if player.life <= 0 {
        Vec2::new(999999. * enemy.player_dead_dir as f32, 0.)
    } else {
        player.pos
    };
    let relative_pos = target - enemy.pos;

    animation_controller(&mut enemy.armature, &mut enemy.anims.anims);

    enemy.gravity(platforms);

    // dead
    if enemy.health <= 0 {
        enemy.anims.set(Anim::new(DEAD, 0, false));

        enemy.vel.x = 0.;
        enemy.pos.y += enemy.vel.y;
        return;
    }

    if !enemy.attacking {
        // chase player
        if enemy.noticed_frames >= 20 {
            enemy.chase_player(target, IDLE, BREATH, BLINK);
        }
        enemy.move_anim_controller(TURN, RUN);
        enemy.attack_player_check(Vec2::new(150., 200.), relative_pos, ATTACK, 90);
    } else {
        // attacking player
        let anims = &enemy.anims.anims;
        let attack_anim = anims.iter().find(|anim| anim.name == ATTACK);
        if attack_anim != None {
            if attack_anim.unwrap().cycles == 1 {
                enemy.attacking = false;
                enemy.anims.clear();
            }

            let active_frame = 15;

            // lunge toward player
            if enemy.attack_frame == active_frame {
                let left = if enemy.facing_right { 1. } else { -1. };
                enemy.vel.x = 12. * left;
                enemy.vel.y = -5.;

                // jump if player is above
                if relative_pos.y.abs() > 0. {
                    enemy.vel.y = -8.;
                }
            }

            go_to_zero(&mut enemy.vel.x, 0.2);

            // create attack rect, and hurt player if touching
            let pos = Vec2::new(enemy.pos.x, enemy.pos.y);
            let range = 70.;
            let left = if enemy.facing_right { 0. } else { range };
            let attack_rect = Rect::new(pos.x - left, pos.y - 100., range, 100.);
            if attack_rect.intersect(player.rect) != None && enemy.attack_frame >= active_frame {
                player.hurt(enemy.pos, 1);
            }

            if cheats.debug.active && enemy.attack_frame > active_frame {
                let col = Color::new(1., 0., 0., 1.);
                let pos = attack_rect.point() - *camera;
                draw_rectangle_lines(pos.x, pos.y, attack_rect.w, attack_rect.h, 5., col);
            }
        }
    }

    if enemy.hurt {
        enemy.hurt_controller(HURT);
    }

    if enemy.noticed_frames != -1 {
        enemy.look_at_player(relative_pos, 4, "Head");
    } else {
        enemy.anims.set(Anim::new(IDLE1, 0, true));
    }

    enemy.notice_player(player, target, NOTICED);

    enemy.pos += enemy.vel;

    enemy
        .rect
        .move_to([enemy.pos.x - 25., enemy.pos.y - 135.].into());

    if enemy.noticed_frames >= 0 {
        enemy.noticed_frames += 1;
    }
    enemy.attack_frame += 1;
}
