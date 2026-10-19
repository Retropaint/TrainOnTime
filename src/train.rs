use rand::gen_range;

use crate::*;

#[derive(Default, Debug)]
pub struct TrainRoom {
    pub armature: Armature,
    pub index: i32,

    // the bone index that this room is associated with.
    // used to prevent the same room spawning repeatedly.
    pub room_idx: u32,
}

#[derive(Default)]
pub struct Train {
    pub room_arm: Armature,
    pub room_arm_tex: Vec<Texture2D>,
    pub wheels: Armature,
    pub wheels_tex: Vec<Texture2D>,
    pub frame: u32,
    pub rooms: Vec<TrainRoom>,
    pub noise: Option<Sound>,
    pub room_tex: Option<Texture2D>,
}

const ROOM_WIDTH: f32 = 825.;

pub async fn load_train(train: &mut Train) {
    let wheels_skf = include_bytes!("../assets/trainwheels.skf");
    (train.wheels, train.wheels_tex) = load_from_memory(wheels_skf);

    let rooms_skf = include_bytes!("../assets/trainrooms.skf");
    (train.room_arm, train.room_arm_tex) = load_from_memory(rooms_skf);

    // keep all rooms disabled on load
    for bone in &mut train.room_arm.bones {
        if bone.parent_id == -1 || bone.name == "G" {
            bone.hidden = true;
        }
    }

    let train_snd = load_sound_from_bytes(include_bytes!("../assets/audio/train.ogg"));
    train.noise = Some(train_snd.await.unwrap());
    play_snd(train.noise.as_ref().unwrap(), true, 0.1);

    let room_tex = Texture2D::from_file_with_format(include_bytes!("../assets/train.png"), None);
    train.room_tex = Some(room_tex);
}

pub fn generate_train(game: &mut Game) {
    macro_rules! generate {
        ($idx:expr, $idxs:expr) => {
            generate_cleanup(game.player.room_index, $idxs, game);
            generate_room(
                $idx,
                $idxs,
                &mut game.train.rooms,
                &game.train.room_arm,
                &mut game.gold,
                &mut game.platforms,
                &mut game.enemies,
                &mut game.enemy_data,
                game.current_milestone,
                game.heist_start_time,
                &game.cheats,
            );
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
        let pos = Vec2::new(ROOM_WIDTH * idx as f32 - 410. + padding / 2., 25.);
        let room_rect = Rect::new(pos.x, pos.y, ROOM_WIDTH - padding, 500.);
        if game.cheats.debug.active {
            let color = Color::new(0.5, 0., 1., 1.);
            let pos_x = pos.x - game.camera.x;
            draw_rectangle_lines(pos_x, pos.y, room_rect.w, room_rect.h, 10., color);
        }

        // mark player in this room and generate rooms.
        // a buffer is needed to prevent player's room index jumping around during initial load.
        let buffer = get_time() - game.heist_start_time > 1.;
        if game.player.rect.intersect(room_rect) != None && buffer {
            game.player.room_index = idx;
            game.rooms_traversed += 1;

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

pub fn generate_room(
    inc: i32,
    idxs: &Vec<i32>,
    rooms: &mut Vec<train::TrainRoom>,
    room_arm: &Armature,
    gold: &mut Vec<Gold>,
    platforms: &mut Vec<Platform>,
    enemies: &mut Vec<Enemy>,
    enemy_data: &mut Vec<Enemy>,
    milestone: u32,
    heist_start_time: f64,
    cheats: &Cheats,
) {
    let mut index: i32 = *idxs.last().unwrap();
    while idxs.contains(&index) {
        index += inc;
    }
    let armature = Armature {
        bones: room_arm.bones.clone(),
        visuals: room_arm.visuals.clone(),
        ..Default::default()
    };
    let mut new_room = train::TrainRoom {
        index,
        armature,
        ..Default::default()
    };

    // get room count
    let mut room_groups: Vec<Vec<usize>> = vec![];
    for b in 0..new_room.armature.bones.len() {
        let bone = &new_room.armature.bones[b];
        if b != 0 && bone.parent_id == -1 {
            let last_char = bone.name.chars().last().unwrap();
            let room_milestone: usize = last_char.to_string().parse().unwrap();
            while room_groups.len() == 0 || room_groups.len() - 1 < room_milestone {
                room_groups.push(vec![]);
            }
            room_groups[room_milestone as usize].push(b);
        }
    }

    // some milestones don't have an associated group; if so,
    // spawn last group with actual rooms.
    // eg; if milestone 2 doesn't rooms but milestone 1 does, spawn milestone 1 rooms
    let mut group_to_spawn = milestone as usize;
    while room_groups[group_to_spawn].len() == 0 {
        group_to_spawn -= 1;
    }

    // only enable one room (set it visible in armature)
    let group = &room_groups[group_to_spawn];
    new_room.room_idx =
        group[(rand::gen_range(0., 1.) * (group.len() - 1) as f32).round() as usize] as u32;
    let danger = get_danger(heist_start_time);
    println!("{} {} {:?}", new_room.room_idx, danger, room_groups);
    for b in 0..new_room.armature.bones.len() {
        let bone = &mut new_room.armature.bones[b];
        if b == new_room.room_idx as usize {
            bone.hidden = false;
            break;
        }
    }

    // enable elements from this room
    for b in (new_room.room_idx as usize + 1)..new_room.armature.bones.len() {
        let bone = &new_room.armature.bones[b];

        // this is the next room; stop generation
        if bone.parent_id == -1 {
            break;
        }

        // room background; ignore
        if bone.name == "BG" {
            continue;
        }

        let room_pos = ROOM_WIDTH * index as f32;

        let eligible = rand::gen_range(0., 1.) > 0.25;

        if bone.name == "Gold" && eligible {
            let eligible_gold = if milestone >= 1 { 1. } else { 0. };
            // gold spawner
            gold.push(Gold {
                id: (rand::gen_range(0., 1. as f32) * eligible_gold).round() as usize,
                pos: Vec2::new(bone.pos.x + room_pos - 20., -bone.pos.y + 300.),
                ..Default::default()
            });
        } else if bone.name == "Enemy" && eligible && danger >= 1 {
            // enemy spawner
            let eligible_enemy: f32 = if danger == 2 { 1. } else { 0. };
            let chosen = (rand::gen_range(0., 1.) * eligible_enemy).round() as usize;
            enemies.push(enemy_data[chosen].clone().init());
            enemies.last_mut().unwrap().pos = Vec2::new(bone.pos.x + room_pos, -bone.pos.y + 300.);
            enemies.last_mut().unwrap().room_index = index;
        } else if bone.name == "Platform" {
            // get right-side bone of this platform
            let end = new_room.armature.bones[b + 1].pos;

            // platform spawner
            let width = (end.x - bone.pos.x).abs();
            let platform = Platform {
                rect: Rect::new(bone.pos.x + room_pos, -bone.pos.y + 300., width, 10.),
                room_index: index,
            };

            platforms.push(platform);
        } else if bone.name.contains("Chest") {
            // chest spawner
            let chest_type = if bone.name.contains("1") {
                "basic"
            } else {
                "basic"
            }
            .to_string();

            let pos = Vec2::new(bone.pos.x + room_pos, -bone.pos.y + 300.);
            let enemy_offset = 2;
            let chosen = (rand::gen_range(0., 1.) * 0. as f32).round() as usize + enemy_offset;
            enemies.push(enemy_data[chosen].clone().init());
            enemies.last_mut().unwrap().pos = pos;
            enemies.last_mut().unwrap().room_index = index;
        }
    }

    rooms.push(new_room);
    rooms.sort_by(|a, b| a.index.cmp(&b.index));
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
            position: Vec2::new(ROOM_WIDTH * room.index as f32 - camera.x, pos.y - camera.y),
            scale: Vec2::new(1., 1.),
            ..Default::default()
        };
        construct(&mut room.armature, options);

        let bones = &mut room.armature.constructed_bones;
        let styles = &vec![&train.room_arm.styles[0]];
        draw(bones, &train.room_arm.visuals, &train.room_arm_tex, styles);

        let pos = Vec2::new(ROOM_WIDTH * room.index as f32 + 160., pos.y + 90.);
        render_train_wheels(train, &camera, pos);
    }

    train.frame += 1;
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

pub fn generate_cleanup(idx: i32, idxs: &Vec<i32>, game: &mut Game) {
    // remove excess rooms from opposite side
    let allowed = vec![idx - 2, idx - 1, idx, idx + 1, idx + 2];
    let rooms = &mut game.train.rooms;
    rooms.retain(|room| allowed.contains(&room.index));

    // remove idle enemeies that aren't in existing rooms
    game.enemies.retain(|enemy| {
        (enemy.noticed_frames >= 0 && !enemy.is_static) || allowed.contains(&enemy.room_index)
    });

    // remove platforms
    game.platforms.retain(|platform| {
        allowed.contains(&platform.room_index) || platform.room_index == i32::MAX
    })
}
