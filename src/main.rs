use std::{collections::HashMap, io::Cursor};

use animator::{Anim, Anims};
use enemy::{Bullet, Enemy};
use macroquad::{
    audio::{PlaySoundParams, Sound, load_sound, load_sound_from_bytes, play_sound},
    prelude::*,
    rand,
    ui::{Skin, Ui, root_ui, widgets},
    window,
};
use miniquad::window::{set_mouse_cursor, set_window_position, set_window_size};
use player::Player;
use rusty_skelform::{Animation, Armature, Bone, Visuals};
use rusty_skelform_macroquad::{ConstructOptions, animate, construct, draw, load_from_memory};

mod animator;
mod bandit;
mod chests;
mod enemy;
mod enemy_data;
mod player;
mod ranger;
mod train;

const WINDOW: Vec2 = Vec2::new(1280., 600.);
const TRANSPARENT: Color = Color::new(0., 0., 0., 0.);
const FADE_END: f32 = 20.;
const MILESTONES: [(u32, &str); 3] = [
    (1000, "Gold bars!"), //
    (5000, "Chests!"),    //
    (50000, "Uhh..."),    //
];

const DANGER: [(f64, &str); 2] = [
    (0., "Bandits!"), //
    (0., "Rangers!"), //
];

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
        let params = DrawTextureParams {
            dest_size: Some(WINDOW),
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

#[derive(Default)]
pub struct Gold {
    id: usize,
    pos: Vec2,
    vel: Vec2,
    picked_up: bool,
}

#[derive(Default)]
pub struct GoldData {
    pub texture: Option<Texture2D>,
    pub snd: Option<Sound>,
    pub value: u32,
    pub scale: f32,
    pub offset: Vec2,
    pub color: Color,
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
    death: Cheat,
    room: Cheat,
}

#[derive(Default)]
pub struct Cheat {
    step: u32,
    active: bool,
}

pub struct Platform {
    rect: Rect,
    room_index: i32,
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
    gold_data: Vec<GoldData>,
    gold_amount: u32,
    gold_amount_ui: u32,
    gold_streak: u32,
    gold_last_pos: Vec2,
    goal_frame: u32,
    font: Font,
    background: Background,
    bullet_tex: Option<Texture2D>,
    bullets: Vec<Bullet>,
    crosshair: Armature,
    crosshair_tex: Vec<Texture2D>,
    platforms: Vec<Platform>,
    hat_img: Option<Texture2D>,
    is_mobile: bool,
    paused: bool,

    // see `get_milestone()` for more
    current_milestone: u32,

    // frames since the last gold item was picked up.
    // used for GOLD text glow.
    last_gold_frame: u32,

    rooms_traversed: u32,
    enemies_killed: u32,

    state: GameState,

    // Macroquad's time when the game started
    heist_start_time: f64,

    train: train::Train,
    menu: MainMenu,

    cheats: Cheats,

    // rendering stuff
    render_camera: Camera2D,
    render_target: Option<RenderTarget>,
}

fn window_conf() -> Conf {
    Conf {
        window_title: "My Game".to_owned(),
        high_dpi: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    simulate_mouse_with_touch(false);
    let mut game = Game::default();
    game.player.init_async().await;
    rand::srand(game.frame as u64);
    game.state.current = GameStates::MainMenu;
    game.state.next = GameStates::MainMenu;
    game.font = load_ttf_font_from_bytes(include_bytes!("../assets/nandaka_western.ttf")).unwrap();
    game.last_gold_frame = 99;
    game.current_milestone = 0;

    let black = include_bytes!("../assets/black.png");
    game.state.black = Some(Texture2D::from_file_with_format(black, None));

    let bullet = include_bytes!("../assets/bullet.png");
    game.bullet_tex = Some(Texture2D::from_file_with_format(bullet, None));

    let crosshair_skf = include_bytes!("../assets/crosshair.skf");
    (game.crosshair, game.crosshair_tex) = load_from_memory(crosshair_skf);

    let hat = include_bytes!("../assets/hat.png");
    game.hat_img = Some(Texture2D::from_file_with_format(hat, None));

    game.platforms.push(Platform {
        rect: Rect::new(-99999., 617., 9999999999., 10.),
        room_index: i32::MAX,
    });

    load_background(&mut game.background);

    // load train assets
    train::load_train(&mut game.train).await;

    // load menu
    load_menu(&mut game.menu);

    // load gold-related assets
    load_gold(&mut game.gold_data).await;

    // load enemy data
    enemy_data::load_enemies(&mut game.enemy_data, &mut game.enemy_textures);

    // load custom style (fonts, buttons, etc)
    custom_style().await;
    window_size();

    // render the game in a target that can be scaled for all window sizes
    let renderer = new_render_camera(WINDOW * 2.);
    game.render_camera = renderer.0;
    game.render_target = Some(renderer.1.clone());

    loop {
        set_camera(&game.render_camera);
        if !game.paused {
            clear_background(Color::from_hex(0x89c9e0));
        }

        // manage game states (main menu, game, etc)
        match game.state.current {
            GameStates::MainMenu => {
                main_menu(&mut game);
            }
            GameStates::Game => {
                if is_key_pressed(KeyCode::Escape) {
                    game.paused = !game.paused;
                }

                gaming(&mut game)
            }
            GameStates::Reset => {}
        }

        // set to mobile mode if touches are detected
        if touches().len() > 0 {
            game.is_mobile = true;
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

        // draw render target
        set_default_camera();
        if !game.paused {
            clear_background(BLACK);
        }
        let scale = (screen_width() / WINDOW.x).min(screen_height() / WINDOW.y);
        let width = WINDOW.x * scale;
        let height = WINDOW.y * scale;
        draw_texture_ex(
            &game.render_target.as_ref().unwrap().texture,
            (screen_width() - width) / 2.,
            (screen_height() - height) / 2.,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(width, height)),
                flip_y: true,
                ..Default::default()
            },
        );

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

    // ROOM cheat code
    let cheat = vec![KC::R, KC::O, KC::O, KC::M];
    if game.cheats.room.step != 4 {
        for c in 0..cheat.len() {
            cheat_key(cheat[c], c as u32, &mut game.cheats.room.step);
        }
    } else {
        let rooms = vec![KC::Key0, KC::Key1, KC::Key2, KC::Key3];
        for r in 0..rooms.len() {
            if is_key_pressed(rooms[r]) {
                game.cheats.room.step += r as u32 + 1;
                println!("{}", game.cheats.room.step);
            }
        }
    }

    // DEATH cheat code
    let cheat = vec![KC::D, KC::E, KC::A, KC::T, KC::H];
    for c in 0..cheat.len() {
        cheat_key(cheat[c], c as u32, &mut game.cheats.death.step);
    }
    if game.cheats.death.step == 5 {
        game.player.hurt(game.player.pos, 99999);
        game.cheats.death.step = 0;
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

pub async fn load_gold(gold_data: &mut Vec<GoldData>) {
    let coin_tex =
        Texture2D::from_file_with_format(include_bytes!("../assets/gold/coins.png"), None);
    let coin_snd = load_sound_from_bytes(include_bytes!("../assets/audio/coin.ogg"));
    gold_data.push(GoldData {
        texture: Some(coin_tex),
        snd: Some(coin_snd.await.unwrap()),
        scale: 0.125,
        offset: Vec2::new(-5., 0.),
        value: 100,
        color: WHITE,
    });

    let gold_bar_tex =
        Texture2D::from_file_with_format(include_bytes!("../assets/gold/goldbar.png"), None);
    let coin_snd = load_sound_from_bytes(include_bytes!("../assets/audio/coin.ogg"));
    gold_data.push(GoldData {
        texture: Some(gold_bar_tex),
        snd: Some(coin_snd.await.unwrap()),
        scale: 0.075,
        offset: Vec2::new(-20., 20.),
        value: 500,
        color: WHITE,
    });

    let hat_tex = Texture2D::from_file_with_format(include_bytes!("../assets/hat.png"), None);
    let coin_snd = load_sound_from_bytes(include_bytes!("../assets/audio/coin.ogg"));
    gold_data.push(GoldData {
        texture: Some(hat_tex),
        snd: Some(coin_snd.await.unwrap()),
        scale: 0.2,
        offset: Vec2::new(-20., 0.),
        value: 0,
        color: Color::from_rgba(85, 53, 28, 255),
    });
}

pub fn load_menu(menu: &mut MainMenu) {
    // load main menu
    let title_skf = include_bytes!("../assets/title.skf");
    (menu.sign, menu.sign_texes) = load_from_memory(title_skf);
}

pub fn window_size() {
    // account for title bars in certain OSs
    #[cfg(target_os = "macos")]
    set_window_size(WINDOW.x as u32, WINDOW.y as u32 + 29);

    #[cfg(not(target_os = "macos"))]
    set_window_size(WINDOW.x as u32, WINDOW.y as u32);
}

pub fn text_button(str: &str, x: f32, y: f32, scale: u16, color: Color, font: &Font) -> Rect {
    let rect = Rect::new(x, y, str.len() as f32 * scale as f32 / 2., 60.);
    let contains = rect.contains(mouse_pos());
    let mut out_col = BLACK;
    if contains {
        out_col = Color::new(color.r / 2., color.g / 2., color.b / 2., 1.);
    }
    text(str, x, y + scale as f32, scale, color, out_col, &font);
    rect
}

pub fn main_menu(game: &mut Game) {
    render_background(&mut game.background, &game.player.vel);

    // room background
    let params = DrawTextureParams {
        dest_size: Some(Vec2::new(1500., 1500.)),
        ..Default::default()
    };
    let tex = game.train.room_tex.as_ref().unwrap();
    draw_texture_ex(tex, -20., -20., WHITE, params);

    // Title sign
    let note_sway = (game.frame as f32 % 5.) * -10.;
    construct(
        &mut game.menu.sign,
        &ConstructOptions {
            position: Vec2::new(WINDOW.x / 2., 700.),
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

    root_ui().group(123, WINDOW, |ui| {
        set_mouse_cursor(miniquad::CursorIcon::Default);
        let pressed_enter = is_key_pressed(KeyCode::Enter);
        ui.style_builder().text_color(BLACK);
        let pos = Vec2::new(WINDOW.x / 2. + 50., 200.);
        let color = Color::new(1., 0.9, 0., 1.);
        let button = text_button("Hop in!", pos.x, pos.y, 60, color, &game.font);
        let state = button_state(button);
        if state.1 {
            set_mouse_cursor(miniquad::CursorIcon::Pointer);
        }
        if (state.0 || pressed_enter) && game.state.next != GameStates::Game {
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

    if game.paused {
        let str = if !game.is_mobile {
            "Press escape to unpause"
        } else {
            "Tap anywhere to unpause"
        };
        let center = get_text_center(str, Some(&game.font), 30, 1., 0.);
        let pos = Vec2::new(WINDOW.x / 2. - center.x, WINDOW.y / 2. - center.y);
        text(str, pos.x, pos.y, 30, WHITE, BLACK, &game.font);
        show_mouse(true);
        if game.is_mobile {
            for touch in touches() {
                if touch.phase == TouchPhase::Started {
                    game.paused = false;
                    break;
                }
            }
        }
        return;
    }

    render_background(&mut game.background, &game.player.vel);

    train::render_train_rooms(&mut game.train, &game.camera, Vec2::new(200., 620.));

    // load more rooms as player traverses train
    train::generate_train(game);

    enemy::bullet_controller(
        &mut game.bullets,
        game.bullet_tex.as_ref().unwrap(),
        &game.camera,
        &mut game.player,
    );

    // shake camera when player gets hurt
    if game.player.hurt && game.player.hurt_frame < 5 {
        let dir = if game.player.vel.x > 0. { -1. } else { 1. };
        game.camera_offset = Vec2::new(30. * dir, 10.);
    }

    // generate gold from dead enemies
    for enemy in &mut game.enemies {
        if enemy.dead_gold || enemy.health > 0 {
            continue;
        }

        let is_chest = enemy.name == "chest";

        // spawn the minimum amount of gold
        for _ in 0..enemy.dead_gold_min {
            spawn_dead_gold(
                &mut game.gold,
                enemy.pos,
                is_chest,
                game.player.life,
                game.current_milestone,
            );
        }

        // spawn max amount of gold with RNG
        for _ in 0..(enemy.dead_gold_max - enemy.dead_gold_min) {
            if rand::gen_range(0., 1.) > 0.5 {
                spawn_dead_gold(
                    &mut game.gold,
                    enemy.pos,
                    is_chest,
                    game.player.life,
                    game.current_milestone,
                );
            }
        }

        enemy.dead_gold = true;
    }

    // process all enemy logic
    enemy::background_enemy_controller(
        &game.camera,
        &mut game.player,
        &mut game.enemies,
        &mut game.bullets,
        &game.enemy_textures,
        &game.platforms,
        &game.cheats,
        &game.font,
    );

    // render gold, as well as collision with player
    gold_controller(
        &mut game.gold,
        &game.gold_data,
        &mut game.gold_streak,
        &mut game.gold_last_pos,
        &mut game.player,
        &game.camera,
        &mut game.gold_amount,
        &game.platforms,
        &mut game.last_gold_frame,
        &game.cheats,
    );

    // process all enemy logic
    enemy::foreground_enemy_controller(
        &game.camera,
        &mut game.player,
        &mut game.enemies,
        &mut game.bullets,
        &game.enemy_textures,
        &game.platforms,
        &game.cheats,
    );

    if game.player.life <= 0 {
        game_over(game);
    }

    // player controller
    player::player_controller(
        &game.camera,
        &mut game.player,
        &game.platforms,
        game.is_mobile,
    );

    taken_gold_controller(
        &mut game.gold_last_pos,
        game.last_gold_frame,
        &mut game.gold_streak,
        &game.camera,
        &game.font,
    );

    // make camera follow player
    camera(game);

    // player shooting logic
    if game.player.shot {
        shoot(game);
        game.player.shot = false;
    }

    show_mouse(false);

    // increment gold_amount_ui to the actual amount
    let inc_speed = 5;
    game.gold_amount_ui = (game.gold_amount_ui + inc_speed).min(game.gold_amount);

    let last_milestone = game.current_milestone;
    game.current_milestone = get_milestone(game.gold_amount);
    if last_milestone != game.current_milestone {
        game.goal_frame = 0;
    }

    // UI
    game_ui(&game);
    if game.is_mobile {
        mobile_controls(&mut game.player, &game.camera, &game.font, &mut game.paused);
    }

    crosshair(&mut game.crosshair, &game.crosshair_tex, &mut game.player);

    game.last_gold_frame += 1;
    game.goal_frame += 1;
}

pub fn game_over(game: &mut Game) {
    let after_fade = 180.;

    let params = DrawTextureParams {
        dest_size: Some(WINDOW),
        ..Default::default()
    };
    let col = Color::new(0., 0., 0., game.player.hurt_frame as f32 / after_fade);
    draw_texture_ex(game.state.black.as_ref().unwrap(), 0., 0., col, params);

    if game.player.hurt_frame > after_fade as u32 {
        let frame = game.player.hurt_frame - after_fade as u32;
        let params = text_params(&game.font, 30, Color::new(1., 1., 1., frame as f32 / 60.));
        let center = get_text_center("Press R to restart!", Some(&game.font), 30, 1., 0.);
        let pos = Vec2::new(WINDOW.x / 2. - center.x, WINDOW.y / 2. - center.y);
        draw_text_ex("Press R to restart!", pos.x, pos.y, params);

        if is_key_pressed(KeyCode::R) {
            game.state.change(GameStates::Reset);
        }
    }
}

pub fn restart_game(game: &mut Game) {
    game.heist_start_time = -1.;
    game.gold_amount = 0;
    game.gold_amount_ui = 0;
    game.goal_frame = 999;
    game.enemies = vec![];
    game.gold = vec![];
    game.player.init();

    let mut base_armature = Armature {
        bones: game.train.room_arm.bones.clone(),
        visuals: game.train.room_arm.visuals.clone(),
        ..Default::default()
    };
    base_armature.bones[0].hidden = false;
    game.train.rooms = vec![train::TrainRoom {
        armature: base_armature.clone(),
        index: 0,
        ..Default::default()
    }];
}

// renders background of course, but also doubles as an RNG generator (due to constant rand calls)
pub fn render_background(bg: &mut Background, player_vel: &Vec2) {
    let params = DrawTextureParams {
        dest_size: Some(Vec2::new(WINDOW.x, 200.)),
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
            pos.x = WINDOW.x + (rng * 400.);
            pos.y = 450. + (rng * 20.);
        }
        let params = DrawTextureParams {
            dest_size: Some(Vec2::new(cactus.0.width() / 5., cactus.0.height() / 5.)),
            ..Default::default()
        };
        draw_texture_ex(&cactus.0, pos.x, pos.y, Color::new(1., 1., 1., 1.), params);
    }
}

pub fn text(
    str: &str,
    x: f32,
    y: f32,
    size: u16,
    color: Color,
    outline_color: Color,
    font: &Font,
) -> (Vec2, Vec2) {
    let scale = 2. * (size as f32 / 30.);

    // draw outline
    // (down, up, left, right)
    let params = text_params(font, size, outline_color);
    let down = draw_text_ex(&str, x, y + scale, params);
    let params = text_params(font, size, outline_color);
    draw_text_ex(&str, x, y - scale, params);
    let params = text_params(font, size, outline_color);
    draw_text_ex(&str, x - scale, y, params);
    let params = text_params(font, size, outline_color);
    let right = draw_text_ex(str, x + scale, y, params);

    let params = text_params(font, size, color);
    draw_text_ex(str, x, y, params);

    (
        Vec2::new(x - scale, y - scale),
        Vec2::new(right.width, down.height),
    )
}

pub fn game_ui(game: &Game) {
    let mut row = 70.;

    let gold = format!("Gold: {}", format_num(game.gold_amount_ui));
    let glow = (game.last_gold_frame as f32 / 30.).min(1.);
    let gold_col = Color::new(1., 0.9, 0., 1.);
    let out_col = Color::new(1. - glow, 0.9 - glow, 0. - glow, 1.);
    text(&gold, 10., row, 30, gold_col, out_col, &game.font);

    row += 30.;

    // GOAL
    let goal_amount = format_num(MILESTONES[get_milestone(game.gold_amount) as usize].0);
    let goal = format!("Goal: {}", goal_amount);
    text(&goal, 10., row, 30, gold_col, BLACK, &game.font);

    // milestone flash
    let milestone_flash_length = 180.;
    if game.goal_frame < milestone_flash_length as u32 {
        let fade = (game.goal_frame as f32 / milestone_flash_length).min(1.);
        //let out_col = Color::new(1. - glow, 0.9 - glow, 0. - glow, 1. - fade);
        let out_col = Color::new(0., 0., 0., 1. - fade);
        let goal_col = Color::new(1., 0.9, 0., 1. - fade);
        let milestone = &MILESTONES[game.current_milestone as usize - 1].1;

        // draw invisible text to get dimensions
        let ms = milestone;
        let dims = text(ms, 300., row, 30, TRANSPARENT, TRANSPARENT, &game.font);

        // draw milestone text horizontally centered in the screen
        let offset = WINDOW.x / 2. - dims.1.x / 2. - 300.;
        text(milestone, offset, row, 30, goal_col, out_col, &game.font);
    }

    row += 50.;

    // TIME
    let limit = 1200.;
    let heist_time = limit - (get_time() - game.heist_start_time);
    let minutes = (heist_time / 60.).floor();
    let seconds = (heist_time % 60.).floor();
    let time = format!("time: {:02}:{:02}", minutes, seconds,);
    text(&time, 10., row, 30, WHITE, BLACK, &game.font);

    row += 15.;

    // hats for life.
    // these are translucent to not block too much of the screen.
    let mut hat_pos = Vec2::new(-40., row - 30.);
    for hat in 0..game.player.life {
        if hat % 4 == 0 {
            hat_pos.y += 30.;
            hat_pos.x = -40.;
        }
        let params = DrawTextureParams {
            dest_size: Some(game.hat_img.as_ref().unwrap().size() / 5.),
            ..Default::default()
        };

        let img = game.hat_img.as_ref().unwrap();
        let outline = 1.;
        let black = Color::from_rgba(0, 0, 0, 10);
        hat_pos.x += 45.;

        draw_texture_ex(img, hat_pos.x, hat_pos.y + outline, black, params.clone());
        draw_texture_ex(img, hat_pos.x, hat_pos.y - outline, black, params.clone());
        draw_texture_ex(img, hat_pos.x + outline, hat_pos.y, black, params.clone());
        draw_texture_ex(img, hat_pos.x - outline, hat_pos.y, black, params.clone());

        let col = Color::from_rgba(85, 53, 28, 150);
        draw_texture_ex(img, hat_pos.x, hat_pos.y, col, params);
    }
}

// returns where crosshair should be
pub fn mobile_controls(player: &mut Player, camera: &Vec2, font: &Font, paused: &mut bool) {
    player.on_mobile_ui = false;

    root_ui().group(123, WINDOW, |_| {
        player.moving_dir = 0;
        player.jumping = false;

        // movement joystick
        let move_circle = Circle::new(200., WINDOW.y - 200., 75.);
        let (_, radians, active) = virtual_joystick(move_circle, &mut player.moving_touch_id);
        if active && player.moving_touch_id != -1 {
            let angle = radians / 3.14 * 180.;
            if angle > -70. && angle < 60. {
                player.moving_dir = 1;
            } else if angle < -110. || angle > 110. {
                player.moving_dir = 2;
            }

            if angle > -135. && angle < -45. {
                player.jumping = true;
            }

            if angle < 135. && angle > 45. {
                player.drop_frame = 0;
            }
        }

        // aiming joystick
        let aim_circle = Circle::new(WINDOW.x - 200., WINDOW.y - 200., 100.);
        let last_touch_id = player.aiming_touch_id;
        let (relative_pos, _, _) = virtual_joystick(aim_circle, &mut player.aiming_touch_id);
        if player.aiming_touch_id != -1 {
            let stick_aim = relative_pos.normalize() * 200.;
            let ppos = player.pos - *camera;
            player.aimer = Vec2::new(stick_aim.x + (ppos.x), stick_aim.y + (ppos.y - 90.));
        } else if last_touch_id != -1 {
            player.shoot();
        }

        // shoot button
        let size = 20.;
        let pos = Vec2::new(WINDOW.x - 175., WINDOW.y - 350.);
        draw_circle_lines(pos.x, pos.y, size, 2., ORANGE);
        let shoot_button =
            button_state(Rect::new(pos.x - size, pos.y - size, size * 2., size * 2.));
        if shoot_button.0 {
            player.shoot();
        }

        // reload button
        let size = 20.;
        let pos = Vec2::new(WINDOW.x - 80., WINDOW.y - 300.);
        draw_circle_lines(pos.x, pos.y, size, 2., ORANGE);
        let reload_button =
            button_state(Rect::new(pos.x - size, pos.y - size, size * 2., size * 2.));
        if reload_button.0 {
            player.reload();
        }

        // pause button
        let button = text_button("II", WINDOW.x - 70., 10., 40, YELLOW, &font);
        if button_state(button).0 {
            *paused = !*paused;
        }
    });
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

pub fn text_params(font: &Font, font_size: u16, color: Color) -> TextParams {
    TextParams {
        font: Some(&font),
        font_size,
        color,
        ..Default::default()
    }
}

pub fn gold_controller(
    golds: &mut Vec<Gold>,
    gold_data: &Vec<GoldData>,
    streak: &mut u32,
    last_pos: &mut Vec2,
    player: &mut Player,
    camera: &Vec2,
    amount: &mut u32,
    platforms: &Vec<Platform>,
    last_gold_frame: &mut u32,
    cheats: &Cheats,
) {
    golds.retain(|gold| !gold.picked_up && (gold.pos.x - player.pos.x).abs() < 2000.);

    for g in 0..golds.len() {
        let gold = &mut golds[g];
        let data = &gold_data[gold.id];
        let pos = gold.pos - *camera;

        if !gold.picked_up {
            // render gold
            let params = DrawTextureParams {
                dest_size: Some(data.texture.as_ref().unwrap().size() * data.scale),
                ..Default::default()
            };
            let tex = &data.texture.as_ref().unwrap();
            let tex_pos = Vec2::new(pos.x + data.offset.x, pos.y + data.offset.y);
            draw_texture_ex(tex, tex_pos.x, tex_pos.y, data.color, params);

            // check if player is touching it
            let rect = Rect::new(gold.pos.x, gold.pos.y, 40., 40.);
            if rect.intersect(player.rect) != None {
                gold.picked_up = true;
                play_snd(&data.snd.as_ref().unwrap(), false, 0.025);
                if gold.id == 2 {
                    // this is hat - give player +1 life
                    player.life += 1;
                } else {
                    *last_gold_frame = 0;
                    *last_pos = gold.pos;
                    *streak += data.value;
                    *amount += data.value;
                }
            }
            if cheats.debug.active {
                let pos = Vec2::new(rect.x - camera.x, rect.y - camera.y);
                draw_rectangle_lines(pos.x, pos.y, rect.w, rect.h, 5., YELLOW);
            }

            // gravity
            let ground_offset = 40.;
            if let Some(y) = is_on_floor(rect, platforms, &gold.vel, false, 1.5) {
                gold.vel = Vec2::new(0., 0.);
                gold.pos.y = y - ground_offset;
            } else {
                gold.vel.y += 0.7;
            }

            gold.pos.x += gold.vel.x;
            gold.pos.y += gold.vel.y;
        }
    }
}

pub fn taken_gold_controller(
    last_pos: &mut Vec2,
    last_gold_frame: u32,
    streak: &mut u32,
    camera: &Vec2,
    font: &Font,
) {
    if last_gold_frame > 120 {
        // reset gold streak
        *streak = 0;
        return;
    }

    let opacity = (last_gold_frame as f32 / 120.).min(1.);
    last_pos.y -= 1.;
    let str = format!("${}", streak);
    let col = Color::new(1., 0.9, 0., 1. - opacity);
    let glow = (last_gold_frame as f32 / 30.).min(1.);
    let out_col = Color::new(1. - glow, 0.9 - glow, 0., 1. - opacity);
    let pos = *last_pos - *camera;
    text(&str, pos.x, pos.y, 30, col, out_col, &font);
}

pub fn camera(game: &mut Game) {
    let window = Vec2::new(screen_width().next_down(), screen_height().next_down());
    game.camera.x = game.player.pos.x - (WINDOW.x - window.x) * 0.5;
    game.camera.y = window.y * 0.66 + (WINDOW.y - window.y) * 0.15;
    game.camera -= game.camera_offset;

    go_to_zero(&mut game.camera_offset.x, 0.3);
    go_to_zero(&mut game.camera_offset.y, 0.5);

    game.camera -= window / 2.;
}

pub async fn custom_style() {
    let default_skin = root_ui().default_skin();
    let nandaka_bytes = include_bytes!("../assets/nandaka_western.ttf");

    // UI text is never displayed; it's instead used as hitbox detection for buttons
    let font = root_ui()
        .style_builder()
        .with_font(&load_ttf_font_from_bytes(nandaka_bytes).unwrap())
        .unwrap()
        .text_color(Color::from_rgba(0, 0, 0, 0))
        .color(Color::from_rgba(0, 0, 0, 0))
        .color_hovered(Color::from_rgba(0, 0, 0, 0))
        .text_color_hovered(Color::from_rgba(180, 180, 120, 0))
        .text_color_clicked(Color::from_rgba(200, 200, 120, 0))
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
        let mut hitbox = enemy.rect;
        hitbox.move_to(hitbox.point() - game.camera);
        let red = Color::new(1., 0., 0., 1.);
        draw_rectangle_lines(hitbox.x, hitbox.y, hitbox.w, hitbox.h, 5., red);
    }

    for platform in &game.platforms {
        draw_rectangle_lines(
            platform.rect.x - game.camera.x,
            platform.rect.y - game.camera.y,
            platform.rect.w,
            platform.rect.h,
            5.,
            WHITE,
        );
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
    let range = 700.;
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
        let mut hitbox = enemy.rect;
        hitbox.move_to(hitbox.point() - game.camera);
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

            if enemy.health == 0 {
                game.enemies_killed += 1;
            }

            // knock enemy backward
            if !enemy.is_static {
                enemy.vel.y = -4.;
                let is_right = enemy.pos.x > game.player.pos.x;
                enemy.vel.x = if is_right { 3. } else { -3. };
            }
        }
    }

    // automatically reload if no ammo left
    if game.player.ammo == 0 {
        game.player.reload();
    }

    game.camera_offset.y = 10.;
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

// returns exact Y value that the rect should be to stay on the floor
pub fn is_on_floor(
    rect: Rect,
    platforms: &Vec<Platform>,
    vel: &Vec2,
    dropping: bool,
    leniency: f32,
) -> Option<f32> {
    for p in 0..platforms.len() {
        let platform = &platforms[p];

        if p > 0 && dropping {
            continue;
        }

        // rect must be higher than platform to be eligible (with some leeway)
        let high_enough = rect.y + rect.h / leniency < platform.rect.y;

        if rect.intersect(platforms[p].rect) != None && high_enough {
            if p == 0 || vel.y >= 0. {
                return Some(platform.rect.y);
            }
        }
    }
    None
}

pub fn spawn_dead_gold(
    gold: &mut Vec<Gold>,
    enemy_pos: Vec2,
    is_chest: bool,
    lives: u32,
    milestone: u32,
) {
    let vel = Vec2::new(rand::gen_range(0.5, 3.), rand::gen_range(0.5, 1.));

    // small chance to spawn a hat instead of gold, in a chest
    let hat_rng = rand::gen_range(0., 1.) > 0.9;
    let vel_x = if hat_rng { 1. } else { -1. };
    if hat_rng {
        if lives < 3 {
            gold.push(Gold {
                id: 2,
                pos: Vec2::new(enemy_pos.x, enemy_pos.y - 100.),
                vel: Vec2::new(vel.x * vel_x, vel.y * -10.),
                ..Default::default()
            });
        } else if is_chest {
            // if player already has 3 lives, reward them with a gold bar
            gold.push(Gold {
                id: 1,
                pos: Vec2::new(enemy_pos.x, enemy_pos.y - 100.),
                vel: Vec2::new(vel.x * vel_x, vel.y * -10.),
                ..Default::default()
            });
        }
        return;
    }

    let vel_rng = rand::gen_range(0., 1.) > 0.5;
    let vel_x = if vel_rng { 1. } else { -1. };
    let eligible = if milestone >= 1 { 1. } else { 0. };
    gold.push(Gold {
        id: (rand::gen_range(0., 1. as f32) * eligible).round() as usize,
        pos: Vec2::new(enemy_pos.x, enemy_pos.y - 100.),
        vel: Vec2::new(vel.x * vel_x, vel.y * -10.),
        ..Default::default()
    });
}

// milestones unlock more content as more gold is accumulated.
pub fn get_milestone(gold_amount: u32) -> u32 {
    for g in 0..MILESTONES.len() {
        if gold_amount < MILESTONES[g].0 as u32 {
            return g as u32;
        }
    }
    MILESTONES.len() as u32
}

// opposite of milestones - danger upgrades over time.
// this makes the time limit worth caring about.
pub fn get_danger(heist_start_time: f64) -> u32 {
    let time = get_time() - heist_start_time;
    for t in 0..DANGER.len() {
        if time < DANGER[t].0 {
            return t as u32;
        }
    }
    DANGER.len() as u32
}

// adjusts the point for screen resolution
pub fn pointer_old(point: Vec2) -> Vec2 {
    let scale = (screen_width() / WINDOW.x).min(screen_height() / WINDOW.y);
    let offset_x = (screen_width() - WINDOW.x * scale) / 2.0;
    let offset_y = (screen_height() - WINDOW.y * scale) / 2.0;
    Vec2::new((point.x - offset_x) / scale, (point.y - offset_y) / scale)
}

pub fn pointer(point: Vec2) -> Vec2 {
    let dpi = screen_dpi_scale();

    let point = point / dpi;

    let width = screen_width();
    let height = screen_height();

    let scale = (width / WINDOW.x).min(height / WINDOW.y);

    let offset = Vec2::new(
        (width - WINDOW.x * scale) / 2.0,
        (height - WINDOW.y * scale) / 2.0,
    );

    (point - offset) / scale
}

pub fn mouse_pos() -> Vec2 {
    pointer(Vec2::new(mouse_position().0, mouse_position().1) * screen_dpi_scale())
}

pub fn button_state(rect: Rect) -> (bool, bool) {
    let mut hovered = false;
    let mut clicked = false;

    for touch in touches() {
        if rect.contains(pointer(touch.position)) {
            hovered = true;
            if touch.phase == TouchPhase::Started {
                clicked = true;
            }
        }
    }

    if rect.contains(mouse_pos()) {
        hovered = true;
        if is_mouse_button_pressed(MouseButton::Left) {
            clicked = true;
        }
    }

    (clicked, hovered)
}

pub fn crosshair(crosshair: &mut Armature, crosshair_tex: &Vec<Texture2D>, player: &mut Player) {
    if !player.reloading {
        animate(
            &mut crosshair.bones,
            &mut crosshair.inverse_kinematics,
            &mut crosshair.visuals,
            &vec![&crosshair.animations[6 - player.ammo as usize]],
            &vec![player.shot_frame],
            &vec![0],
        );
    } else {
        animate(
            &mut crosshair.bones,
            &mut crosshair.inverse_kinematics,
            &mut crosshair.visuals,
            &vec![&crosshair.animations[7]],
            &vec![((player.shot_frame) as f32 / 1.5) as u32],
            &vec![0],
        );
        if player.shot_frame == 90 {
            player.ammo = 6;
            player.reloading = false;
            player.anims.remove("Idle");
        }
    }
    construct(
        crosshair,
        &ConstructOptions {
            position: player.aimer,
            scale: Vec2::new(0.05, 0.05),
            ..Default::default()
        },
    );
    draw(
        &mut crosshair.constructed_bones,
        &crosshair.visuals,
        &crosshair_tex,
        &vec![&crosshair.styles[0]],
    );
}

pub fn virtual_joystick(joy_circle: Circle, touch_id: &mut i32) -> (Vec2, f32, bool) {
    // virtual joystick (shooting)
    draw_circle_lines(joy_circle.x, joy_circle.y, joy_circle.radius(), 2., WHITE);

    // stick
    for touch in touches() {
        if joy_circle.contains(&pointer(touch.position)) {
            *touch_id = touch.id as i32;
            break;
        }
    }

    // check if finger is still there
    if *touch_id != -1 {
        let id = *touch_id as u64;
        if touches().iter().find(|touch| touch.id == id).is_none() {
            *touch_id = -1;
        }
    }

    let mut relative_pos = Vec2::new(0., 0.);
    let mut angle = 0.;
    let mut magnitude = 0.;
    if *touch_id != -1 {
        let id = *touch_id as u64;
        let touch_pos = touches().iter().find(|t| t.id == id).unwrap().position;

        // stick follows finger, while keeping inside circle
        relative_pos = pointer(touch_pos) - joy_circle.point();
        magnitude = joy_circle.radius().min(relative_pos.length());
        let stick_pos = joy_circle.point() + relative_pos.normalize() * magnitude;
        angle = relative_pos.y.atan2(relative_pos.x);
        draw_circle_lines(stick_pos.x, stick_pos.y, 20., 2., ORANGE);
    } else {
        // idle stick
        draw_circle_lines(joy_circle.x, joy_circle.y, 20., 2., ORANGE);
    }

    (relative_pos, angle, magnitude >= joy_circle.radius())
}

pub fn new_render_camera(resolution: Vec2) -> (Camera2D, RenderTarget) {
    // render the game in a target that can be scaled for all window sizes
    let render_target = render_target(resolution.x as u32, resolution.y as u32);
    render_target.texture.set_filter(FilterMode::Linear);
    let display = Camera2D::from_display_rect(Rect::new(0.0, 0.0, WINDOW.x, WINDOW.y));
    let camera_2d = Camera2D {
        render_target: Some(render_target.clone()),
        ..display
    };
    (camera_2d, render_target)
}
