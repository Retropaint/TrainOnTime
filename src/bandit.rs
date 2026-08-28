use animator::{Anim, animation_controller};
use player::Player;

use crate::*;

const IDLE: usize = 0;
const BREATH: usize = 1;
const BLINK: usize = 2;
const RUN: usize = 3;
const TURN: usize = 5;
const LAND: usize = 6;
const SQUASH: usize = 7;
const JUMP: usize = 8;
const SHOOT: usize = 9;
const HURT: usize = 10;
const DEAD: usize = 11;
const IDLE1: usize = 12;
const NOTICED: usize = 13;

pub fn run(enemy: &mut Enemy, player: &Player) {
    let rel_pos = player.pos - enemy.pos;
    let ground = 600.;

    animation_controller(&mut enemy.armature, &mut enemy.anims.anims);

    // dead
    if enemy.health <= 0 {
        enemy.anims.set(Anim::new(DEAD, 20, false, true));

        if enemy.pos.y < ground {
            if enemy.vel.y < 10. {
                enemy.vel.y += 0.4;
            }
        } else {
            enemy.vel.y = 0.;
        }

        enemy.pos.y += enemy.vel.y;
        return;
    }

    // chase player
    if enemy.noticed() {
        enemy.facing_right = player.pos.x > enemy.pos.x;
        if enemy.facing_right {
            enemy.vel.x = enemy.speed.min(enemy.vel.x + enemy.accel);
        } else {
            enemy.vel.x = (-enemy.speed).max(enemy.vel.x - enemy.accel);
        }

        if enemy.pos.y < ground {
            // airborne
            if enemy.vel.y < 0. {
                enemy.anims.set(Anim::new(JUMP, 20, false, false));
                enemy.started_landing = true;
            } else {
                enemy.anims.set(Anim::new(LAND, 20, false, false));
            }
        } else {
            // grounded
            enemy.anims.remove(LAND);
            if enemy.vel.x.abs() < 0. {
                enemy.anims.new(Anim::new(IDLE, 10, true, false));
                enemy.anims.new(Anim::new(BREATH, 0, true, false));
                enemy.anims.new(Anim::new(BLINK, 0, true, false));
            }

            if enemy.started_landing {
                enemy.anims.new(Anim::new(SQUASH, 0, false, true));
                enemy.started_landing = false;
            }

            // jump if player is in the air
            if rel_pos.x.abs() < 100. && rel_pos.y.abs() > 100. {
                enemy.vel.y = -enemy.jump;
            }
        }
    }

    if enemy.hurt {
        enemy.anims.new(Anim::new(HURT, 20, false, true));
        let anims = &mut enemy.anims.anims;
        if anims.iter().find(|anim| anim.idx == HURT).unwrap().cycles == 1 {
            enemy.hurt = false;
            enemy.anims.remove(HURT);
        }
    }

    // running animation state
    if enemy.vel.x.abs() > 0. && enemy.vel.y == 0. && !enemy.hurt {
        if enemy.facing_right && enemy.vel.x < 0. {
            enemy.anims.set(Anim::new(TURN, 20, false, true));
        } else if !enemy.facing_right && enemy.vel.x > 0. {
            enemy.anims.set(Anim::new(TURN, 20, false, true));
        } else {
            enemy.anims.set(Anim::new(RUN, 20, true, false));
        }
    }

    if enemy.noticed() {
        // look at player
        let looker = &mut enemy.armature.bones[4];
        looker.pos.x = rel_pos.x * if enemy.facing_right { 1. } else { -1. };
        looker.pos.y = -(rel_pos.y - 350.);
        let looker_pos = looker.pos;

        // flip head when looking the other way
        let bones = &mut enemy.armature.bones;
        let head = bones.iter_mut().find(|bone| bone.name == "Head").unwrap();
        head.scale.y = if looker_pos.x < 0. { -1. } else { 1. };
    } else if enemy.noticed_frames == 0 {
        enemy.anims.set(Anim::new(IDLE1, 0, false, true));
    }

    // enemy will notice player if they step in the same room
    if player.room_index == enemy.room_index && enemy.noticed_frames == -1 {
        enemy.noticed_frames = 0;
        enemy.anims.set(Anim::new(NOTICED, 0, false, true));
        enemy.facing_right = player.pos.x > enemy.pos.x;
        enemy.vel.y = -5.;
    }

    enemy.pos += enemy.vel;

    if enemy.pos.y < ground {
        // airborne
        if enemy.vel.y < 10. {
            enemy.vel.y += 0.4;
        }
    } else {
        // grounded
        enemy.vel.y = 0.;
    }

    if enemy.noticed_frames >= 0 {
        enemy.noticed_frames += 1;
    }
}
