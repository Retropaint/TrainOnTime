use crate::*;
use animator::{Anim, Anims, animation_controller};
use macroquad::{
    audio::{Sound, play_sound_once},
    prelude::*,
};
use rusty_skelform::{Animation, Armature};
use rusty_skelform_macroquad::{ConstructOptions, animate, construct, draw, load_from_memory};
use std::collections::HashMap;

const IDLE: &str = "Idle";
const BREATH: &str = "Breathing";
const BLINK: &str = "Blinking";
const RUN: &str = "Running";
const TURN: &str = "Turning";
const LAND: &str = "Landing";
const SQUASH: &str = "Squash";
const JUMP: &str = "Jumping";
const SHOOT: &str = "Shooting";
const HURT: &str = "Hurt";
const DEAD: &str = "Dead";
const RELOAD: &str = "Reloading";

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
    pub life: u32,
    pub moving_dir: i32,
    pub jumping: bool,

    // where the player aims
    pub aimer: Vec2,

    pub hurt: bool,
    pub hurt_frame: u32,

    // animation states
    pub armature: Armature,
    pub textures: Vec<Texture2D>,
    pub anims: Anims,
    pub started_landing: bool, // reset anim_time when starting to land

    // movement
    pub accel: f32,
    pub max_speed: f32,
    pub vel: Vec2,
    pub jump: f32,

    pub shot: bool,
    pub ammo: u32,
    pub reloading: bool,

    // frames since Drop (S) was last pressed
    pub drop_frame: u32,

    // if a UI element was touched, it won't trigger a shot.
    // tracked here instead of Game since only it's only relevant to player.
    pub on_mobile_ui: bool,
    pub aiming_touch_id: i32,
    pub moving_touch_id: i32,
}

impl Player {
    pub fn hurt(&mut self, enemy_pos: Vec2, damage: u32) {
        if self.hurt_frame < 90 || self.life <= 0 {
            return;
        }
        self.hurt = true;
        self.hurt_frame = 0;
        self.anims.set(Anim::new(HURT, 0, false));

        // knockback
        self.pos.y -= -1.;
        self.vel.y = -10.;
        let from_left = enemy_pos.x < self.pos.x;
        self.vel.x = if from_left { 5. } else { -5. };

        // make player face the enemy
        self.facing_right = !from_left;

        self.life -= if damage > self.life {
            self.life
        } else {
            damage
        };
    }

    pub fn init(&mut self) {
        self.anim_time = 0;
        self.anims.set(Anim::new(IDLE, 0, true));
        self.pos = Vec2::new(0., 600.);
        self.accel = 0.3;
        self.max_speed = 6.;
        self.jump = 12.;
        self.ammo = 6;
        self.life = 3;
        self.room_index = 0;

        // prevent cocking sound from playing on init
        self.shot_frame = 999;

        self.hurt_frame = 999;

        self.drop_frame = 999;
        self.aiming_touch_id = -1;
    }

    pub async fn init_async(&mut self) {
        self.init();

        // load sounds
        let shot = load_sound_from_bytes(include_bytes!("../assets/audio/revolvershot.ogg"));
        let cocking = load_sound_from_bytes(include_bytes!("../assets/audio/revolvercocking.ogg"));
        self.shot_snd = Some(shot.await.unwrap());
        self.cocking_snd = Some(cocking.await.unwrap());

        (self.armature, self.textures) = load_from_memory(include_bytes!("../assets/haste.skf"));
    }

    pub fn has_control(&self) -> bool {
        !self.hurt && self.life > 0
    }

    pub fn shoot(&mut self) {
        if self.shot_frame < 30 || !self.has_control() || self.reloading {
            return;
        }
        if self.ammo == 0 {
            self.reload();
            return;
        }
        self.anims.remove(SHOOT);
        self.anims.new(Anim::new(SHOOT, 0, false));
        self.shot = true;
        self.shot_frame = 0;
        if self.ammo > 0 {
            self.ammo -= 1;
        }
        play_snd(&self.shot_snd.as_ref().unwrap(), false, 0.1);
    }

    pub fn reload(&mut self) {
        if self.ammo == 6 || self.reloading {
            return;
        }
        self.shot_frame = 0;
        self.reloading = true;
        self.anims.remove("Reloading");
        self.anims.new(Anim::new("Reloading", 0, false));
    }

    pub fn move_left(&mut self) {
        self.vel.x = self.max_speed.min(self.vel.x + self.accel);
        self.facing_right = true;
    }

    pub fn move_right(&mut self) {
        self.vel.x = (-self.max_speed).max(self.vel.x - self.accel);
        self.facing_right = false;
    }
}

pub fn player_controller(
    camera: &Vec2,
    player: &mut Player,
    platforms: &Vec<Platform>,
    is_mobile: bool,
) {
    let scale = 0.25;

    let ground_y = if let Some(y) = is_on_floor(
        player.rect,
        platforms,
        &player.vel,
        player.drop_frame < 30,
        1.1,
    ) && player.vel.y >= -1.
    {
        y
    } else {
        -1.
    };
    let mut is_grounded = ground_y != -1.;

    if !is_mobile {
        player.aimer = mouse_pos();
        if is_key_down(KeyCode::D) {
            player.moving_dir = 1;
        } else if is_key_down(KeyCode::A) {
            player.moving_dir = 2;
        } else {
            player.moving_dir = 0;
        }
        player.jumping = is_key_pressed(KeyCode::Space);
    }

    if player.jumping && is_grounded {
        is_grounded = false;
        player.vel.y = -player.jump;
        player.anims.clear_except(vec![RELOAD]);
    }

    if player.life <= 0 {
        player.anims.set(Anim::new(DEAD, 0, false));
        go_to_zero(&mut player.vel.x, 0.1);
    }

    if player.has_control() {
        player.anims.remove(HURT);
        if player.moving_dir == 1 {
            player.vel.x = player.max_speed.min(player.vel.x + player.accel);
            player.facing_right = true;
        } else if player.moving_dir == 2 {
            player.vel.x = (-player.max_speed).max(player.vel.x - player.accel);
            player.facing_right = false;
        } else {
            go_to_zero(&mut player.vel.x, 1.);
        }

        if is_key_down(KeyCode::S) {
            player.drop_frame = 0;
        }

        if is_key_pressed(KeyCode::R) {
            player.reload();
        }
    } else if player.hurt_frame > 30 {
        player.hurt = false;
    }

    if !is_grounded {
        player.started_landing = false;
        if player.vel.y < 10. {
            player.vel.y += 0.4;
        }

        if player.has_control() {
            if player.vel.y < 0. {
                player.anims.new(Anim::new(JUMP, 20, false));
            } else {
                player.anims.new(Anim::new(LAND, 20, false));
            }
        }
    } else {
        player.anims.remove(JUMP);
        player.anims.remove(LAND);
        player.vel.y = 0.;
        player.pos.y = ground_y;

        if player.has_control() {
            if player.moving_dir == 1 {
                player.anims.clear_except(vec![RELOAD, RUN, TURN, SHOOT]);
                if player.vel.x < 0. {
                    player.anims.remove(RUN);
                    player.anims.new(Anim::new(TURN, 20, true));
                } else {
                    player.anims.remove(TURN);
                    player.anims.new(Anim::new(RUN, 10, true));
                }
            } else if player.moving_dir == 2 {
                player.anims.clear_except(vec![RELOAD, RUN, TURN, SHOOT]);
                if player.vel.x > 0. {
                    player.anims.remove(RUN);
                    player.anims.new(Anim::new(TURN, 20, false));
                } else {
                    player.anims.remove(TURN);
                    player.anims.new(Anim::new(RUN, 10, true));
                }
            } else {
                let exceptions = vec![RELOAD, IDLE, BREATH, BLINK, SQUASH, SHOOT];
                player.anims.clear_except(exceptions);
                player.anims.new(Anim::new(IDLE, 10, true));
                player.anims.new(Anim::new(BREATH, 0, true));
                player.anims.new(Anim::new(BLINK, 0, true));
                if !player.started_landing {
                    player.anims.new(Anim::new(SQUASH, 0, false));
                    player.started_landing = true;
                }
            }
        }
    }
    player.pos += player.vel;

    let base_shot = is_mouse_button_pressed(MouseButton::Left) && player.shot_frame > 20;
    let actually_shot = (base_shot && !is_mobile) || (base_shot && !player.on_mobile_ui);
    if actually_shot {
        player.shoot();
    }

    // play revolver cocking sound, a few frames before being able to fire
    if player.shot_frame == 15 {
        play_snd(&player.cocking_snd.as_ref().unwrap(), false, 0.1);
    }

    player.anims.prioritize("Reloading");
    animation_controller(&mut player.armature, &mut player.anims.anims);

    if player.life > 0 && !player.reloading {
        // head follows mouse
        let dir = if player.facing_right { 1. } else { -1. };
        let real_pos = Vec2::new(player.pos.x - camera.x, player.pos.y - camera.y);
        let rel_mouse = Vec2::new(
            (player.aimer.x - real_pos.x) * dir / scale,
            -(player.aimer.y - real_pos.y) / scale,
        );
        let arm_radius = &mut player.armature.bones[0];
        arm_radius.rot = (rel_mouse.y - 500.).atan2(rel_mouse.x);

        let looker = &mut player.armature.bones[5];
        looker.pos.x = rel_mouse.x;
        looker.pos.y = rel_mouse.y - 100.;

        let bones = &mut player.armature.bones;
        let head = bones
            .iter_mut()
            .find(|bone| bone.name == "Head Texture")
            .unwrap();
        head.scale.y = if rel_mouse.x < 0. { -1. } else { 1. };

        // arm follows mouse
        let arm_idx = bones.iter_mut().position(|bone| bone.name == "Right Arm");
        let arm = &mut bones[arm_idx.unwrap()];
        arm.scale.x = if rel_mouse.x < 0. { -1. } else { 1. };
    }

    // constructing and drawing player

    let position = Vec2::new(player.pos.x - camera.x, player.pos.y - camera.y);
    let options = &rusty_skelform_macroquad::ConstructOptions {
        scale: Vec2::new(scale * if player.facing_right { 1. } else { -1. }, scale),
        position,
        ..Default::default()
    };
    construct(&mut player.armature, options);

    // draw player, keeping in mind hurt frames for flickering
    let bones = &mut player.armature.constructed_bones;
    let style = &vec![&player.armature.styles[0]];
    if player.hurt_frame > 90 || player.hurt_frame % 3 == 0 || player.life <= 0 {
        draw(bones, &player.armature.visuals, &player.textures, style);
    }

    player.rect = Rect::new(player.pos.x - 25., player.pos.y - 125., 75., 125.);

    if player.debugging {
        let green = Color::new(0., 1., 0., 1.);
        draw_rectangle_lines(
            player.rect.x - camera.x,
            player.rect.y - camera.y,
            player.rect.w,
            player.rect.h,
            5.,
            green,
        );
    }

    player.anim_time += 1;
    player.shot_frame += 1;
    player.hurt_frame += 1;
    player.drop_frame += 1;
}
