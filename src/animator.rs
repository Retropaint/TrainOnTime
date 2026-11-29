// General animation controller for SkelForm armatures.
// This can be applied generally to any other game. Copy-paste all you want! :)

use rusty_skelform::{Animation, Armature};
use rusty_skelform_macroquad::animate;

#[derive(Default, Clone)]
pub struct Anims {
    pub anims: Vec<Anim>,
}

#[derive(PartialEq, Debug, Clone)]
pub struct Anim {
    pub name: String,
    pub frame: u32,
    pub smooth: u32,
    pub is_loop: bool,
    pub cycles: u32,
}

impl Anim {
    pub fn new(name: &str, smooth: u32, is_loop: bool) -> Anim {
        Anim {
            name: name.to_string(),
            frame: 0,
            is_loop,
            smooth,
            cycles: 0,
        }
    }
}

impl Anims {
    // add a new anim to the playing list
    pub fn new(self: &mut Self, anim: Anim) {
        // don't add if anim is already playing
        if self.anims.iter().find(|a| a.name == anim.name) != None {
            return;
        }

        self.anims.push(anim)
    }

    // remove anim from the playing list
    pub fn remove(self: &mut Self, name: &str) {
        self.anims.retain(|anim| anim.name != name);
    }

    // set only 1 anim to be playing right now
    pub fn set(self: &mut Self, anim: Anim) {
        // don't set if anim is already playing
        if self.anims.iter().find(|a| a.name == anim.name) != None {
            return;
        }

        self.anims = vec![anim];
    }

    // remove all anims
    pub fn clear(self: &mut Self) {
        self.anims = vec![];
    }

    // remove all anims except for those in the exceptions list
    pub fn clear_except(self: &mut Self, exceptions: Vec<&str>) {
        self.anims.retain(|anim| {
            exceptions
                .iter()
                .map(|e| e.to_string())
                .collect::<Vec<String>>()
                .contains(&anim.name)
        });
    }

    // puts requested anim last in the array.
    // useful for animations where one is animating bones that otherwise
    // need to be prioritized by another animation.
    pub fn prioritize(self: &mut Self, name: &str) {
        let idx = self.anims.iter().position(|a| a.name == name);
        if let Some(idx) = idx {
            let anim = self.anims[idx].clone();
            self.anims.remove(idx);
            self.anims.push(anim);
        }
    }

    pub fn debug(self: &Self) {
        println!("---");
        for anim in &self.anims {
            print!("{} {}", anim.name, anim.cycles);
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
    let mut animations: Vec<&Animation> = vec![];

    for anim in anims {
        // skip animations that have more than one cycle and should only be played once
        if !anim.is_loop && anim.cycles > 0 {
            continue;
        }

        let og_animations = &armature.animations;
        let animation = og_animations.iter().find(|a| a.name == anim.name).unwrap();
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
