use super::*;

const INK: u32 = 0x132048;
const BLUE: u32 = 0x243873;
const SNOW: u32 = 0xeafdff;
const CORAL: u32 = 0xff396e;
const GOLD: u32 = 0xffbc32;
const SOLE: u32 = 0xff8c26;

#[derive(Clone, Copy)]
struct Rig {
    at: Vec3,
    q: Quat,
    s: f32,
}

impl Rig {
    fn point(self, v: Vec3) -> Vec3 {
        self.at + self.q * (self.s * v)
    }

    fn joint(self, at: Vec3, rot: Quat) -> Self {
        Self {
            at: self.point(at),
            q: self.q * rot,
            s: self.s,
        }
    }

    fn oval(self, b: &mut Batch, center: Vec3, radii: Vec3, color: u32) {
        b.orb(self.point(center), radii * self.s, self.q, color);
    }

    fn bead(self, b: &mut Batch, center: Vec3, r: f32, color: u32) {
        b.dot(self.point(center), r * self.s, color);
    }

    fn line(self, b: &mut Batch, a: Vec3, z: Vec3, r: f32, color: u32) {
        b.rod(self.point(a), self.point(z), r * self.s, color);
    }
}

#[derive(Default)]
struct Pose {
    beat: f32,
    yaw: f32,
    lean: f32,
    jump: f32,
    step: f32,
    lift: [f32; 2],
    flap: f32,
    clap: f32,
    land: f32,
    bow: f32,
    vocal: f32,
    slip: f32,
    smile: bool,
    frozen: bool,
}

fn gesture(age: f32, hold: f32, end: f32) -> f32 {
    if age < 0.0 {
        return 0.0;
    }
    smooth(0.45 + age * 12.0) * (1.0 - smooth((age - hold) / (end - hold)))
}

impl Game {
    fn pose(&self, f: &Frame, run: &Run, dancer: usize) -> Pose {
        let delay = dancer as f32 * 0.048;
        let t = f.t - delay;
        let beat = f.beat - delay * 2.65;
        if (FREEZE..SWAY).contains(&f.t) && self.freeze != Freeze::Broken {
            return Pose {
                frozen: true,
                lean: 0.19,
                yaw: -0.18,
                lift: [0.0, 0.86],
                ..Default::default()
            };
        }
        let resting = (REST..FEVER).contains(&f.t);
        let fever = (FEVER..LAST_CHORUS).contains(&f.t);
        let mut times = if dancer == 0 { self.pressed } else { self.hit };
        // A call and response in the unscored intro teaches clap and step.
        if t < 7.5 {
            for (i, at) in [5.05_f32, 2.72, 3.49, 5.76].into_iter().enumerate() {
                if t >= at {
                    times[i] = times[i].max(at);
                }
            }
        }
        let [left, flap, clap, right] = times.map(|at| t - at);
        let step = gesture(right, 0.075, 0.34) - gesture(left, 0.075, 0.34);
        let mut lift = [0.0_f32; 2];
        // Plant the non-stepping foot in advance. Only the input produces
        // the weight transfer, light burst and follow-through.
        for (id, n) in f.song.notes.iter().enumerate().skip(self.head) {
            if n.t > t + 0.26 {
                break;
            }
            if self.done[id] || n.t <= t || n.flags & 2 != 0 {
                continue;
            }
            if n.lane == 0 || n.lane == 3 {
                let k = (n.lane / 3) as usize;
                lift[k] = (PI * (n.t - t) / 0.26).sin();
            }
        }
        let age = t - self.jump;
        let jump = if (0.0..0.35).contains(&age) {
            let u = age / 0.35;
            4.0 * u * (1.0 - u)
        } else {
            0.0
        };
        let duet = gesture(t - self.duet, 0.16, 0.42);
        let finish = smooth((t - GRAND) / 0.23);
        let bow = if resting {
            (PI * (f.t - REST) / (FEVER - REST)).sin()
        } else {
            gesture(t - GRAND - 0.38, 0.28, 0.82)
        };
        let swing = (beat * PI * 0.5).sin() * if chorus(t) { 0.116 } else { 0.076 };
        let slip = run.hurt * run.hurt;
        let slap = gesture(clap, 0.10, 0.265);
        let wing = gesture(flap, 0.085, 0.345);
        // Show the dark back on "back", turning forward in time for
        // "bright belly". The swim lines tip a successful flap forward.
        let turn = TAU * smooth((t - 19.69) / 0.72);
        let swimming = (51.57..59.85).contains(&t) || (92.13..94.55).contains(&t);
        let dip = if swimming { 0.57 * wing } else { 0.0 };
        let vocal = f
            .song
            .line(t)
            .and_then(|line| line.iter().find(|w| w.s <= t && t < w.e))
            .map_or(0.0, |word| {
                let span = (word.e - word.s).clamp(0.06, 0.32);
                (PI * ((t - word.s) / span).min(1.0)).sin().max(0.0)
            });
        let mut land = fade(left, 0.165).max(fade(right, 0.165));
        land = land.max(fade(age - 0.345, 0.19));
        Pose {
            beat,
            yaw: turn + self.spin + 0.24 * step - swing * 1.4 - duet * 0.27,
            lean: swing - step * 0.19 + slip * 0.35 - finish * 0.14,
            jump: jump * 0.236 + duet * 0.08,
            step,
            lift,
            flap: wing
                .max(jump)
                .max(duet)
                .max(finish * (1.0 - bow))
                .max(if fever { 0.63 } else { 0.0 }),
            clap: slap * (1.0 - duet),
            land,
            bow: bow + dip,
            vocal,
            slip,
            smile: resting
                || jump > 0.28
                || duet > 0.0
                || finish > 0.1
                || (slap > 0.8 && f.pulse > 0.27),
            frozen: false,
        }
    }

    pub(super) fn perform(&self, f: &Frame, b: &mut Batch, run: &Run) {
        let hero = self.pose(f, run, 0);
        cast_shadow(b, Vec3::ZERO, 1.0, hero.jump);
        penguin(b, Vec3::ZERO, 1.0, &hero, CORAL, true);
        for i in 0..2 {
            if self.joined[i] == NEVER {
                continue;
            }
            let side = if i == 0 { -1.0 } else { 1.0 };
            let arrive = smooth((f.t - self.joined[i]) / 0.57);
            let point = vec3(side * (1.346 + 1.2 * (1.0 - arrive)), 0.0, -0.72);
            let mut p = self.pose(f, run, i + 1);
            p.jump += 0.42 * (PI * arrive).sin();
            p.yaw -= side * (0.14 + TAU * (1.0 - arrive));
            cast_shadow(b, point, 0.63, p.jump);
            penguin(b, point, 0.63, &p, [0x14e2cb, 0xffab26][i], false);
        }
        for i in 2..FRIENDS {
            if self.joined[i] == NEVER {
                break;
            }
            let side = if i % 2 == 0 { -1.0 } else { 1.0 };
            let phase = if hero.frozen {
                0.0
            } else {
                hero.beat * PI - 0.47 * i as f32
            };
            let arrive = (1.0 - smooth((f.t - self.joined[i]) / 0.5)) * 0.55;
            let at = vec3(
                side * (1.326 - 0.242 * (i / 2) as f32) + phase.sin() * 0.015,
                0.133 + 0.045 * phase.cos().abs() + 0.052 * hero.flap - arrive,
                1.77,
            );
            chick(b, at, phase, COLORS[i % 4]);
        }
    }
}

fn cast_shadow(b: &mut Batch, p: Vec3, size: f32, jump: f32) {
    let r = size * (1.0 - jump * 0.68);
    for (height, spread, color) in [(0.005, 0.66, 0x78acdf), (0.01, 0.48, 0x5075be)] {
        let center = p + vec3(0.0, height, 0.062);
        let edge = |a: f32| center + vec3(a.cos(), 0.0, 0.57 * a.sin()) * (r * spread);
        let mut prev = edge(0.0);
        for i in 1..=22 {
            let next = edge(i as f32 * TAU / 22.0);
            b.tri(center, prev, next, color);
            prev = next;
        }
    }
}

// The smallest recruits make a chorus line along the lip of the rink.
fn chick(b: &mut Batch, at: Vec3, phase: f32, color: u32) {
    b.dot(at, 0.133, 0x212d61);
    b.ball(
        at + vec3(0.0, 0.004, 0.063),
        vec3(0.101, 0.098, 0.083),
        SNOW,
    );
    b.dot(at + vec3(0.0, 0.029, 0.151), 0.029, GOLD);
    b.dot(at + vec3(0.0, 0.124, 0.021), 0.041, color);
    for s in [-1.0_f32, 1.0] {
        b.dot(at + vec3(s * 0.043, 0.054, 0.132), 0.021, INK);
        b.dot(at + vec3(s * 0.054, -0.091, 0.071), 0.035, SOLE);
        b.rod(
            at + vec3(s * 0.087, 0.0, 0.02),
            at + vec3(s * 0.122, phase.sin() * 0.067 * s, 0.064),
            0.024,
            BLUE,
        );
    }
}

fn penguin(b: &mut Batch, ground: Vec3, size: f32, p: &Pose, color: u32, lead: bool) {
    let bob = if p.frozen {
        0.0
    } else {
        0.5 - 0.5 * (p.beat * TAU).cos()
    };
    let base = Rig {
        at: ground + vec3(0.092 * p.step, p.jump, 0.0) * size,
        s: size,
        q: Quat::from_rotation_y(p.yaw),
    };
    // Webbed shoes pivot independently of the head and body.
    for (k, s) in [-1.0_f32, 1.0].into_iter().enumerate() {
        let go = (p.step * s).max(0.0);
        let lift = p.lift[k];
        let foot = base.joint(
            vec3(
                s * (0.236 + 0.082 * go + p.jump * 0.18),
                0.122 + 0.171 * lift + p.jump * 0.155,
                0.169 + 0.14 * go + 0.068 * lift,
            ),
            Quat::from_rotation_y(0.31 * s) * Quat::from_rotation_x(-lift * 0.54 + p.jump * 0.93),
        );
        foot.oval(b, Vec3::ZERO, vec3(0.216, 0.124, 0.311), SOLE);
        if lead {
            foot.oval(b, vec3(0.0, 0.024, 0.044), vec3(0.204, 0.107, 0.274), GOLD);
        }
    }
    let body = base.joint(
        vec3(
            0.0,
            0.633 + 0.039 * bob - 0.065 * p.land - 0.088 * p.bow,
            0.0,
        ),
        Quat::from_rotation_z(p.lean) * Quat::from_rotation_x(0.22 * p.bow),
    );
    body.oval(b, Vec3::ZERO, vec3(0.556, 0.566, 0.463), BLUE);
    body.oval(b, vec3(0.0, -0.05, 0.19), vec3(0.466, 0.47, 0.351), SNOW);

    for s in [-1.0_f32, 1.0] {
        let wave = if p.frozen { (1.0 - s) * 0.5 } else { p.flap };
        let start = vec3(s * 0.446, 0.172, 0.08 + 0.151 * p.clap);
        let swing = (-s * p.step).max(0.0) * (1.0 - wave);
        let angle = 0.48 + 1.79 * wave + 0.19 * bob + 0.63 * swing - 0.6 * p.bow + 0.74 * p.slip;
        let open = start + vec3(s * 0.537 * angle.sin(), -0.522 * angle.cos(), 0.145);
        let close = vec3(s * 0.081, 0.01, 0.741);
        let end = open.lerp(close, p.clap);
        let span = end - start;
        let fin = body.joint(
            (start + end) * 0.5,
            Quat::from_rotation_arc(Vec3::Y, span.normalize()),
        );
        fin.oval(
            b,
            Vec3::ZERO,
            vec3(0.141, span.length() * 0.5 + 0.103, 0.137),
            BLUE,
        );
    }

    // Windblown scarf, with two gold stripes stitched across its end.
    body.oval(b, vec3(0.0, 0.23, 0.073), vec3(0.574, 0.126, 0.526), color);
    if lead {
        let scarf = body.joint(
            vec3(-0.36, 0.205, 0.412),
            Quat::from_rotation_z(-0.53 - 0.16 * bob - 0.28 * p.flap)
                * Quat::from_rotation_x(-0.34),
        );
        scarf.oval(b, vec3(0.0, -0.165, 0.0), vec3(0.108, 0.252, 0.055), color);
        for y in [-0.267_f32, -0.321] {
            b.cube(
                scarf.point(vec3(0.0, y, 0.042)),
                vec3(0.168, 0.028, 0.024) * size,
                scarf.q,
                GOLD,
            );
        }
        body.oval(
            b,
            vec3(-0.336, 0.22, 0.472),
            vec3(0.127, 0.115, 0.099),
            color,
        );
    }

    let head = body.joint(
        vec3(0.0, 0.684 - 0.022 * p.land, 0.02),
        Quat::from_rotation_z(0.43 * p.lean)
            * Quat::from_rotation_y(0.12 * p.step)
            * Quat::from_rotation_x(-0.069 + p.bow * 0.39 - p.flap * 0.086 + 0.044 * bob),
    );
    head.oval(b, Vec3::ZERO, vec3(0.661, 0.572, 0.551), BLUE);
    let blink =
        p.smile || (!p.frozen && (p.beat + if lead { 0.0 } else { 1.13 }).rem_euclid(8.0) < 0.24);
    for s in [-1.0_f32, 1.0] {
        head.oval(
            b,
            vec3(s * 0.186, -0.065, 0.276),
            vec3(0.366, 0.399, 0.348),
            SNOW,
        );
        let x = s * 0.222;
        if p.slip > 0.24 {
            for d in [-1.0_f32, 1.0] {
                head.line(
                    b,
                    vec3(x + 0.07 * s, d * 0.075, 0.634),
                    vec3(x - 0.064 * s, 0.006, 0.634),
                    0.021,
                    INK,
                );
            }
        } else if blink {
            for d in [-1.0_f32, 1.0] {
                head.line(
                    b,
                    vec3(x + d * 0.076, -0.019, 0.628),
                    vec3(x, 0.044, 0.636),
                    0.019,
                    INK,
                );
            }
        } else {
            head.oval(
                b,
                vec3(x, 0.022, 0.613),
                vec3(0.076, 0.113, 0.042),
                0x0d173b,
            );
            head.bead(b, vec3(x - 0.019, 0.061, 0.653), 0.027, 0xffffff);
            if lead {
                head.bead(b, vec3(x + 0.026, -0.017, 0.653), 0.014, 0x7dc7ff);
            }
        }
        if lead {
            head.oval(
                b,
                vec3(s * 0.362, -0.118, 0.58),
                vec3(0.091, 0.049, 0.032),
                0xff8e9e,
            );
        }
    }
    let open = if p.frozen {
        0.0
    } else {
        0.009 * bob + 0.059 * p.flap.max(p.clap).max(p.slip).max(0.78 * p.vocal)
    };
    head.oval(
        b,
        vec3(0.0, -0.149 - 0.41 * open, 0.63),
        vec3(0.104, 0.066 + 0.58 * open, 0.089),
        0x882746,
    );
    head.oval(
        b,
        vec3(0.0, -0.174 - open, 0.63),
        vec3(0.106, 0.051, 0.091),
        SOLE,
    );
    head.oval(b, vec3(0.0, -0.104, 0.633), vec3(0.141, 0.071, 0.134), GOLD);

    if lead {
        headphones(b, head, color);
    } else {
        head.bead(b, vec3(0.0, 0.571, 0.032), 0.13, color);
    }
}

fn headphones(b: &mut Batch, head: Rig, color: u32) {
    // The two rails at the top follow the shape of the skull.
    let arc = |a: f32, r: f32, z: f32| head.point(vec3(a.cos() * r * 1.09, a.sin() * r, z));
    for i in 0..18 {
        let a = i as f32 * PI / 18.0;
        let z = a + PI / 18.0;
        b.quad(
            arc(a, 0.568, -0.056),
            arc(z, 0.568, -0.056),
            arc(z, 0.629, -0.056),
            arc(a, 0.629, -0.056),
            color,
        );
        b.quad(
            arc(a, 0.629, -0.056),
            arc(z, 0.629, -0.056),
            arc(z, 0.629, -0.167),
            arc(a, 0.629, -0.167),
            0xff9b99,
        );
    }
    for s in [-1.0_f32, 1.0] {
        let ear = head.joint(
            vec3(0.645 * s, -0.02, 0.012),
            Quat::from_rotation_y(-0.32 * s),
        );
        ear.oval(b, Vec3::ZERO, vec3(0.121, 0.234, 0.222), INK);
        ear.oval(
            b,
            vec3(0.057 * s, 0.006, 0.0),
            vec3(0.119, 0.209, 0.202),
            color,
        );
        ear.oval(
            b,
            vec3(0.136 * s, 0.008, 0.0),
            vec3(0.058, 0.145, 0.144),
            GOLD,
        );
    }
    for (x, angle, r) in [(-0.029_f32, 0.54, 0.191), (0.067, -0.77, 0.136)] {
        let tuft = head.joint(vec3(x, 0.533, 0.188), Quat::from_rotation_z(angle));
        tuft.oval(b, Vec3::ZERO, vec3(0.075, r, 0.065), BLUE);
    }
}

pub fn mascot(b: &mut Batch, center: Vec3, size: f32, time: f32) {
    let beat = time * 2.65;
    let pose = Pose {
        beat,
        lean: -0.115 + 0.052 * (beat * PI * 0.5).sin(),
        yaw: 0.17 * (beat * PI * 0.25).sin(),
        flap: 0.83 + 0.15 * (beat * PI).sin(),
        lift: [0.88, 0.0],
        ..Default::default()
    };
    penguin(b, center - Vec3::Y * size, size, &pose, CORAL, true);
}
