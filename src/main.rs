use std::collections::HashMap;

use animator::{Anim, Anims};
use enemy::Enemy;
use macroquad::{
    audio::{PlaySoundParams, Sound, load_sound, load_sound_from_bytes, play_sound},
    prelude::*,
    rand,
    ui::{Skin, root_ui, widgets},
    window,
};
use miniquad::window::set_window_size;
use player::Player;
use rusty_skelform::{Animation, Armature, Bone, Visuals};
use rusty_skelform_macroquad::{ConstructOptions, animate, construct, draw, load_from_memory};
use scene::set_camera;

mod animator;
mod bandit;
mod enemy;
mod enemy_data;
mod player;

const GROUND: f32 = 600.;
const FADE_END: f32 = 20.;

#[derive(Default, PartialEq, Clone)]
pub enum GameStates {
    #[default]
    MainMenu,
    Game,
    Reset,
}

#[derive(Default)]
pub struct GameState {
    current: GameStates,
    next: GameStates,
    fade_frame: u32,
    black: Option<Texture2D>,
    just_changed: bool,
}

impl GameState {
    pub fn controller(&mut self) {
        if self.next != self.current && self.fade_frame > FADE_END as u32 {
            self.fade_frame = 0;
            self.just_changed = true;
            if self.next != GameStates::Reset {
                self.current = self.next.clone();
            } else {
                self.next = self.current.clone();
            }
        }
        self.fade_frame += 1;
    }

    pub fn render_fade(&mut self) {
        // fade in or out depending on next and current state
        let mut col = Color::new(0., 0., 0., 0.);
        if self.next != self.current {
            col.a = self.fade_frame as f32 / FADE_END;
        } else {
            col.a = 1. - (self.fade_frame as f32 / FADE_END);
        }

        // draw fader
        let window = Vec2::new(screen_width().next_down(), screen_height().next_down());
        let params = DrawTextureParams {
            dest_size: Some(window),
            ..Default::default()
        };
        draw_texture_ex(self.black.as_ref().unwrap(), 0., 0., col, params);
    }

    pub fn change(&mut self, next: GameStates) {
        self.next = next.clone();
        self.fade_frame = 0;
    }
}

#[derive(Default)]
pub struct MainMenu {
    sign: Armature,
    sign_texes: Vec<Texture2D>,
}

pub struct TrainRoom {
    armature: Armature,
    index: i32,
}

#[derive(Default)]
pub struct Train {
    room_arm: Armature,
    room_arm_tex: Vec<Texture2D>,
    wheels: Armature,
    wheels_tex: Vec<Texture2D>,
    frame: u32,
    rooms: Vec<TrainRoom>,
    noise: Option<Sound>,
}

#[derive(Default)]
pub struct Gold {
    pos: Vec2,
    tex: String,
    gravity: f32,
    pickup_frame: u32,
}

#[derive(Default)]
pub struct Background {
    ground: Option<Texture2D>,
    cacti: Vec<(Texture2D, Vec2)>,
}

#[derive(Default)]
pub struct Cheats {
    debug: Cheat,
    more: Cheat,
    live: Cheat,
}

#[derive(Default)]
pub struct Cheat {
    step: u32,
    active: bool,
}

#[derive(Default)]
pub struct Game {
    player: player::Player,
    enemy_data: Vec<Enemy>,
    enemies: Vec<Enemy>,
    enemy_textures: HashMap<String, Vec<Texture2D>>,
    frame: u32,
    camera: Vec2,
    camera_offset: Vec2,
    gold: Vec<Gold>,
    gold_data: HashMap<String, (Texture2D, Sound)>,
    gold_amount: u32,
    gold_amount_ui: u32,
    font: Font,
    background: Background,

    state: GameState,

    // Macroquad's time when the game started
    heist_start_time: f64,

    train: Train,
    menu: MainMenu,

    cheats: Cheats,
}

#[macroquad::main("Train on Time")]
async fn main() {
    let mut game = Game::default();
    game.player.init_async().await;
    rand::srand(game.frame as u64);
    game.state.current = GameStates::MainMenu;
    game.font = load_ttf_font_from_bytes(include_bytes!("../assets/nandaka_western.ttf")).unwrap();

    let black = include_bytes!("../assets/black.png");
    game.state.black = Some(Texture2D::from_file_with_format(black, None));

    load_background(&mut game.background);

    // load train assets
    load_train(&mut game.train).await;

    // load menu
    load_menu(&mut game.menu);

    // load gold-related assets
    load_gold(&mut game.gold_data).await;

    // load enemy data
    enemy_data::load_enemies(&mut game.enemy_data, &mut game.enemy_textures);

    // load custom style (fonts, buttons, etc)
    custom_style().await;

    loop {
        clear_background(Color::from_hex(0x89c9e0));

        // force window size (4:3)
        window_size();

        // manage game states (main menu, game, etc)
        match game.state.current {
            GameStates::MainMenu => {
                main_menu(&mut game);
            }
            GameStates::Game => gaming(&mut game),
            GameStates::Reset => {}
        }

        cheats(&mut game);

        if game.cheats.debug.active {
            debugging(&game);
        }

        game.frame += 1;
        game.state.controller();
        game.state.render_fade();
        if game.state.just_changed {
            game.state.just_changed = false;
            match game.state.current {
                GameStates::Game => {
                    restart_game(&mut game);
                }
                _ => {}
            }
        }

        next_frame().await
    }
}

pub fn cheats(game: &mut Game) {
    type KC = KeyCode;

    // DEBUG cheat code
    let cheat = vec![KC::D, KC::E, KC::B, KC::U, KC::G];
    for c in 0..cheat.len() {
        cheat_key(cheat[c], c as u32, &mut game.cheats.debug.step);
    }
    if game.cheats.debug.step == 5 {
        game.cheats.debug.step = 0;
        game.cheats.debug.active = !game.cheats.debug.active;
        game.player.debugging = !game.player.debugging;
    }

    // MORE cheat code
    let cheat = vec![KC::M, KC::O, KC::R, KC::E];
    for c in 0..cheat.len() {
        cheat_key(cheat[c], c as u32, &mut game.cheats.more.step);
    }
    if game.cheats.more.step == 4 {
        game.heist_start_time += 180.;
        game.cheats.more.step = 0;
    }

    // LIVE cheat code
    let cheat = vec![KC::L, KC::I, KC::V, KC::E];
    for c in 0..cheat.len() {
        cheat_key(cheat[c], c as u32, &mut game.cheats.live.step);
    }
    if game.cheats.live.step == 4 {
        game.player.life += 3;
        game.cheats.live.step = 0;
    }
}

// checks if the corresponding key is pressed for the required cheat step
pub fn cheat_key(key: KeyCode, required_step: u32, step: &mut u32) {
    if is_key_pressed(key) {
        if *step == required_step {
            *step += 1;
        } else {
            *step = if required_step == 0 { 1 } else { 0 };
        }
    }
}

pub fn load_background(bg: &mut Background) {
    let ground_img = include_bytes!("../assets/background/Background.png");
    bg.ground = Some(Texture2D::from_file_with_format(ground_img, None));

    let cactus = include_bytes!("../assets/background/Cactus.png");
    let tex = Texture2D::from_file_with_format(cactus, None);
    bg.cacti.push((tex, Vec2::new(0., 0.)));

    let cactus = include_bytes!("../assets/background/Cactus 2.png");
    let tex = Texture2D::from_file_with_format(cactus, None);
    bg.cacti.push((tex, Vec2::new(0., 0.)));
}

pub async fn load_gold(gold_data: &mut HashMap<String, (Texture2D, Sound)>) {
    let coin_tex =
        Texture2D::from_file_with_format(include_bytes!("../assets/gold/coins.png"), None);
    let coin_snd = load_sound_from_bytes(include_bytes!("../assets/audio/coin.ogg"));
    gold_data.insert("coins".to_string(), (coin_tex, coin_snd.await.unwrap()));
}

pub fn load_menu(menu: &mut MainMenu) {
    // load main menu
    let title_skf = include_bytes!("../assets/title.skf");
    (menu.sign, menu.sign_texes) = load_from_memory(title_skf);
}

pub async fn load_train(train: &mut Train) {
    let wheels_skf = include_bytes!("../assets/trainwheels.skf");
    (train.wheels, train.wheels_tex) = load_from_memory(wheels_skf);

    let rooms_skf = include_bytes!("../assets/trainrooms.skf");
    (train.room_arm, train.room_arm_tex) = load_from_memory(rooms_skf);

    let train_snd = load_sound_from_bytes(include_bytes!("../assets/audio/train.ogg"));
    train.noise = Some(train_snd.await.unwrap());
    play_snd(train.noise.as_ref().unwrap(), true, 0.1);
}

pub fn window_size() {
    // account for title bars in certain OSs
    #[cfg(target_os = "macos")]
    set_window_size(1280, 600 + 29);

    #[cfg(not(target_os = "macos"))]
    set_window_size(1280, 600);
}

pub fn main_menu(game: &mut Game) {
    let window = Vec2::new(screen_width().next_down(), screen_height().next_down());

    // Title sign
    let note_sway = (game.frame as f32 % 5.) * -10.;
    construct(
        &mut game.menu.sign,
        &ConstructOptions {
            position: Vec2::new(400., 700.),
            velocity: Vec2::new(note_sway, 0.),
            scale: Vec2::new(0.5, 0.5),
            ..Default::default()
        },
    );
    draw(
        &mut game.menu.sign.constructed_bones,
        &game.menu.sign.visuals,
        &game.menu.sign_texes,
        &vec![&game.menu.sign.styles[0]],
    );

    root_ui().group(123, window, |ui| {
        if ui.button(Vec2::new(500., 200.), "Hop in!") && game.state.next != GameStates::Game {
            game.state.change(GameStates::Game);
        }
    });
}

pub fn gaming(game: &mut Game) {
    if game.heist_start_time == -1. {
        game.heist_start_time = get_time();
    }

    // immediately kill player if time limit reached (temporary)
    if get_time() - game.heist_start_time > 1200. {
        game.player.hurt(Vec2::new(0., 0.), 999999);
    }

    render_background(&mut game.background, &game.player.vel);

    render_train_rooms(&mut game.train, &game.camera, Vec2::new(200., 340.));

    // load more rooms as player traverses train
    generate_train(game);

    // process all enemy logic
    enemy_controller(
        &game.camera,
        &mut game.player,
        &mut game.enemies,
        &game.enemy_textures,
        &game.cheats,
    );

    // shake camera when player gets hurt
    if game.player.hurt && game.player.hurt_frame == 0 {
        let dir = if game.player.vel.x > 0. { -1. } else { 1. };
        game.camera_offset = Vec2::new(30. * dir, 10.);
    }

    // generate gold from dead enemies
    for enemy in &mut game.enemies {
        if enemy.dead_gold || enemy.health > 0 {
            continue;
        }

        let rand = rand::gen_range(0., 1.);
        if rand > 0.5 {
            game.gold.push(Gold {
                pos: Vec2::new(enemy.pos.x, enemy.pos.y - 100.),
                tex: "coins".to_string(),
                gravity: -10.,
                ..Default::default()
            });
        }

        enemy.dead_gold = true;
    }

    // render gold, as well as collision with player
    gold_controller(
        &mut game.gold,
        &game.gold_data,
        &mut game.player,
        &game.camera,
        &mut game.gold_amount,
        &game.font,
    );

    if game.player.life <= 0 {
        game_over(game);
    }

    // player controller
    player::player_controller(&game.camera, &mut game.player);

    // make camera follow player
    camera(game);

    // player shooting logic
    if game.player.shot {
        shoot(game);
        game.player.shot = false;
    }

    // increment gold_amount_ui to the actual amount
    let inc_speed = 3;
    game.gold_amount_ui = (game.gold_amount_ui + inc_speed).min(game.gold_amount);

    // UI
    game_ui(&game);
}

pub fn game_over(game: &mut Game) {
    let after_fade = 180.;

    let window = Vec2::new(screen_width().next_down(), screen_height().next_down());
    let params = DrawTextureParams {
        dest_size: Some(window),
        ..Default::default()
    };
    let col = Color::new(0., 0., 0., game.player.hurt_frame as f32 / after_fade);
    draw_texture_ex(game.state.black.as_ref().unwrap(), 0., 0., col, params);

    if game.player.hurt_frame > after_fade as u32 {
        let frame = game.player.hurt_frame - after_fade as u32;
        let params = text_params(game, 30, Color::new(1., 1., 1., frame as f32 / 60.));
        let center = get_text_center("Press R to restart!", Some(&game.font), 30, 1., 0.);
        let pos = Vec2::new(window.x / 2. - center.x, window.y / 2. - center.y);
        draw_text_ex("Press R to restart!", pos.x, pos.y, params);

        if is_key_pressed(KeyCode::R) {
            game.state.change(GameStates::Reset);
        }
    }
}

pub fn restart_game(game: &mut Game) {
    game.heist_start_time = -1.;
    game.player.life = 3;
    game.enemies = vec![];
    game.gold = vec![];
    game.player.init();

    let base_armature = Armature {
        bones: game.train.room_arm.bones.clone(),
        visuals: game.train.room_arm.visuals.clone(),
        ..Default::default()
    };
    game.train.rooms = vec![TrainRoom {
        armature: base_armature.clone(),
        index: 0,
    }];
}

pub fn render_background(bg: &mut Background, player_vel: &Vec2) {
    let params = DrawTextureParams {
        dest_size: Some(Vec2::new(screen_width(), 200.)),
        ..Default::default()
    };
    let tex = &bg.ground.as_ref().unwrap();
    let col = Color::new(1., 1., 1., 1.);

    // draw bg
    draw_texture_ex(tex, 0., 500., col, params.clone());

    // render cacti
    for cactus in &mut bg.cacti {
        let pos = &mut cactus.1;
        pos.x -= 10. + player_vel.x;
        let rng = rand::gen_range(0., 1.);
        if pos.x < -300. {
            pos.x = screen_width() + (rng * 400.);
            pos.y = 450. + (rng * 20.);
        }
        let params = DrawTextureParams {
            dest_size: Some(Vec2::new(cactus.0.width() / 5., cactus.0.height() / 5.)),
            ..Default::default()
        };
        draw_texture_ex(&cactus.0, pos.x, pos.y, Color::new(1., 1., 1., 1.), params);
    }
}

pub fn game_ui(game: &Game) {
    let mut row = 70.;

    // GOLD
    let params = text_params(game, 30, Color::new(1., 0.9, 0., 1.));
    let gold = format!("Gold: {}", format_num(game.gold_amount_ui));
    draw_text_ex(gold, 10., row, params);

    row += 30.;

    // GOAL
    let params = text_params(game, 30, Color::new(1., 0.9, 0., 1.));
    let gold = format!("Goal: {}", format_num(1000000));
    draw_text_ex(gold, 10., row, params);

    row += 50.;

    // TIME
    let params = text_params(game, 30, Color::new(1., 1., 1., 1.));
    let limit = 1200.;
    let heist_time = limit - (get_time() - game.heist_start_time);
    let minutes = (heist_time / 60.).floor();
    let seconds = (heist_time % 60.).floor();
    let time = format!("time: {:02}:{:02}", minutes, seconds,);
    draw_text_ex(time, 10., row, params);

    row += 30.;

    // LIFE
    let params = text_params(game, 30, Color::from_rgba(200, 30, 30, 255));
    draw_text_ex(format!("Life: {}", game.player.life), 10., row, params);
}

// https://stackoverflow.com/a/67834588
pub fn format_num(num: u32) -> String {
    let str = num.to_string();

    // get str as a set of 3 bytes
    let rev_bytes = str.as_bytes().rchunks(3).rev();

    // turn bytes into a split string
    let split = rev_bytes
        .map(std::str::from_utf8)
        .collect::<Result<Vec<&str>, _>>()
        .unwrap();

    // join split with ,
    split.join(",").to_string()
}

pub fn text_params(game: &Game, font_size: u16, color: Color) -> TextParams {
    TextParams {
        font: Some(&game.font),
        font_size,
        color,
        ..Default::default()
    }
}

pub fn gold_controller(
    golds: &mut Vec<Gold>,
    gold_textures: &HashMap<String, (Texture2D, Sound)>,
    player: &Player,
    camera: &Vec2,
    amount: &mut u32,
    font: &Font,
) {
    golds.retain(|gold| gold.pickup_frame < 120 && (gold.pos.x - player.pos.x).abs() < 2000.);

    for g in 0..golds.len() {
        let gold = &mut golds[g];
        let data = gold_textures.get(&gold.tex).unwrap();
        let pos = gold.pos - *camera;

        let value = if gold.tex == "coins" { 100 } else { 0 };

        if gold.pickup_frame < 1 {
            // render gold
            let params = DrawTextureParams {
                dest_size: Some(Vec2::new(40., 40.)),
                ..Default::default()
            };
            draw_texture_ex(&data.0, pos.x, pos.y, Color::new(1., 1., 1., 1.), params);

            // check if player is touching it
            let rect = Rect::new(pos.x, pos.y, 40., 40.);
            if rect.intersect(player.rect) != None {
                *amount += value;
                play_snd(&data.1, false, 0.1);
                gold.pickup_frame = 1;
            }

            // gravity
            let ground_offset = 40.;
            if gold.pos.y < GROUND - ground_offset {
                gold.gravity += 0.7;
            } else {
                gold.gravity = 0.;
                gold.pos.y = GROUND - ground_offset
            }

            gold.pos.y += gold.gravity.min((GROUND - ground_offset) - gold.pos.y);
        } else {
            let opacity = (gold.pickup_frame as f32 / 120.).min(1.);
            let params = TextParams {
                font: Some(font),
                font_size: 30,
                color: Color::new(1., 0.9, 0., 1. - opacity),
                ..Default::default()
            };
            gold.pos.y -= 1.;
            draw_text_ex(format!("+{}", value), pos.x, pos.y, params);
            gold.pickup_frame += 1;
        }
    }
}

pub fn generate_train(game: &mut Game) {
    macro_rules! generate {
        ($idx:expr, $idxs:expr) => {
            let index = generate_room($idx, $idxs, &mut game.train.rooms, &game.train.room_arm);
            generate_cleanup($idx, $idxs, game);
            generate_enemies(&mut game.enemies, &game.enemy_data, index);
            generate_gold(&mut game.gold, index);
        };
    }

    for r in 0..game.train.rooms.len() {
        let room = &mut game.train.rooms[r];
        let idx = room.index;
        let idxs: Vec<i32> = game.train.rooms.iter().map(|room| room.index).collect();

        // load first set of rooms on load
        if game.train.rooms.len() == 1 {
            generate!(-1, &idxs);
            generate!(1, &idxs);
            break;
        }

        // room hitbox
        let padding = 100.;
        let pos = Vec2::new(825. * idx as f32 - game.camera.x - 400. + padding / 2., 25.);
        let room_rect = Rect::new(pos.x, pos.y, 825. - padding, 500.);
        if game.cheats.debug.active {
            let color = Color::new(0.5, 0., 1., 1.);
            draw_rectangle_lines(pos.x, pos.y, room_rect.w, room_rect.h, 10., color);
        }

        // mark player in this room and generate rooms.
        // a buffer is needed to prevent player's room index jumping around during initial load.
        let buffer = get_time() - game.heist_start_time > 1.;
        if game.player.rect.intersect(room_rect) != None && buffer {
            game.player.room_index = idx;

            let second_last = game.train.rooms.len() - 3;
            if game.player.vel.x < 0. && r == 1 {
                // generate rooms to the left
                generate!(-1, &idxs);
                break;
            } else if game.player.vel.x > 0. && r > second_last {
                // generate rooms to the right
                generate!(1, &idxs);
                break;
            }
        }
    }
}

pub fn generate_cleanup(inc: i32, idxs: &Vec<i32>, game: &mut Game) {
    // remove excess rooms from opposite side
    let last = *idxs.last().unwrap();
    let target = if inc == 1 { last } else { idxs[0] };
    let allowed = vec![target - 2, target - 1, target, target + 1, target + 2];
    let rooms = &mut game.train.rooms;
    rooms.retain(|room| allowed.contains(&room.index));

    // remove idle enemeies that aren't in existing rooms
    game.enemies
        .retain(|enemy| enemy.noticed_frames >= 0 || allowed.contains(&enemy.room_index));
}

pub fn generate_room(
    inc: i32,
    idxs: &Vec<i32>,
    rooms: &mut Vec<TrainRoom>,
    room_arm: &Armature,
) -> i32 {
    let mut index: i32 = *idxs.last().unwrap();
    while idxs.contains(&index) {
        index += inc;
    }
    let armature = Armature {
        bones: room_arm.bones.clone(),
        visuals: room_arm.visuals.clone(),
        ..Default::default()
    };
    let new_room = TrainRoom { index, armature };
    rooms.push(new_room);
    rooms.sort_by(|a, b| a.index.cmp(&b.index));

    index
}

pub fn generate_enemies(enemies: &mut Vec<Enemy>, enemy_data: &Vec<Enemy>, index: i32) {
    let amount = (rand::gen_range(0., 1.) * 3. as f32).round() as i32;
    let mut spots = vec![40., -60., 160., -160.];

    for _ in 0..amount {
        let spot = (rand::gen_range(0., 1.) * (spots.len() - 1) as f32).round() as usize;
        enemies.push(enemy_data[0].clone().init());
        enemies.last_mut().unwrap().pos = Vec2::new(index as f32 * 825. + spots[spot], GROUND);
        enemies.last_mut().unwrap().room_index = index;
        spots.remove(spot);
    }
}

pub fn generate_gold(gold: &mut Vec<Gold>, index: i32) {
    let amount = (rand::gen_range(0., 1.) * 3. as f32).round() as i32;
    let mut spots = vec![40., -60., 160., -160.];

    for _ in 0..amount {
        let spot = (rand::gen_range(0., 1.) * (spots.len() - 1) as f32).round() as usize;

        // don't spawn if another gold item is already in this pos
        let pos = Vec2::new(spots[spot] + index as f32 * 825., 560.);
        let golds_pos = gold.iter().map(|gold| gold.pos).collect::<Vec<Vec2>>();
        if golds_pos.contains(&pos) {
            continue;
        }

        gold.push(Gold {
            pos,
            tex: "coins".to_string(),
            ..Default::default()
        });
        spots.remove(spot);
    }
}

pub fn render_train_wheels(train: &mut Train, camera: &Vec2, pos: Vec2) {
    for i in 0..2 {
        let options = &ConstructOptions {
            position: Vec2::new(pos.x - (i as f32 * 375.) - camera.x, pos.y - camera.y),
            scale: Vec2::new(0.3, 0.3),
            ..Default::default()
        };
        construct(&mut train.wheels, options);

        let bones = &mut train.wheels.constructed_bones;
        let styles = &vec![&train.wheels.styles[0]];
        draw(bones, &train.wheels.visuals, &train.wheels_tex, styles);
    }
}

pub fn render_train_rooms(train: &mut Train, camera: &Vec2, pos: Vec2) {
    let wheels = &mut train.wheels;
    let last_frame = wheels.animations[0].keyframes.last().unwrap().frame;
    animate(
        &mut wheels.bones,
        &mut wheels.inverse_kinematics,
        &mut wheels.visuals,
        &vec![&wheels.animations[0]],
        &vec![train.frame % last_frame],
        &vec![0],
    );

    for r in 0..train.rooms.len() {
        let room = &mut train.rooms[r];
        let options = &ConstructOptions {
            position: Vec2::new(825. * room.index as f32 - camera.x, pos.y - camera.y),
            scale: Vec2::new(0.085, 0.085),
            ..Default::default()
        };
        construct(&mut room.armature, options);

        let bones = &mut room.armature.constructed_bones;
        let styles = &vec![&train.room_arm.styles[0]];
        draw(bones, &train.room_arm.visuals, &train.room_arm_tex, styles);

        let pos = Vec2::new(825. * room.index as f32 + 175., pos.y + 375.);
        render_train_wheels(train, &camera, pos);
    }

    train.frame += 1;
}

pub fn camera(game: &mut Game) {
    let window = Vec2::new(screen_width().next_down(), screen_height().next_down());
    game.camera.x = game.player.pos.x;
    game.camera.y = 600.;
    game.camera.y -= 200.;
    game.camera -= game.camera_offset;

    go_to_zero(&mut game.camera_offset.x, 0.3);
    go_to_zero(&mut game.camera_offset.y, 0.5);

    game.camera -= window / 2.;
}

pub fn enemy_controller(
    camera: &Vec2,
    player: &mut Player,
    enemies: &mut Vec<Enemy>,
    textures: &HashMap<String, Vec<Texture2D>>,
    cheats: &Cheats,
) {
    // remove dead enemies that are off-screen
    enemies.retain(|enemy| {
        let pos = enemy.pos - *camera;
        !(enemy.health <= 0 && (pos.x < -200. || pos.x > screen_width() + 200.))
    });

    for e in 0..enemies.len() {
        let enemy = &mut enemies[e];

        // process enemy depending on its type
        if enemy.name == "bandit" {
            bandit::run(enemy, player, cheats, camera);
        }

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
}

pub async fn custom_style() {
    let default_skin = root_ui().default_skin();
    let nandaka_bytes = include_bytes!("../assets/nandaka_western.ttf");
    let font = root_ui()
        .style_builder()
        .with_font(&load_ttf_font_from_bytes(nandaka_bytes).unwrap())
        .unwrap()
        .text_color(Color::from_rgba(180, 180, 120, 255))
        .color(Color::from_rgba(0, 0, 0, 0))
        .color_hovered(Color::from_rgba(0, 0, 0, 0))
        .text_color_hovered(Color::from_rgba(180, 180, 120, 255))
        .text_color_clicked(Color::from_rgba(200, 200, 120, 255))
        .color_clicked(Color::from_rgba(0, 0, 0, 0))
        .font_size(60)
        .build();
    let skin = Skin {
        label_style: font.clone(),
        button_style: font,
        ..default_skin
    };
    root_ui().push_skin(&skin);
}

pub fn debugging(game: &Game) {
    for enemy in &game.enemies {
        let mut hitbox = enemy.hitbox;
        hitbox.move_to(hitbox.point() + enemy.pos - game.camera);
        let red = Color::new(1., 0., 0., 1.);
        draw_rectangle_lines(hitbox.x, hitbox.y, hitbox.w, hitbox.h, 5., red);
    }
}

pub fn shoot(game: &mut Game) {
    // create shot line
    let real_pos = Vec2::new(
        game.player.pos.x - game.camera.x,
        game.player.pos.y - game.camera.y - 75.,
    );
    let rel_mouse = Vec2::new(
        (game.player.aimer.x - real_pos.x) / 0.25,
        (game.player.aimer.y - real_pos.y) / 0.25,
    );
    let range = 500.;
    let mut end = rel_mouse.normalize() * range;
    let start = real_pos;
    end += start;

    if game.cheats.debug.active {
        let red = Color::new(1., 0., 0., 1.);
        draw_line(start.x, start.y, end.x, end.y, 5., red);
    }

    let mut enemy_idxs = vec![];

    for e in 0..game.enemies.len() {
        let enemy = &mut game.enemies[e];
        if enemy.noticed_frames == -1 || enemy.health <= 0 {
            continue;
        }

        // add this enemy to the list if it was hit
        let mut hitbox = enemy.hitbox;
        hitbox.move_to(hitbox.point() + enemy.pos - game.camera);
        if line_rect_inter(start, end, hitbox) {
            enemy_idxs.push(e);
        }
    }

    // get the closest hit enemy, and apply the shot only to them
    let mut closest_idx = usize::MAX;
    let mut closest_dist = 9999.;
    for idx in enemy_idxs {
        let enemy = &mut game.enemies[idx];
        let real_pos = enemy.pos;
        let diff = game.player.pos - real_pos;
        let dist = (diff.y.powi(2) + diff.x.powi(2)).sqrt();
        if dist < closest_dist {
            closest_dist = dist;
            closest_idx = idx;
        }
    }

    if closest_idx != usize::MAX {
        let enemy = &mut game.enemies[closest_idx];
        enemy.hurt = true;
        if enemy.health > 0 {
            enemy.health -= 1;

            // knock enemy backward
            enemy.vel.y = -4.;
            if enemy.pos.y >= GROUND {
                enemy.pos.y = GROUND - 1.;
            }
            let is_right = enemy.pos.x > game.player.pos.x;
            enemy.vel.x = if is_right { 3. } else { -3. };
        }
    }

    game.camera_offset.y = -5.;
}

fn line_rect_inter(start: Vec2, end: Vec2, rect: Rect) -> bool {
    let dir = end - start;

    let mut t_min: f32 = 0.;
    let mut t_max: f32 = 1.;

    // X axis
    if dir.x.abs() < f32::EPSILON {
        if start.x < rect.left() || start.x > rect.right() {
            return false;
        }
    } else {
        let t1: f32 = (rect.left() - start.x) / dir.x;
        let t2: f32 = (rect.right() - start.x) / dir.x;

        t_min = t_min.max(t1.min(t2));
        t_max = t_max.min(t1.max(t2));

        if t_min > t_max {
            return false;
        }
    }

    // Y axis
    if dir.y.abs() < f32::EPSILON {
        if start.y < rect.top() || start.y > rect.bottom() {
            return false;
        }
    } else {
        let t1 = (rect.top() - start.y) / dir.y;
        let t2 = (rect.bottom() - start.y) / dir.y;

        t_min = t_min.max(t1.min(t2));
        t_max = t_max.min(t1.max(t2));

        if t_min > t_max {
            return false;
        }
    }

    true
}

// wrapper for macroquad::play_sound
pub fn play_snd(sound: &Sound, looped: bool, volume: f32) {
    play_sound(&sound, PlaySoundParams { looped, volume });
}

pub fn go_to_zero(value: &mut f32, speed: f32) {
    if *value > 0. {
        *value -= value.min(speed);
    } else if *value < 0. {
        *value -= value.max(-speed);
    }
}
