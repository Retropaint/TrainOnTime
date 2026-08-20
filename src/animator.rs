use rusty_skelform::Armature;
use rusty_skelform_macroquad::animate;

#[derive(Default, Clone)]
pub struct Anims {
    pub anims: Vec<Anim>,
}

#[derive(PartialEq, Debug, Clone)]
pub struct Anim {
    pub idx: usize,
    pub frame: u32,
    pub smooth: u32,
    pub is_loop: bool,
    pub cycles: u32,
    pub once: bool,
}

impl Anim {
    pub fn new(idx: usize, smooth: u32, is_loop: bool, once: bool) -> Anim {
        Anim {
            idx,
            frame: 0,
            is_loop,
            smooth,
            cycles: 0,
            once,
        }
    }
}

impl Anims {
    pub fn new(self: &mut Self, anim: Anim) {
        // don't add if anim is already playing
        if self.anims.iter().find(|a| a.idx == anim.idx) != None {
            return;
        }

        self.anims.push(anim)
    }

    pub fn remove(self: &mut Self, idx: usize) {
        self.anims.retain(|anim| anim.idx != idx);
    }

    pub fn set(self: &mut Self, anim: Anim) {
        // don't set if anim is already playing
        if self.anims.iter().find(|a| a.idx == anim.idx) != None {
            return;
        }

        self.anims = vec![anim];
    }

    pub fn clear(self: &mut Self) {
        self.anims = vec![];
    }

    pub fn debug(self: &Self) {
        println!("---");
        for anim in &self.anims {
            print!("{} {}", anim.idx, anim.cycles);
            println!("")
        }
    }
}

pub fn animation_controller(armature: &mut Armature, anims: &mut Vec<Anim>) {
    if anims.len() == 0 {
        return;
    }

    let mut frames = vec![];
    let mut smooth_frames = vec![];
    let mut animations = vec![];

    for anim in anims {
        // skip animations that have more than one cycle and should only be played once
        if anim.once && anim.cycles > 0 {
            continue;
        }

        let animation = &armature.animations[anim.idx];
        let last_frame = animation.keyframes.last().unwrap().frame;

        // increase cycles if last frame was played
        if anim.frame >= last_frame - 1 {
            anim.cycles += 1;
        }

        frames.push(anim.frame % last_frame);

        // never use smooth frames for animations with more than one cycle
        smooth_frames.push(if anim.cycles == 0 { anim.smooth } else { 0 });

        animations.push(animation);

        anim.frame += 1;
    }

    if animations.len() == 0 {
        return;
    }

    animate(
        &mut armature.bones,
        &mut armature.inverse_kinematics,
        &mut armature.visuals,
        &animations,
        &frames,
        &smooth_frames,
    );
}
