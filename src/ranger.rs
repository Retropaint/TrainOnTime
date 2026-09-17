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

pub fn run(enemy: &mut Enemy, player: &mut Player, cheats: &Cheats, camera: &Vec2) {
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
    let rel_pos = target - enemy.pos;

    animation_controller(&mut enemy.armature, &mut enemy.anims.anims);

    if enemy.pos.y < GROUND {
        // airborne
        if enemy.vel.y < 10. {
            enemy.vel.y += 0.4;
        }
    } else {
        // grounded
        enemy.vel.y = 0.;
    }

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
            enemy.facing_right = target.x > enemy.pos.x;
            if enemy.facing_right {
                enemy.vel.x = enemy.speed.min(enemy.vel.x + enemy.accel);
            } else {
                enemy.vel.x = (-enemy.speed).max(enemy.vel.x - enemy.accel);
            }

            if enemy.pos.y < GROUND {
                // airborne
                if enemy.vel.y < 0. {
                    enemy.anims.set(Anim::new(JUMP, 20, false));
                    enemy.started_landing = true;
                } else {
                    enemy.anims.set(Anim::new(LAND, 20, false));
                }
            } else {
                // grounded
                enemy.anims.remove(LAND);
                if enemy.vel.x.abs() < 0. {
                    enemy.anims.new(Anim::new(IDLE, 10, true));
                    enemy.anims.new(Anim::new(BREATH, 0, true));
                    enemy.anims.new(Anim::new(BLINK, 0, true));
                }

                if enemy.started_landing {
                    enemy.anims.new(Anim::new(SQUASH, 0, false));
                    enemy.started_landing = false;
                }

                // jump if player is in the air
                if rel_pos.x.abs() < 200. && rel_pos.y.abs() > 100. {
                    //enemy.vel.y = -enemy.jump;
                }
            }
        }

        // running animation state
        if enemy.vel.x.abs() > 0. && enemy.vel.y == 0. {
            if enemy.facing_right && enemy.vel.x < 0. {
                enemy.anims.new(Anim::new(TURN, 20, false));
            } else if !enemy.facing_right && enemy.vel.x > 0. {
                enemy.anims.new(Anim::new(TURN, 20, false));
            } else {
                enemy.anims.new(Anim::new(RUN, 20, true));
            }
        }

        // attack player if close enough
        if rel_pos.x.abs() < 250. && !enemy.hurt && enemy.noticed_frames > 60 {
            enemy.attacking = true;
            enemy.attack_frame = 0;
            enemy.anims.set(Anim::new(ATTACK, 5, false));
            enemy.vel.x = 0.;
        }
    } else {
        // attacking player
        let anims = &enemy.anims.anims;
        let attack_anim = anims.iter().find(|anim| anim.name == ATTACK);
        if attack_anim != None {
            if attack_anim.unwrap().cycles == 1 {
                enemy.attacking = false;
                enemy.anims.clear();
            }

            // create attack rect, and hurt player if touching
            let pos = Vec2::new(enemy.pos.x - camera.x, enemy.pos.y - camera.y);
            let left = if enemy.facing_right { 0. } else { 100. };
            let attack_rect = Rect::new(pos.x - left, pos.y - 100., 100., 100.);
            if attack_rect.intersect(player.rect) != None && enemy.attack_frame > 20 {
                player.hurt(enemy.pos, 1);
            }

            if cheats.debug.active {
                draw_rectangle_lines(
                    attack_rect.x,
                    attack_rect.y,
                    attack_rect.w,
                    attack_rect.h,
                    5.,
                    Color::new(1., 0., 0., 1.),
                );
            }
        }
    }

    if enemy.hurt {
        // stop attacking
        if enemy.attacking {
            enemy.anims.clear();
            enemy.attacking = false;
        }

        enemy.anims.new(Anim::new(HURT, 20, false));
        let anims = &mut enemy.anims.anims;
        if anims.iter().find(|anim| anim.name == HURT).unwrap().cycles == 1 {
            enemy.hurt = false;
            enemy.anims.remove(HURT);
        }
    }

    if enemy.noticed_frames != -1 {
        // look at player
        let looker = &mut enemy.armature.bones[5];
        looker.pos.x = rel_pos.x * if enemy.facing_right { 1. } else { -1. };
        looker.pos.y = -(rel_pos.y - 340.);
        let looker_pos = looker.pos;

        // flip head when looking the other way
        let bones = &mut enemy.armature.bones;
        let head = bones.iter_mut().find(|bone| bone.name == "Head").unwrap();
        head.scale.y = if looker_pos.x < 0. { -1. } else { 1. };
    } else {
        enemy.anims.set(Anim::new(IDLE1, 0, true));
    }

    // enemy will notice player if they step in the same room
    if player.room_index == enemy.room_index && enemy.noticed_frames == -1 {
        enemy.noticed_frames = 0;
        enemy.anims.set(Anim::new(NOTICED, 0, false));
        enemy.facing_right = target.x > enemy.pos.x;
        enemy.vel.y = -5.;
    }

    enemy.pos += enemy.vel;

    if enemy.noticed_frames >= 0 {
        enemy.noticed_frames += 1;
    }
    enemy.attack_frame += 1;
}
