use macroquad::{
    math::{Rect, Vec2},
    rand,
};
use rusty_skelform::Armature;

use crate::*;

pub enum BulletType {
    Player,
    Enemy,
}

pub struct Bullet {
    pub pos: Vec2,
    pub rot: f32,
    pub bulletType: BulletType,
}

impl Default for Bullet {
    fn default() -> Self {
        Bullet {
            pos: Vec2::new(0., 0.),
            rot: 0.,
            bulletType: BulletType::Enemy,
        }
    }
}

#[derive(Default, Clone)]
pub struct Enemy {
    pub name: String,
    pub speed: f32,
    pub accel: f32,
    pub speed_offset: f32,
    pub jump: f32,
    pub jump_offset: f32,
    pub health: u32,
    pub attacking: bool,
    pub attack_frame: u32,

    pub hurt: bool,
    pub facing_right: bool,
    pub armature: Armature,
    pub pos: Vec2,
    pub vel: Vec2,
    pub anims: Anims,
    pub noticed_frames: i32,
    pub room_index: i32,
    pub is_static: bool,

    // when player is dead, enemies will randomly go in either
    // direction to look like they're moving on
    pub player_dead_dir: i32,

    // generates gold once, after death
    pub dead_gold: bool,
    pub dead_gold_min: u32,
    pub dead_gold_max: u32,

    // collision rect.
    // (x, y) - left-top offset
    // (w, h) - rect size
    pub rect: Rect,
}

impl Enemy {
    pub fn init(mut self) -> Enemy {
        self.speed += rand::gen_range(-1., 1.) * self.speed_offset;
        self.jump += rand::gen_range(-1., 1.) * self.jump_offset;
        self.facing_right = rand::gen_range(0., 1.) > 0.5;
        self.noticed_frames = -1;
        self
    }

    // enemy will notice player if they step in the same room
    pub fn notice_player(self: &mut Self, player: &Player, target: Vec2, noticed_anim: &str) {
        if player.room_index == self.room_index && self.noticed_frames == -1 {
            self.noticed_frames = 0;
            if noticed_anim != "" {
                self.anims.set(Anim::new(noticed_anim, 0, false));
            }

            if !self.is_static {
                self.facing_right = target.x > self.pos.x;
                self.vel.y = -5.;
            }
        }
    }

    pub fn look_at_player(self: &mut Self, rel_pos: Vec2, looker_idx: usize, head_bone: &str) {
        // look at player
        let looker = &mut self.armature.bones[looker_idx];
        looker.pos.x = rel_pos.x * if self.facing_right { 1. } else { -1. };
        looker.pos.y = -(rel_pos.y - 340.);
        let looker_pos = looker.pos;

        // flip head when looking the other way
        let bones = &mut self.armature.bones;
        let head = bones
            .iter_mut()
            .find(|bone| bone.name == head_bone)
            .unwrap();
        head.scale.y = if looker_pos.x < 0. { -1. } else { 1. };
    }

    pub fn grounded_check(self: &Self, platforms: &Vec<Platform>) -> (f32, bool) {
        let ground_y = if let Some(y) = is_on_floor(self.rect, platforms, &self.vel, false, 1.1)
            && self.vel.y >= 0.
        {
            y
        } else {
            -1.
        };
        (ground_y, ground_y != -1.)
    }

    pub fn gravity(self: &mut Self, platforms: &Vec<Platform>) {
        let (y, is_grounded) = self.grounded_check(platforms);
        if !is_grounded {
            if self.vel.y < 10. {
                self.vel.y += 0.4;
            }
        } else {
            self.vel.y = 0.;
            self.pos.y = y;
        }
    }

    pub fn chase_player(
        self: &mut Self,
        target: Vec2,
        idle_anim: &str,
        breath_anim: &str,
        blink_anim: &str,
    ) {
        self.facing_right = target.x > self.pos.x;
        if self.facing_right {
            self.vel.x = self.speed.min(self.vel.x + self.accel);
        } else {
            self.vel.x = (-self.speed).max(self.vel.x - self.accel);
        }

        if self.vel.x.abs() < 0. {
            self.anims.new(Anim::new(idle_anim, 10, true));
            self.anims.new(Anim::new(breath_anim, 0, true));
            self.anims.new(Anim::new(blink_anim, 0, true));
        }
    }

    pub fn move_anim_controller(self: &mut Self, turn_anim: &str, run_anim: &str) {
        if self.vel.x.abs() > 0. {
            if self.facing_right && self.vel.x < 0. {
                self.anims.new(Anim::new(turn_anim, 20, false));
            } else if !self.facing_right && self.vel.x > 0. {
                self.anims.new(Anim::new(turn_anim, 20, false));
            } else {
                self.anims.new(Anim::new(run_anim, 20, true));
            }
        }
    }

    pub fn attack_player_check(
        self: &mut Self,
        range: Vec2,
        relative_pos: Vec2,
        attack_anim: &str,
        cooldown_frame: u32,
    ) {
        if relative_pos.x.abs() < range.x
            && relative_pos.y.abs() < range.y
            && !self.hurt
            && self.noticed_frames > 30
            && self.attack_frame > cooldown_frame
        {
            self.attacking = true;
            self.attack_frame = 0;
            self.anims.set(Anim::new(attack_anim, 5, false));
            self.vel.x = 0.;
        }
    }

    pub fn hurt_controller(self: &mut Self, hurt_anim: &str) {
        // stop attacking
        if self.attacking {
            self.anims.clear();
            self.attacking = false;
        }

        self.anims.new(Anim::new(hurt_anim, 20, false));
        let anims = &mut self.anims.anims;
        if anims
            .iter()
            .find(|anim| anim.name == hurt_anim)
            .unwrap()
            .cycles
            == 1
        {
            self.hurt = false;
            self.anims.remove(hurt_anim);
        }
    }
}

// renders enemies that must be behind gold renders
pub fn background_enemy_controller(
    camera: &Vec2,
    player: &mut Player,
    enemies: &mut Vec<Enemy>,
    bullets: &mut Vec<Bullet>,
    textures: &HashMap<String, Vec<Texture2D>>,
    platforms: &Vec<Platform>,
    cheats: &Cheats,
    font: &Font,
) {
    for e in 0..enemies.len() {
        let enemy = &mut enemies[e];

        if enemy.health <= 0 {
            if enemy.name == "bandit" {
                bandit::run(enemy, player, cheats, platforms, camera);
                render_enemy(enemy, camera, textures);
            } else if enemy.name == "ranger" {
                ranger::run(enemy, player, bullets, platforms);
                render_enemy(enemy, camera, textures);
            }
        }

        if enemy.name == "chest" {
            chests::run(enemy, player, platforms, font);
            render_enemy(enemy, camera, textures);
        }
    }
}

// renders enemies that must be in front of gold renders
pub fn foreground_enemy_controller(
    camera: &Vec2,
    player: &mut Player,
    enemies: &mut Vec<Enemy>,
    bullets: &mut Vec<Bullet>,
    textures: &HashMap<String, Vec<Texture2D>>,
    platforms: &Vec<Platform>,
    cheats: &Cheats,
) {
    // remove dead enemies that are off-screen
    enemies.retain(|enemy| {
        let pos = enemy.pos - *camera;
        !(enemy.health <= 0 && (pos.x < -200. || pos.x > WINDOW.x + 200.))
    });

    for e in 0..enemies.len() {
        let enemy = &mut enemies[e];
        if enemy.health <= 0 {
            continue;
        }

        // process enemy depending on its type
        if enemy.name == "bandit" {
            bandit::run(enemy, player, cheats, platforms, camera);
            render_enemy(enemy, camera, textures);
        } else if enemy.name == "ranger" {
            ranger::run(enemy, player, bullets, platforms);
            render_enemy(enemy, camera, textures);
        }
    }
}

pub fn render_enemy(enemy: &mut Enemy, camera: &Vec2, textures: &HashMap<String, Vec<Texture2D>>) {
    // general enemy stuff
    let scale = 0.25;
    let dir = if enemy.facing_right { 1. } else { -1. };
    let position = Vec2::new(enemy.pos.x - camera.x, enemy.pos.y - camera.y);
    let options = &ConstructOptions {
        position,
        scale: Vec2::new(scale * dir, scale),
        velocity: Vec2::new(enemy.vel.x * dir, -enemy.vel.y),
    };
    construct(&mut enemy.armature, options);
    draw(
        &mut enemy.armature.constructed_bones,
        &enemy.armature.visuals,
        textures.get(&enemy.name).unwrap(),
        &vec![&enemy.armature.styles[0]],
    );
}

pub fn bullet_controller(
    bullets: &mut Vec<Bullet>,
    bullet_tex: &Texture2D,
    camera: &Vec2,
    player: &mut Player,
) {
    // remove off-screen bullets
    bullets.retain(|bullet| {
        let pos = bullet.pos - *camera;
        pos.x > 0. && pos.x < WINDOW.x && pos.y > 0. && pos.y < WINDOW.y
    });

    for bullet in bullets {
        // move bullet based on its angle
        let speed = 10.;
        bullet.pos += Vec2::new(bullet.rot.cos() * speed, bullet.rot.sin() * speed);

        // draw bullet
        let default = DrawTextureParams {
            dest_size: Some(Vec2::new(10., 10.)),
            rotation: bullet.rot,
            ..Default::default()
        };
        let pos = bullet.pos - *camera;
        draw_texture_ex(&bullet_tex, pos.x, pos.y, WHITE, default);

        // collision detection
        let rect = Rect::new(bullet.pos.x, bullet.pos.y, 10., 10.);
        if rect.intersect(player.rect) != None && player.has_control() {
            player.hurt(bullet.pos, 1);
            bullet.pos.x = 99999999.;
        }
    }
}
