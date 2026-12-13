//! Two articulated percussion suits. The resonators on the wrists make
//! contact with the suspended crystal, one arm per hand of the chord.
use super::*;

const ENAMEL: u32 = 0xf0f7ff;
const BRASS: u32 = 0xffab37;
const JOINT: u32 = 0x141633;

#[derive(Clone, Copy)]
struct Mount {
    origin: Vec3,
    turn: Quat,
}
impl Mount {
    fn at(self, p: Vec3) -> Vec3 {
        self.origin + self.turn * p
    }
    fn on(self, p: Vec3, q: Quat) -> Self {
        Self {
            origin: self.at(p),
            turn: self.turn * q,
        }
    }
    fn rod(self, b: &mut Batch, p: Vec3, q: Vec3, r: f32, c: u32) {
        b.rod(self.at(p), self.at(q), r, c);
    }
    // Loft a shell around the local Y axis. Radii and colors are separate
    // at each cross section so the bevels shade smoothly through a turn.
    fn shell<const N: usize>(self, b: &mut Batch, sections: &[(f32, f32, f32, u32)]) {
        let arc: [(f32, f32); N] = std::array::from_fn(|j| (TAU * j as f32 / N as f32).sin_cos());
        let mut last = [(Vec3::ZERO, Vec3::Y); N];
        for (i, &(y, w, d, c)) in sections.iter().enumerate() {
            let (lo, w0, d0, c0) = sections[i.saturating_sub(1)];
            let (hi, w1, d1, _) = sections[(i + 1).min(sections.len() - 1)];
            let mut row = last;
            for (j, &(x, z)) in arc.iter().enumerate() {
                let normal = vec3(
                    x * (hi - lo),
                    x * x * (w0 - w1) + z * z * (d0 - d1),
                    z * (hi - lo),
                )
                .normalize_or_zero();
                row[j] = (self.at(vec3(x * w, y, z * d)), self.turn * normal);
            }
            if i > 0 {
                for j in 0..N {
                    let k = (j + 1) % N;
                    let (a, n) = last[j];
                    let (v, m) = last[k];
                    let (e, o) = row[k];
                    let (u, r) = row[j];
                    if w0 > 0. {
                        b.gradient([a, v, e], [n, m, o], [c0, c0, c]);
                    }
                    if w > 0. {
                        b.gradient([a, e, u], [n, o, r], [c0, c, c]);
                    }
                }
            }
            last = row;
        }
    }
    fn panel(self, b: &mut Batch, shape: [Vec3; 4], color: u32, edge: u32) {
        let [a, d, v, e] = shape.map(|p| self.at(p));
        let crease = (a + v) * 0.5 + self.turn * Vec3::Z * 0.043;
        b.tri(a, d, crease, color);
        b.gradient([d, v, crease], [Vec3::ZERO; 3], [color, edge, color]);
        b.tri(v, e, crease, edge);
        b.tri(e, a, crease, edge);
    }
}

struct Suit {
    cyan: bool,
    shell: u32,
    armor: u32,
    light: u32,
    accent: u32,
    sign: f32,
}

impl Suit {
    fn new(cyan: bool) -> Self {
        if cyan {
            Self {
                cyan,
                shell: ENAMEL,
                armor: 0x366be9,
                light: MINT,
                accent: BRASS,
                sign: 1.,
            }
        } else {
            Self {
                cyan,
                shell: 0xec386d,
                armor: 0x562775,
                light: 0xff8466,
                accent: 0xffda69,
                sign: -1.,
            }
        }
    }

    fn helmet(&self, b: &mut Batch, h: Mount) {
        let light = self.light;
        h.shell::<16>(
            b,
            &[
                (-0.393, 0., 0., JOINT),
                (-0.37, 0.314, 0.391, JOINT),
                (-0.295, 0.455, 0.506, self.shell),
                (-0.162, 0.51, 0.541, self.shell),
                (0.105, 0.52, 0.572, self.shell),
                (0.238, 0.475, 0.494, self.shell),
                (0.342, 0.368, 0.386, self.shell),
                (0.398, 0.221, 0.234, self.shell),
                (0.42, 0., 0., self.shell),
            ],
        );
        let visor = |j: i32, i: usize| {
            let (x, z) = ((j as f32 - 6.) * 0.241).sin_cos();
            let (y, w, d, c) = [
                (-0.212, 0.503, 0.556, JOINT),
                (-0.139, 0.531, 0.613, 0x19143b),
                (0.062, 0.54, 0.627, 0x111638),
                (0.157, 0.523, 0.606, 0x43598a),
                (0.18, 0.521, 0.593, JOINT),
            ][i];
            let tilt = if self.cyan { -0.055 } else { -0.104 };
            let n = h.turn * vec3(x, 1.5 * y, z).normalize();
            (h.at(vec3(x * w, y + z * tilt, z * d)), n, c)
        };
        for j in 0..12 {
            for i in 0..4 {
                let (a, n, c) = visor(j, i);
                let (u, o, _) = visor(j + 1, i);
                let (v, r, e) = visor(j + 1, i + 1);
                let (d, m, _) = visor(j, i + 1);
                b.gradient([a, u, v], [n, o, r], [c, c, e]);
                b.gradient([a, v, d], [n, r, m], [c, e, e]);
            }
            let seam = |i: i32, v: f32| {
                let (x, z) = ((i as f32 - 6.) * 0.241).sin_cos();
                h.at(vec3(
                    x * 0.553,
                    v - z * if self.cyan { 0.068 } else { 0.141 },
                    z * 0.642,
                ))
            };
            b.quad(
                seam(j, -0.006),
                seam(j, 0.038),
                seam(j + 1, 0.038),
                seam(j + 1, -0.006),
                light,
            );
        }
        // Reflected edge lights move across the visor with the helmet.
        let lens = |x: f32, y: f32| h.at(vec3(x, y, 0.645 - x * x * 0.956));
        b.quad(
            lens(-0.172, 0.071),
            lens(-0.032, 0.071),
            lens(-0.094, 0.031),
            lens(-0.224, 0.031),
            0x668aca,
        );
        for s in [-1., 1.] {
            let side = |x: f32, y, z| vec3(s * x, y, z);
            let ear = side(0.482, -0.024, -0.093);
            for (r, w, c) in [
                (0.203, 0.073, JOINT),
                (0.16, 0.113, self.accent),
                (0.098, 0.127, self.armor),
            ] {
                h.rod(b, ear, ear + Vec3::X * w * s, r, c);
            }
            b.dot(h.at(ear + Vec3::X * (0.132 * s)), 0.053, light);
            h.panel(
                b,
                [
                    side(0.386, -0.167, 0.429),
                    side(0.531, -0.068, 0.153),
                    side(0.437, -0.391, 0.23),
                    side(0.291, -0.337, 0.491),
                ],
                self.shell,
                self.armor,
            );
            if self.cyan {
                h.panel(
                    b,
                    [
                        side(0.011, 0.127, 0.578),
                        side(0.137, 0.261, 0.444),
                        side(0.127, 0.641, -0.388),
                        side(0.012, 0.435, -0.48),
                    ],
                    self.armor,
                    light,
                );
                h.panel(
                    b,
                    [
                        side(0.41, 0.161, 0.097),
                        side(0.457, 0.256, 0.019),
                        side(0.594, 0.313, -0.539),
                        side(0.502, 0.044, -0.25),
                    ],
                    self.shell,
                    0x79c6ff,
                );
            } else {
                h.panel(
                    b,
                    [
                        side(0.257, 0.217, 0.334),
                        side(0.484, 0.193, 0.157),
                        side(0.697, 0.581, -0.067),
                        side(0.356, 0.423, 0.072),
                    ],
                    self.accent,
                    0xe3433f,
                );
                h.panel(
                    b,
                    [
                        side(0.018, 0.104, 0.554),
                        side(0.21, 0.32, 0.376),
                        side(0.298, 0.526, -0.135),
                        side(0.021, 0.446, 0.065),
                    ],
                    self.armor,
                    JOINT,
                );
            }
        }
        b.glow(h.at(vec3(0., -0.103, 0.673)), 0.358, light, 0.39);
    }

    fn torso(&self, b: &mut Batch, torso: Mount, pulse: f32) {
        torso.shell::<10>(
            b,
            &[
                (-0.148, 0., 0., JOINT),
                (-0.109, 0.374, 0.244, JOINT),
                (0.098, 0.373, 0.259, self.armor),
                (0.196, 0.293, 0.221, JOINT),
                (0.296, 0.321, 0.242, JOINT),
                (0.532, 0.502, 0.315, self.armor),
                (0.704, 0.535, 0.301, self.shell),
                (0.783, 0.399, 0.232, self.shell),
                (0.801, 0.211, 0.157, JOINT),
                (0.863, 0., 0., JOINT),
            ],
        );
        for s in [-1., 1.] {
            let point = |x: f32, y, z| vec3(x * s, y, z);
            torso.panel(
                b,
                [
                    point(0., 0.588, 0.391),
                    point(0.512, 0.779, 0.13),
                    point(0.466, 0.523, 0.214),
                    point(0., 0.334, 0.329),
                ],
                self.shell,
                self.armor,
            );
            torso.panel(
                b,
                [
                    point(0., 0.693, 0.379),
                    point(0.349, 0.772, 0.237),
                    point(0.174, 0.638, 0.364),
                    point(0., 0.564, 0.409),
                ],
                self.accent,
                self.shell,
            );
            torso.rod(
                b,
                point(0., 0.157, 0.237),
                point(0.297, 0.157, 0.112),
                0.036,
                self.accent,
            );
            // Winglets open with the music.
            for k in 0..3 {
                let y = k as f32 * 0.157;
                let tip = if self.cyan {
                    1.133 - y * 1.081
                } else {
                    0.885 + y * 0.661
                };
                let lift = if self.cyan { 0.287 } else { 0.49 };
                let fin = torso.on(
                    point(0.258, 0.647 - y, -0.261),
                    Quat::from_rotation_x(-0.141 * pulse),
                );
                fin.panel(
                    b,
                    [
                        point(0., 0.123, 0.),
                        point(0.228, 0.227, -0.124),
                        point(0.447, lift - y, -tip),
                        point(0.118, -0.104, -0.456),
                    ],
                    if k == 0 { self.shell } else { self.armor },
                    self.light,
                );
            }
        }
        let socket = torso.at(vec3(0., 0.508, 0.384));
        b.rod(socket, socket + torso.turn * Vec3::Z * 0.065, 0.177, JOINT);
        b.rod(
            socket,
            socket + torso.turn * Vec3::Z * 0.075,
            0.122,
            self.light,
        );
        b.dot(socket + torso.turn * Vec3::Z * 0.103, 0.07, WHITE);
        b.glow(
            socket + torso.turn * Vec3::Z * 0.144,
            0.32,
            self.light,
            0.36 + pulse * 0.29,
        );
    }

    fn legs(&self, b: &mut Batch, body: Mount, hip: Vec3) {
        for s in [-1., 1.] {
            let side = s * self.sign;
            let ankle = vec3(0.449 * s, 0.237, 0.296 * side);
            let start = hip + vec3(0.191 * s, 0., 0.);
            let d = ankle - start;
            let outward = vec3(0.266 * s, 0., 1.);
            let hint = outward - d * outward.dot(d) / d.length_squared();
            let knee = start
                + d * 0.5
                + hint.normalize() * (0.243 - 0.25 * d.length_squared()).max(0.024).sqrt();
            body.rod(b, start, knee, 0.168, JOINT);
            let shin = body.on(
                knee,
                Quat::from_rotation_arc(Vec3::Y, (ankle - knee).normalize()),
            );
            let length = (ankle - knee).length();
            shin.shell::<8>(
                b,
                &[
                    (-0.084, 0., 0., JOINT),
                    (-0.028, 0.161, 0.166, self.armor),
                    (0.08, 0.193, 0.219, self.shell),
                    (length * 0.67, 0.21, 0.199, self.shell),
                    (length, 0.137, 0.142, self.armor),
                    (length + 0.01, 0., 0., JOINT),
                ],
            );
            let boot = body.on(ankle, Quat::from_rotation_y(0.197 * s));
            boot.shell::<8>(
                b,
                &[
                    (-0.211, 0., 0., JOINT),
                    (-0.199, 0.216, 0.341, JOINT),
                    (-0.131, 0.234, 0.36, self.light),
                    (-0.106, 0.226, 0.362, self.armor),
                    (-0.053, 0.229, 0.356, self.armor),
                    (0.074, 0.184, 0.24, self.shell),
                    (0.126, 0., 0., self.shell),
                ],
            );
            b.dot(body.at(knee + Vec3::Z * 0.135), 0.135, self.armor);
            b.dot(body.at(knee + Vec3::Z * 0.239), 0.054, self.light);
            for z in [0.161, 0.232] {
                boot.rod(
                    b,
                    vec3(-0.122, 0.061, z),
                    vec3(0.122, 0.061, z),
                    0.023,
                    self.accent,
                );
            }
            b.glow(
                body.at(ankle + vec3(0., -0.172, 0.303)),
                0.252,
                self.light,
                0.627,
            );
        }
    }

    fn arm(
        &self,
        b: &mut Batch,
        torso: Mount,
        s: f32,
        drive: f32,
        wind: f32,
        victory: f32,
    ) -> Vec3 {
        let side = s * self.sign;
        let shoulder = torso.on(
            vec3(0.509 * s, 0.639, -0.015),
            Quat::from_rotation_z(-0.179 * s),
        );
        let start = shoulder.origin;
        let direction = vec3(self.sign, 0.129, 0.19).normalize();
        let pose = torso.at(vec3(
            0.592 * s,
            0.543 + 0.187 * side + 0.166 * wind,
            0.584 + 0.196 * side - 0.178 * wind,
        ));
        let fist = pose
            .lerp(start + direction * 1.102 + Vec3::Z * (-0.089 * side), drive)
            .lerp(start + vec3(0.287 * s, 0.886, 0.33), victory);
        let axis = fist - start;
        let outward = torso.turn * vec3(s * 0.635, -1., 0.);
        let hint = outward - axis * outward.dot(axis) / axis.length_squared();
        let elbow = start
            + axis * 0.5
            + hint.normalize() * (0.313 - 0.25 * axis.length_squared()).max(0.008).sqrt();
        b.rod(start, elbow, 0.143, JOINT);
        b.rod(elbow, fist, 0.19, self.armor);
        b.dot(elbow, 0.17, self.accent);
        shoulder.shell::<9>(
            b,
            &[
                (-0.15, 0., 0., JOINT),
                (-0.138, 0.217, 0.205, self.armor),
                (-0.067, 0.255, 0.239, self.light),
                (-0.051, 0.262, 0.244, self.shell),
                (0.117, 0.215, 0.188, self.shell),
                (0.176, 0., 0., self.shell),
            ],
        );
        let normal =
            (direction + Vec3::Y * (0.187 + victory * 1.62) + Vec3::Z * (0.412 - drive * 0.304))
                .normalize();
        let gauntlet = Mount {
            origin: fist,
            turn: Quat::from_rotation_arc(Vec3::Y, normal),
        };
        gauntlet.shell::<10>(
            b,
            &[
                (-0.294, 0., 0., JOINT),
                (-0.221, 0.224, 0.211, self.armor),
                (-0.185, 0.293, 0.289, self.shell),
                (0.006, 0.298, 0.298, self.shell),
                (0.063, 0.309, 0.309, self.armor),
                (0.089, 0.317, 0.317, self.light),
                (0.147, 0.298, 0.298, JOINT),
                (0.17, 0.251, 0.251, JOINT),
                (0.201, 0.207, 0.207, self.accent),
                (0.236, 0., 0., self.light),
            ],
        );
        let tip = fist + normal * 0.247;
        b.ring(fist + normal * 0.206, normal, 0.223, 0.024, self.accent);
        b.rod(fist + normal * 0.22, tip, 0.168, JOINT);
        b.rod(tip, tip + normal * 0.01, 0.111, self.light);
        b.glow(
            tip + normal * 0.031,
            0.381,
            self.light,
            0.314 + drive * 0.57,
        );
        tip
    }
}

pub(super) fn draw(b: &mut Batch, player: bool, g: &Game, f: &Frame, run: &Run, target: Vec3) {
    let shell = Suit::new(player);
    let strike = if player { g.player } else { g.rival };
    let win = player == g.won(run);
    let finale = g.finale(f);
    let victory = if win { finale } else { 0. };
    let hit = strike.power(f.t);
    let stun = strike.hurt(f.t) + if win { 0. } else { finale * 0.66 };
    let beat = f.beat * PI;
    let wind = (0.5 - 0.5 * (f.beat * TAU + 1.239).cos()) * (1. - hit);
    let s = shell.sign;
    let yaw = s * (0.839 + 0.06 * beat.sin() + 0.078 * hit);
    let body = Mount {
        origin: vec3(-3.758 * s, 0.009, 0.),
        turn: Quat::from_rotation_y(yaw),
    };
    let hip = vec3(
        0.048 * beat.cos(),
        1.006 - 0.121 * f.pulse - 0.153 * stun + victory * 0.116,
        0.166 * hit,
    );
    let torso = body.on(
        hip,
        Quat::from_rotation_x(0.047 + hit * 0.241 - stun * 0.284 - wind * 0.052)
            * Quat::from_rotation_y(s * 0.126 * beat.sin())
            * Quat::from_rotation_z(0.067 * beat.cos()),
    );
    shell.legs(b, body, hip);
    shell.torso(b, torso, f.pulse);
    let head = torso.on(
        vec3(0., 1.159, 0.064),
        Quat::from_rotation_y(s * 0.146)
            * Quat::from_rotation_x(-0.062 + f.pulse * 0.113 + stun * 0.276 - victory * 0.32),
    );
    shell.helmet(b, head);
    for side in [1., -1.] {
        let mask = if side > 0. { 0b0011 } else { 0b1100 };
        let active = strike.keys & mask != 0;
        let drive = if active { hit } else { 0. };
        let origin = shell.arm(
            b,
            torso,
            side * s,
            drive,
            wind,
            if side < 0. { victory } else { 0. },
        );
        if drive > 0. {
            blast(
                b,
                origin,
                target,
                f.t - strike.time,
                drive,
                side,
                shell.light,
            );
        }
    }
}

fn blast(b: &mut Batch, origin: Vec3, target: Vec3, age: f32, power: f32, side: f32, color: u32) {
    let cap = ease(age / 0.124);
    let tail = ease((age - 0.082) / 0.206);
    let normal = (target - origin).normalize();
    let mut last = origin;
    for i in 0..=14 {
        let u = tail + (cap - tail) * i as f32 / 14.;
        let arc = (u * PI).sin();
        let p = origin.lerp(target, u) + vec3(0., arc * side * 0.363, arc * 0.539);
        if i > 0 {
            let w = Vec3::Y * (0.084 + 0.059 * arc) * power;
            b.quad(last - w, p - w, p + w, last + w, color);
            let hot = Vec3::Z * 0.014;
            b.quad(
                last - w * 0.381 + hot,
                p - w * 0.381 + hot,
                p + w * 0.381 + hot,
                last + w * 0.381 + hot,
                WHITE,
            );
        }
        last = p;
    }
    b.dot(last, 0.193 * power, WHITE);
    b.glow(last + Vec3::Z * 0.154, 0.676, color, power);
    if power > 0.1 {
        for i in 0..6 {
            let u = (i as f32 / 6. + age * 2.2).fract();
            let p = origin.lerp(target, u * cap)
                + vec3(0., (u * PI).sin() * (side * 0.371 + 0.171), 0.24);
            b.dot(p, 0.043 * power, color);
        }
        b.ring(origin, normal, 0.276 + age * 1.13, 0.043 * power, color);
    }
}
