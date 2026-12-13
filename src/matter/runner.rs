//! A single living piece of matter. Its four bodies share a surface,
//! but each has its own weight, gait, special move and wake. The face
//! lives on -Z: only portraits turn the whole character toward the lens.
use super::*;
mod body;
mod details;
pub(super) fn prepare() {
    body::prepare();
}

const NAVY: u32 = 0x162555;
const SUN: u32 = 0xffbd3a;
const PEARL: u32 = 0xfff9ef;
const RED: u32 = 0xff5135;

#[derive(Clone, Copy)]
struct Node {
    p: Vec3,
    q: Quat,
    s: Vec3,
}
impl Node {
    fn at(p: Vec3, q: Quat, scale: f32) -> Self {
        Self {
            p,
            q,
            s: Vec3::splat(scale),
        }
    }
    fn pos(self, v: Vec3) -> Vec3 {
        self.p + self.q * (self.s * v)
    }
    fn child(self, v: Vec3, q: Quat) -> Self {
        Self {
            p: self.pos(v),
            q: self.q * q,
            s: self.s,
        }
    }
    fn stretch(self, s: Vec3) -> Self {
        Self {
            s: self.s * s,
            ..self
        }
    }
    fn oval(self, b: &mut Batch, p: Vec3, extent: Vec3, c: u32) {
        b.orb(self.pos(p), self.s * extent, self.q, c)
    }
    fn glow(self, b: &mut Batch, p: Vec3, r: f32, c: u32, k: f32) {
        b.glow(self.pos(p), r * self.s.x, c, k)
    }
    fn dot(self, b: &mut Batch, p: Vec3, r: f32, c: u32) {
        b.dot(self.pos(p), self.s.x * r, c)
    }
    fn line(self, b: &mut Batch, p: Vec3, end: Vec3, w: f32, c: u32) {
        b.rod(self.pos(p), self.pos(end), w * self.s.x, c)
    }
}

#[derive(Clone, Copy)]
struct Avatar {
    time: f32,
    beat: f32,
    form: usize,
    previous: usize,
    transition: f32,
    action: f32,
    hurt: f32,
    reach: f32,
    portrait: bool,
    partner: bool,
}
impl Avatar {
    fn still(t: f32, form: usize) -> Self {
        Self {
            time: t,
            beat: t * 1.37,
            form,
            previous: form,
            transition: 1.,
            action: 0.,
            hurt: 0.,
            reach: 0.,
            portrait: true,
            partner: false,
        }
    }
    fn hue(&self) -> u32 {
        if self.partner {
            SUN
        } else {
            mix(COLORS[self.previous], COLORS[self.form], self.transition)
        }
    }
    fn blend(&self, values: [f32; 4]) -> f32 {
        let a = values[self.previous];
        a + (values[self.form] - a) * self.transition
    }
    fn action_for(&self, form: usize) -> f32 {
        if self.form == form {
            self.action
        } else {
            0.
        }
    }
    fn transform(&self, root: Node) -> Node {
        let a = self.action;
        let ice = self.action_for(ICE);
        let slide = self.action_for(WATER);
        let jump = self.action_for(VAPOR);
        let zap = self.action_for(PLASMA);
        let cycle = self.beat * TAU;
        let swing = cycle.sin();
        let bounce = swing * swing;
        let airborne = self.blend([0., 0., 1., 1.]);
        let squash = self.blend([0.025, 0.111, 0.053, 0.033]) * (bounce - 0.45);
        let surge = 4. * self.transition * (1. - self.transition);
        let steady = if self.portrait { 0.31 } else { 1. };
        let height = self.blend([1.20, 1.17, 1.37, 1.38])
            + (0.075 + 0.08 * airborne) * bounce * steady * (1. - a)
            + 0.092 * surge
            - 0.113 * ice
            - 0.872 * slide
            + 1.97 * jump
            + 0.17 * zap
            - 0.119 * self.hurt;
        let w = 1. - squash * 0.5 + 0.295 * slide + 0.158 * ice - 0.09 * jump + 0.14 * surge;
        let h = 1. + squash - 0.722 * slide - 0.055 * ice + 0.125 * jump
            - 0.18 * surge
            - 0.12 * self.hurt;
        let lean = (-0.071 * swing - 0.066 * (self.time * 2.51).cos()) * (1. - a) * steady;
        let roll = lean + 0.10 * ice + 0.093 * jump - 0.22 * self.hurt
            + 0.17 * zap * (self.time * 13.).sin();
        let angle = Quat::from_rotation_z(roll)
            * Quat::from_rotation_x(-0.04 - 0.177 * ice - 0.041 * slide + 0.149 * jump)
            * Quat::from_rotation_y(
                0.126 * swing * steady * (1. - a)
                    + 0.18 * ice
                    + 0.22 * zap * (self.time * 9.4).sin(),
            );
        root.child(
            vec3(
                0.042 * swing * steady,
                height,
                -0.48 * ice - 0.25 * jump - 0.16 * zap + 0.23 * self.hurt,
            ),
            angle,
        )
        .stretch(vec3(w, h, 1. + 0.43 * slide + 0.14 * ice))
    }

    fn draw(&self, b: &mut Batch, root: Node) {
        let body = self.transform(root);
        self.skin(b, body);
        self.detail(b, body);
        self.limbs(b, root, body);
        if !self.portrait {
            self.wake(b, root, body);
        }
    }

    fn limbs(&self, b: &mut Batch, root: Node, body: Node) {
        let t = self.time;
        let swing = (self.beat * TAU).sin();
        let ice = self.action_for(ICE);
        let slide = self.action_for(WATER);
        let jump = self.action_for(VAPOR);
        let zap = self.action_for(PLASMA);
        let flight = self.blend([0., 0., 1., 0.91]);
        let free = 1. - self.action;
        let hue = self.hue();
        let shoe = if self.partner { 0xfca621 } else { 0xff5924 };
        let arms = self.blend([0.938, 0.902, 1.115, 0.945]);
        let back = if self.portrait { -0.14 } else { 0.06 };
        for side in [-1., 1.] {
            let phase = side * swing;
            let step = if self.portrait { 0.24 * phase } else { phase };
            let toe = (step + 0.21).max(0.) / 1.21;
            let strides = (1. - flight) * free;
            let heel = toe * toe * 0.39 * strides;
            let air = 0.284 * flight * (1. - slide) + 0.086 * step * flight;
            let kick = step * (0.41 * strides + 0.14 * flight);
            let foot = root
                .child(
                    vec3(
                        side * (0.348 + 0.133 * ice + 0.202 * slide + 0.127 * jump),
                        0.146 + heel + air + 0.07 * ice - 0.036 * slide + 2.23 * jump + 0.32 * zap,
                        0.06 + kick + 0.25 * jump + 0.146 * slide,
                    ),
                    Quat::from_rotation_x(-heel * 1.96 - 0.52 * jump - 0.21 * flight)
                        * Quat::from_rotation_y(-side * (0.104 + 0.25 * jump)),
                )
                .stretch(vec3(1., 1. - 0.46 * slide, 1.));
            if slide < 0.84 {
                // Short elastic ankles connect the floating body to its
                // shoes. Each ankle follows the foot through toe-off.
                let foot_top = foot.pos(vec3(0., 0.107, 0.));
                let hip = body.pos(vec3(side * 0.311, -0.413, 0.008));
                b.cone(hip, foot_top, root.s.x * 0.083, root.s.x * 0.096, NAVY);
                b.rod(foot_top, foot_top.lerp(hip, 0.36), root.s.x * 0.109, PEARL);
            }
            let sneaker = foot.child(vec3(0., 0.06, -0.06), Quat::IDENTITY);
            sneaker.oval(b, vec3(0., -0.078, 0.), vec3(0.224, 0.094, 0.315), NAVY);
            sneaker.oval(b, vec3(0., -0.034, 0.), vec3(0.233, 0.093, 0.332), PEARL);
            sneaker.oval(b, vec3(0., 0.036, 0.), vec3(0.217, 0.148, 0.308), shoe);
            sneaker.oval(
                b,
                vec3(0., 0.055, if self.portrait { -0.268 } else { 0.271 }),
                vec3(0.105, 0.043, 0.03),
                SUN,
            );
            if !self.portrait {
                foot.glow(b, vec3(0., -0.077, 0.232), 0.247, hue, 0.55);
            }
            let link = if self.partner { side < 0. } else { side > 0. };
            let hold = if link { self.reach } else { 0. };
            let arm_sweep = step * 0.29 * (1. - flight) * free;
            let rest = vec3(
                side * (arms + 0.13 * phase.max(0.) + 0.113 * ice + 0.32 * jump + 0.145 * zap),
                (-0.19
                    + 0.151 * phase * free
                    + 0.12 * flight
                    + 0.191 * ice
                    + 0.44 * jump
                    + 0.223 * zap * side)
                    * free.max(0.82),
                back - arm_sweep - 0.414 * ice + 0.167 * jump + 0.05 * slide,
            );
            let local_meet = vec3(
                if self.partner { -0.98 } else { 0.94 },
                1.31 + if self.partner { 0.12 } else { 0. },
                0.04,
            );
            let wrist = body.pos(rest).lerp(root.pos(local_meet), hold);
            let glove = Node {
                p: wrist,
                q: root.q * Quat::from_rotation_z(side * (0.42 - 0.68 * jump)),
                s: root.s * vec3(1., 1. - 0.38 * slide, 1.) * (1. + 0.4 * ice + 0.24 * zap),
            };
            let elbow = body.pos(vec3(side * arms * 0.62, -0.054, 0.016));
            b.rod(elbow, wrist, root.s.y * 0.07, NAVY);
            glove.oval(b, Vec3::ZERO, vec3(0.17, 0.19, 0.18), PEARL);
            glove.oval(
                b,
                vec3(-side * 0.092, 0.11, -0.056),
                vec3(0.088, 0.098, 0.086),
                WHITE,
            );
            glove.oval(
                b,
                vec3(-side * 0.082, 0.096, 0.052),
                vec3(0.12, 0.103, 0.13),
                SUN,
            );
            if ice + zap > 0. {
                glove.glow(b, Vec3::ZERO, 0.586, hue, 0.63 * (ice + zap));
            }
            if !self.portrait && self.reach < 0.4 && slide < 0.8 {
                // The feet leave a short tapered wake instead of a rigid jet.
                let a = foot.pos(vec3(0., -0.05, 0.195));
                let w = root.q * Vec3::X * 0.052 * root.s.x;
                let end = a + root.q
                    * vec3(
                        side * 0.15,
                        -heel * 0.5,
                        0.45 + 0.252 * toe + 0.204 * (t * 9. + side).sin(),
                    )
                    * root.s.x;
                b.gradient([a - w, a + w, end], [Vec3::ZERO; 3], [WHITE, WHITE, hue]);
            }
        }
    }
}

pub fn form_portrait(
    b: &mut Batch,
    center: Vec3,
    size: f32,
    time: f32,
    form: usize,
    previous: usize,
    blend: f32,
) {
    let avatar = Avatar {
        previous,
        transition: blend,
        ..Avatar::still(time, form)
    };
    let s = size * avatar.blend([0.86, 0.835, 0.846, 0.813]);
    let root = Node::at(
        center - Vec3::Y * s * 1.25,
        Quat::from_rotation_y(PI - 0.42 + 0.13 * (time * 1.72).sin()),
        s,
    );
    avatar.draw(b, root);
}

pub fn mascot(b: &mut Batch, center: Vec3, size: f32, time: f32) {
    form_portrait(b, center, size, time, WATER, WATER, 1.);
}

pub fn pair(b: &mut Batch, center: Vec3, size: f32, t: f32) {
    let scale = size * 0.8;
    for partner in [false, true] {
        let side = if partner { 1. } else { -1. };
        let root = Node::at(
            center + vec3(0.897 * side, -1.246, -0.028 * side) * scale,
            Quat::from_rotation_y(0.055 * side),
            scale * if partner { 0.899 } else { 1. },
        );
        Avatar {
            beat: t * 1.46 + if partner { 0.52 } else { 0. },
            partner,
            portrait: false,
            reach: 1.,
            ..Avatar::still(t, WATER)
        }
        .draw(b, root);
    }
    b.glow(
        center + vec3(0., 0.073, 0.15) * scale,
        0.54 * scale,
        0xffdf72,
        0.688,
    );
}
fn shadow(b: &mut Batch, root: Node, scale: f32, track: &course::Track, sunset: f32) {
    let center = vec3(root.p.x, 0.028, root.p.z + 0.124 * sunset);
    let point = |i: i32| {
        let (x, z) = (i as f32 * TAU / 24.).sin_cos();
        let p = center
            + vec3(
                x * (0.871 - 0.247 * sunset),
                0.,
                z * (1.028 + z.max(0.) * 1.052 * sunset),
            ) * scale
                * root.s.x;
        (p, track.floor_color(p))
    };
    let core = mix(0x050925, 0x341a3d, sunset);
    let mut last = point(0);
    for i in 1..=24 {
        let next = point(i);
        b.gradient(
            [center, last.0, next.0],
            [Vec3::ZERO; 3],
            [core, last.1, next.1],
        );
        last = next;
    }
}

pub(super) fn draw(b: &mut Batch, g: &Game, f: &Frame, run: &Run, track: &course::Track) {
    let t = f.t;
    let form = g.visible_form(t);
    let action = if g.action.form == form {
        g.action.weight(t)
    } else {
        0.
    };
    // Even when the direction and A arrive together, use the new
    // silhouette for contact instead of letting the old one hit the gate.
    let u = smooth((t - g.changed) / 0.225).max(action);
    let cue = f.cue(COURSE_SECONDS);
    let reunion = smooth((cue - 117.29) / 1.69);
    let departure = smooth((cue - 6.15) / 2.06);
    let reach = if g.duet {
        smooth((cue - 119.09) / 1.01)
    } else {
        0.
    };
    let pair = if g.duet { 1. - departure + reunion } else { 0. };
    let hero = Avatar {
        time: t,
        beat: f.beat + 0.174,
        form,
        previous: g.previous,
        transition: u,
        action,
        hurt: run.hurt.max((1. - sat((t - g.rejected) / 0.24)) * 0.57),
        portrait: false,
        reach,
        partner: false,
    };
    let sway = (t * 1.618).sin() * 0.111;
    let scale = 1. - 0.175 * pair;
    let root = Node::at(
        vec3(sway * (1. - pair) - 0.75 * pair, 0., -0.093),
        Quat::from_rotation_y(-0.26 - 0.19 * sway + 0.08 * reach),
        scale,
    );
    let c = mix(hero.hue(), 0xff3d53, run.hurt);
    shadow(
        b,
        root,
        1.13 - 0.446 * g.lift(t) + 0.184 * hero.action_for(WATER),
        track,
        reunion,
    );
    if let Some(note) = f.song.notes.get(g.next) {
        let k = sat((note.t - t) / 0.836);
        let center = root.pos(Vec3::Y * 0.052);
        b.ring(center, Vec3::Y, 1.122 * scale, 0.043, c);
        b.ring(center, Vec3::Y, 1.064 * scale, 0.015, WHITE);
        if k < 1. {
            b.ring(
                center,
                Vec3::Y,
                1.122 * scale + 1.38 * k,
                0.044,
                COLORS[note.lane as usize],
            );
        }
    }
    // A player can choose the next body mid-air. Carry the remaining
    // height through that morph so even a fast switch lands naturally.
    let carry = (g.lift(t) - hero.action_for(VAPOR)).max(0.);
    let root = root.child(Vec3::Y * (carry * 1.97), Quat::IDENTITY);
    hero.draw(b, root);
    if u < 1. {
        let signal = (u * PI).sin();
        let center = root.pos(Vec3::Y * (u * 2.14 + 0.112));
        b.ring(
            center,
            vec3(0.16, 1., 0.12),
            scale * (0.61 + 0.62 * signal),
            0.065 * signal,
            c,
        );
        for j in 0..12 {
            let (x, z) = (j as f32 * TAU / 12. + u * 1.2).sin_cos();
            b.dot(
                center + vec3(x, 0.4 * z, z) * (1.24 * scale),
                0.061 * signal,
                if j % 2 == 0 { c } else { WHITE },
            );
        }
    }
    if pair > 0.04 {
        let sep = 1. - pair;
        let companion = Node::at(
            vec3(0.75 + 0.76 * sep, 0.941 * sep, -0.17 - 8.9 * sep),
            Quat::from_rotation_y(0.126),
            0.726 * pair,
        );
        shadow(b, companion, 1.1, track, reunion);
        let buddy = Avatar {
            partner: true,
            beat: hero.beat + 0.52,
            hurt: 0.,
            form: WATER,
            previous: WATER,
            transition: 1.,
            action: hero.action_for(WATER),
            ..hero
        };
        buddy.draw(b, companion);
        let core = companion.pos(vec3(0., 1.53, 0.155));
        b.glow(core, 1.35, SUN, 0.18 * pair + 0.54 * (sep * PI).sin());
        if reach > 0. {
            b.glow(vec3(0., 1.134, 0.26), 0.60 * reach, 0xffdf72, 0.74 * reach);
        }
    }
}
