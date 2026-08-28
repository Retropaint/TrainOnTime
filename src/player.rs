use crate::*;
use animator::{Anim, Anims, animation_controller};
use macroquad::{
    audio::{Sound, play_sound_once},
    prelude::*,
};
use rusty_skelform::{Animation, Armature};
use rusty_skelform_macroquad::{ConstructOptions, animate, construct, draw, load_from_memory};
use std::collections::HashMap;

const IDLE: usize = 0;
const BREATH: usize = 1;
const BLINK: usize = 2;
const RUN: usize = 3;
const TURN: usize = 5;
const LAND: usize = 6;
const SQUASH: usize = 7;
const JUMP: usize = 8;
const SHOOT: usize = 9;

#[derive(Default)]
pub struct Player {
    pub pos: Vec2,
    pub facing_right: bool,
    pub anim_time: u32,
    pub rect: Rect,
    pub debugging: bool,
    pub shot_snd: Option<Sound>,
    pub cocking_snd: Option<Sound>,
    pub shot_frame: u32,
    pub room_index: i32,

    // animation states
    pub armature: Armature,
    pub textures: Vec<Texture2D>,
    pub anims: Anims,
    pub started_running: bool, // after first running cycle, smooth frames need to be off
    pub started_landing: bool, // reset anim_time when starting to land

    // movement
    pub accel: f32,
    pub max_speed: f32,
    pub vel: Vec2,
    pub jump: f32,

    pub shot: bool,
}

pub fn init(player: &mut Player) {
    *player = Player {
        pos: Vec2::new(0., 600.),
        accel: 0.3,
        max_speed: 6.,
        jump: 12.,
        ..Default::default()
    };
    player.anim_time = 0;

    (player.armature, player.textures) = load_from_memory(include_bytes!("../assets/haste.skf"));
}

pub fn player_controller(camera: &Vec2, player: &mut Player) {
    let ground = 600.;
    let scale = 0.25;

    if is_key_pressed(KeyCode::Space) && player.pos.y >= ground {
        player.pos.y = ground - 0.1;
        player.vel.y = -player.jump;
        player.anims.clear();
    }

    if is_key_down(KeyCode::D) {
        player.vel.x = player.max_speed.min(player.vel.x + player.accel);
        player.facing_right = true;
    } else if is_key_down(KeyCode::A) {
        player.vel.x = (-player.max_speed).max(player.vel.x - player.accel);
        player.facing_right = false;
    } else {
        player.started_running = false;

        // stopping velocity
        if player.vel.x > 0. {
            player.vel.x -= player.vel.x.min(1.);
        } else if player.vel.x < 0. {
            player.vel.x -= player.vel.x.max(-1.);
        }
    }

    if player.pos.y < ground {
        player.started_running = true;
        if player.vel.y < 10. {
            player.vel.y += 0.4;
        }

        if player.vel.y < 0. {
            player.anims.set(Anim::new(JUMP, 20, false, false));
            player.started_landing = false;
        } else {
            player.anims.set(Anim::new(LAND, 20, false, false));
            if !player.started_landing {
                player.anims.clear();
                player.started_landing = true;
            }
        }
    } else {
        player.vel.y = 0.;

        if is_key_pressed(KeyCode::D) || is_key_pressed(KeyCode::A) {
            player.anims.clear();
        } else if is_key_released(KeyCode::D) || is_key_released(KeyCode::A) {
            player.anims.clear();
        }

        if is_key_down(KeyCode::D) {
            if player.vel.x < 0. {
                player.anims.set(Anim::new(TURN, 20, true, false));
                player.started_running = false;
            } else {
                player.anims.set(Anim::new(RUN, 10, true, false));
            }
        } else if is_key_down(KeyCode::A) {
            if player.vel.x > 0. {
                player.anims.set(Anim::new(TURN, 20, false, false));
                player.started_running = false;
            } else {
                player.anims.set(Anim::new(RUN, 10, true, false));
            }
        } else {
            player.anims.remove(LAND);
            player.anims.new(Anim::new(IDLE, 10, true, false));
            player.anims.new(Anim::new(BREATH, 0, true, false));
            player.anims.new(Anim::new(BLINK, 0, true, false));
            if player.started_landing {
                player.anims.new(Anim::new(SQUASH, 0, false, true));
                player.started_landing = false;
            }
        }
    }
    player.pos += player.vel;

    if is_mouse_button_pressed(MouseButton::Left) && player.shot_frame > 20 {
        player.anims.remove(SHOOT);
        player.anims.new(Anim::new(SHOOT, 0, false, true));
        player.shot = true;
        player.shot_frame = 0;
        play_snd(&player.shot_snd, false, 0.1);
    }

    // play revolver cocking sound, a few frames before being able to fire
    if player.shot_frame == 15 {
        play_snd(&player.cocking_snd, false, 0.1);
    }

    animation_controller(&mut player.armature, &mut player.anims.anims);

    // follow mouse
    let dir = if player.facing_right { 1. } else { -1. };
    let real_pos = Vec2::new(player.pos.x - camera.x, player.pos.y - camera.y);
    let rel_mouse = Vec2::new(
        (mouse_position().0 - real_pos.x) * dir / scale,
        -(mouse_position().1 - real_pos.y) / scale,
    );
    let arm_radius = &mut player.armature.bones[0];
    arm_radius.rot = (rel_mouse.y - 500.).atan2(rel_mouse.x);

    let looker = &mut player.armature.bones[5];
    looker.pos.x = rel_mouse.x;
    looker.pos.y = rel_mouse.y - 100.;

    let bones = &mut player.armature.bones;
    let head = bones.iter_mut().find(|bone| bone.name == "Head").unwrap();
    head.scale.y = if rel_mouse.x < 0. { -1. } else { 1. };

    let arm_idx = bones.iter_mut().position(|bone| bone.name == "Right Arm");
    let arm = &mut bones[arm_idx.unwrap()];
    arm.scale.x = if rel_mouse.x < 0. { -1. } else { 1. };

    let position = Vec2::new(player.pos.x - camera.x, player.pos.y - camera.y);
    let options = &rusty_skelform_macroquad::ConstructOptions {
        scale: Vec2::new(scale * if player.facing_right { 1. } else { -1. }, scale),
        position,
        ..Default::default()
    };
    construct(&mut player.armature, options);

    let bones = &mut player.armature.constructed_bones;
    let style = &vec![&player.armature.styles[0]];
    draw(bones, &player.armature.visuals, &player.textures, style);

    let pos = Vec2::new(player.pos.x - camera.x, player.pos.y - camera.y);
    player.rect = Rect::new(pos.x - 25., pos.y - 100., 75., 100.);

    if player.debugging {
        let green = Color::new(0., 1., 0., 1.);
        draw_rectangle_lines(pos.x - 25., pos.y - 100., 75., 100., 5., green);
    }

    player.anim_time += 1;
    player.shot_frame += 1;
}
