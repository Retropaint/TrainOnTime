use rand::gen_range;

use crate::*;

pub struct TrainRoom {
    pub armature: Armature,
    pub index: i32,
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
            let rooms = &mut game.train.rooms;
            let index = generate_room(
                $idx,
                $idxs,
                rooms,
                &game.train.room_arm,
                &mut game.gold,
                &mut game.enemies,
                &mut game.enemy_data,
            );
            generate_cleanup($idx, $idxs, game);
            generate_enemies(&mut game.enemies, &game.enemy_data, index);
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
        let pos = Vec2::new(
            ROOM_WIDTH * idx as f32 - game.camera.x - 410. + padding / 2.,
            25.,
        );
        let room_rect = Rect::new(pos.x, pos.y, ROOM_WIDTH - padding, 500.);
        if game.cheats.debug.active {
            let color = Color::new(0.5, 0., 1., 1.);
            draw_rectangle_lines(pos.x, pos.y, room_rect.w, room_rect.h, 10., color);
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
    enemies: &mut Vec<Enemy>,
    enemy_data: &mut Vec<Enemy>,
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
    let mut new_room = train::TrainRoom { index, armature };

    // only enable one room
    let mut idx = (rand::gen_range(0., 1.) * 1. as f32).round() as i32;
    let mut room_idx: usize = 0;
    for bone in &mut new_room.armature.bones {
        if bone.parent_id == -1 {
            idx -= 1;
        }
        if idx == -1 {
            bone.hidden = false;
            room_idx = bone.id as usize + 1;
            break;
        }
    }

    // enable elements from this room
    for b in room_idx..new_room.armature.bones.len() {
        let bone = &mut new_room.armature.bones[b];

        // entering room; stop generation
        if bone.parent_id == -1 {
            break;
        }

        // room background; ignore
        if bone.name == "BG" {
            continue;
        }

        let room_pos = ROOM_WIDTH * index as f32;

        // gold spawner
        if bone.name == "G" && rand::gen_range(0., 1.) > 0.5 {
            gold.push(Gold {
                pos: Vec2::new(bone.pos.x + room_pos - 20., 560.),
                tex: "coins".to_string(),
                ..Default::default()
            });
        } else if bone.name == "E" && rand::gen_range(0., 1.) > 0.5 {
            let chosen = (rand::gen_range(0., 1.) * 1. as f32).round() as usize;
            enemies.push(enemy_data[chosen].clone().init());
            enemies.last_mut().unwrap().pos = Vec2::new(bone.pos.x + room_pos, GROUND);
            enemies.last_mut().unwrap().room_index = index;
        }
    }

    rooms.push(new_room);
    rooms.sort_by(|a, b| a.index.cmp(&b.index));

    index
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

pub fn generate_gold(gold: &mut Vec<Gold>, index: i32) {
    return;
    let amount = (rand::gen_range(0., 1.) * 3. as f32).round() as i32;
    let mut spots = vec![40., -60., 160., -160.];

    for _ in 0..amount {
        let spot = (rand::gen_range(0., 1.) * (spots.len() - 1) as f32).round() as usize;

        // don't spawn if another gold item is already in this pos
        let pos = Vec2::new(spots[spot] + index as f32 * ROOM_WIDTH, 560.);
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

pub fn generate_enemies(enemies: &mut Vec<Enemy>, enemy_data: &Vec<Enemy>, room_index: i32) {
    return;
    let amount = (rand::gen_range(0., 1.) * 3. as f32).round() as i32;
    let mut spots = vec![40., -60., 160., -160.];

    for _ in 0..amount {
        let spot = (rand::gen_range(0., 1.) * (spots.len() - 1) as f32).round() as usize;
        let chosen = (rand::gen_range(0., 1.) * 1. as f32).round() as usize;
        enemies.push(enemy_data[chosen].clone().init());
        enemies.last_mut().unwrap().pos =
            Vec2::new(room_index as f32 * ROOM_WIDTH + spots[spot], GROUND);
        enemies.last_mut().unwrap().room_index = room_index;
        spots.remove(spot);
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
