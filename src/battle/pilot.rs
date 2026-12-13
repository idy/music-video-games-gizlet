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
    scale: f32,
}
impl Mount {
    fn at(self, p: Vec3) -> Vec3 {
        self.origin + self.turn * p * self.scale
    }
    fn on(self, p: Vec3, q: Quat) -> Self {
        Self {
            origin: self.at(p),
            turn: self.turn * q,
            scale: self.scale,
        }
    }
    fn rod(self, b: &mut Batch, p: Vec3, q: Vec3, r: f32, c: u32) {
        b.rod(self.at(p), self.at(q), r * self.scale, c);
    }
    // Loft a shell around the local Y axis. Radii and colors are separate
    // at each cross section so the bevels shade smoothly through a turn.
    fn shell<const N: usize>(self, b: &mut Batch, sections: &[(f32, f32, f32, u32)]) {
        let arc: [(f32, f32); N] = std::array::from_fn(|j| (TAU * j as f32 / N as f32).sin_cos());
        let vertices = sections.iter().enumerate().flat_map(|(i, &(y, w, d, c))| {
            let (lo, w0, d0, _) = sections[i.saturating_sub(1)];
            let (hi, w1, d1, _) = sections[(i + 1).min(sections.len() - 1)];
            let row = arc.map(|(x, z)| {
                let normal = vec3(
                    x * (hi - lo),
                    x * x * (w0 - w1) + z * z * (d0 - d1),
                    z * (hi - lo),
                )
                .normalize_or_zero();
                (self.at(vec3(x * w, y, z * d)), self.turn * normal, c)
            });
            row.into_iter().chain([row[0]])
        });
        b.grid(N + 1, sections.len(), vertices);
    }
    fn panel(self, b: &mut Batch, shape: [Vec3; 4], color: u32, edge: u32) {
        let [a, d, v, e] = shape.map(|p| self.at(p));
        let crease = (a + v) * 0.5 + self.turn * Vec3::Z * (0.043 * self.scale);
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
                armor: 0x2862d5,
                light: MINT,
                accent: BRASS,
                sign: 1.,
            }
        } else {
            Self {
                cyan,
                shell: 0xf1345e,
                armor: 0x582269,
                light: 0xff784c,
                accent: 0xffda69,
                sign: -1.,
            }
        }
    }

    // The rival's speaker horns spiral around the outer ear cups.
    fn horn(&self, b: &mut Batch, h: Mount, side: f32) {
        const ARC: [(f32, f32); 7] = [
            (1., 0.),
            (0.5, 0.866),
            (-0.5, 0.866),
            (-1., 0.),
            (-0.5, -0.866),
            (0.5, -0.866),
            (1., 0.),
        ];
        let rings = (0..=10).flat_map(|i| {
            let u = i as f32 * 0.1;
            let (y, z) = (0.718 + u * 4.42).sin_cos();
            let normal = vec3(0., y, z);
            let r = 0.429 - 0.241 * u;
            let center = vec3(side * (0.479 + u * 0.261), 0.025, -0.134) + normal * r;
            let paint = match i {
                0 | 4 => JOINT,
                1 | 5 => 0xff7732,
                10 => WHITE,
                _ => self.accent,
            };
            ARC.into_iter().map(move |(x, v)| {
                let n = Vec3::X * x + normal * v;
                (
                    h.at(center + n * (0.148 * (1. - u) + 0.017)),
                    h.turn * n,
                    paint,
                )
            })
        });
        b.grid(7, 11, rings);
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
        let profile = [
            (-0.212, 0.503, 0.556, JOINT),
            (-0.139, 0.531, 0.613, 0x19143b),
            (0.062, 0.54, 0.627, 0x111638),
            (0.157, 0.523, 0.606, 0x43598a),
            (0.18, 0.521, 0.593, JOINT),
        ];
        let arc: [(f32, f32); 13] = std::array::from_fn(|j| ((j as f32 - 6.) * 0.241).sin_cos());
        let tilt = if self.cyan { -0.055 } else { -0.104 };
        let visor = profile.into_iter().flat_map(|(y, w, d, c)| {
            arc.iter().map(move |&(x, z)| {
                let n = h.turn * vec3(x, 1.5 * y, z).normalize();
                (h.at(vec3(x * w, y + z * tilt, z * d)), n, c)
            })
        });
        b.grid(arc.len(), profile.len(), visor);
        for j in 0..12 {
            let seam = |i: usize, v: f32| {
                let (x, z) = arc[i];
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
            b.dot(h.at(ear + Vec3::X * (0.132 * s)), 0.053 * h.scale, light);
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
                // Paired swept head vanes with a bright enamel leading edge.
                h.panel(
                    b,
                    [
                        side(0.019, 0.094, 0.618),
                        side(0.148, 0.239, 0.453),
                        side(0.119, 0.558, -0.526),
                        side(0.014, 0.466, -0.514),
                    ],
                    self.armor,
                    self.light,
                );
                h.panel(
                    b,
                    [
                        side(0.393, 0.213, 0.029),
                        side(0.452, 0.344, -0.137),
                        side(0.594, 0.51, -0.781),
                        side(0.514, 0.081, -0.442),
                    ],
                    self.shell,
                    0x47bdfa,
                );
                h.panel(
                    b,
                    [
                        side(0.491, 0.137, -0.073),
                        side(0.495, 0.038, -0.109),
                        side(0.603, 0.125, -0.774),
                        side(0.517, 0.193, -0.333),
                    ],
                    self.armor,
                    self.light,
                );
            } else {
                self.horn(b, h, s);
                h.panel(
                    b,
                    [
                        side(0.028, 0.073, 0.618),
                        side(0.247, 0.254, 0.479),
                        side(0.348, 0.481, -0.168),
                        side(0.019, 0.451, 0.171),
                    ],
                    self.armor,
                    0xff7329,
                );
            }
        }
        b.glow(h.at(vec3(0., -0.103, 0.673)), 0.358 * h.scale, light, 0.39);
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
                let y = k as f32 * 0.167;
                let tip = if self.cyan {
                    1.313 - y * 1.232
                } else {
                    0.889 - y * 0.611
                };
                let lift = if self.cyan { 0.24 + y * 0.131 } else { 0.48 };
                let fin = torso.on(
                    point(0.258, 0.647 - y, -0.261),
                    Quat::from_rotation_x(0.33 * pulse - 0.145),
                );
                let peak = point(0.447, lift - y, -tip);
                if self.cyan {
                    b.tri(
                        fin.at(peak),
                        fin.at(point(0.354, 0.127 - y, -tip * 0.77)),
                        fin.at(peak + vec3(s * 0.031, -0.071, -0.281 * pulse)),
                        self.light,
                    );
                } else {
                    // Folded fins resemble a bank of red concert horns.
                    fin.panel(
                        b,
                        [
                            point(0.071, 0.055, -0.05),
                            point(0.338, 0.279, -tip * 0.75),
                            peak,
                            point(0.451, -0.061, -tip * 0.87),
                        ],
                        self.shell,
                        0xed5a26,
                    );
                }
                fin.panel(
                    b,
                    [
                        point(0., 0.123, 0.),
                        point(0.228, 0.227, -0.124),
                        point(0.447, lift - y, -tip),
                        point(0.118, -0.104, -0.456),
                    ],
                    if k == 0 { self.shell } else { self.armor },
                    if self.cyan { self.light } else { BRASS },
                );
            }
        }
        let socket = torso.on(vec3(0., 0.508, 0.384), Quat::IDENTITY);
        socket.rod(b, Vec3::ZERO, Vec3::Z * 0.065, 0.177, JOINT);
        socket.rod(b, Vec3::ZERO, Vec3::Z * 0.075, 0.122, self.light);
        b.dot(socket.at(Vec3::Z * 0.103), 0.07 * torso.scale, WHITE);
        b.glow(
            socket.at(Vec3::Z * 0.144),
            0.32 * torso.scale,
            self.light,
            0.36 + pulse * 0.29,
        );
    }

    fn legs(&self, b: &mut Batch, body: Mount, hip: Vec3) {
        for s in [-1., 1.] {
            let side = s * self.sign;
            let spread = if self.cyan { 0.418 } else { 0.54 };
            let ankle = vec3(spread * s, 0.237, 0.317 * side);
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
            b.dot(
                body.at(knee + Vec3::Z * 0.135),
                0.135 * body.scale,
                self.armor,
            );
            b.dot(
                body.at(knee + Vec3::Z * 0.239),
                0.054 * body.scale,
                self.light,
            );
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
                0.252 * body.scale,
                self.light,
                0.627,
            );
        }
    }

    fn arm(&self, b: &mut Batch, torso: Mount, s: f32, drum: Drum) -> Vec3 {
        let Drum {
            drive,
            wind,
            victory,
            direction,
        } = drum;
        let size = torso.scale;
        let side = s * self.sign;
        let shoulder = torso.on(
            vec3(0.509 * s, 0.639, -0.015),
            Quat::from_rotation_z(-0.179 * s),
        );
        let start = shoulder.origin;

        let guard = if self.cyan {
            0.571 + 0.223 * side
        } else {
            0.514 - 0.121 * side
        };
        let pose = torso.at(vec3(
            (0.611 + 0.105 * wind) * s,
            guard + 0.194 * wind,
            0.637 + 0.117 * side - 0.311 * wind,
        ));
        let fist = pose
            .lerp(
                start + (direction * 1.102 + Vec3::Z * (-0.065 * side)) * size,
                drive,
            )
            .lerp(start + vec3(0.287 * s, 0.886, 0.33) * size, victory);
        let axis = fist - start;
        let outward = torso.turn * vec3(s * 0.635, -1., 0.);
        let hint = outward - axis * outward.dot(axis) / axis.length_squared();
        let elbow = start
            + axis * 0.5
            + hint.normalize_or_zero()
                * (0.313 * size * size - 0.25 * axis.length_squared())
                    .max(0.008 * size * size)
                    .sqrt();
        b.rod(start, elbow, 0.143 * size, JOINT);
        b.rod(elbow, fist, 0.19 * size, self.armor);
        b.dot(elbow, 0.17 * size, self.accent);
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
        if !self.cyan {
            shoulder.shell::<8>(
                b,
                &[
                    (-0.136, 0.31, 0.299, BRASS),
                    (-0.082, 0.375, 0.314, self.armor),
                    (0.128, 0.301, 0.355, self.shell),
                    (0.247, 0.183, 0.146, self.accent),
                    (0.253, 0., 0., JOINT),
                ],
            );
        }
        let normal =
            (direction + Vec3::Y * (0.187 + victory * 1.62) + Vec3::Z * (0.412 - drive * 0.304))
                .normalize();
        let gauntlet = Mount {
            origin: fist,
            turn: Quat::from_rotation_arc(Vec3::Y, normal),
            scale: size,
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
        let tip = fist + normal * (0.247 * size);
        b.ring(
            fist + normal * (0.206 * size),
            normal,
            0.223 * size,
            0.024 * size,
            self.accent,
        );
        b.rod(fist + normal * (0.22 * size), tip, 0.168 * size, JOINT);
        b.rod(tip, tip + normal * (0.01 * size), 0.111 * size, self.light);
        b.glow(
            tip + normal * (0.031 * size),
            0.381 * size,
            self.light,
            0.314 + drive * 0.57,
        );
        tip
    }
}

struct Drum {
    drive: f32,
    wind: f32,
    victory: f32,
    direction: Vec3,
}

/// In the guide the player faces the camera, so the two left-hand keys
/// drive the arm on the viewer's left. The outer keys hit a higher drum.
pub fn preview(b: &mut Batch, center: Vec3, size: f32, time: f32, lane: usize, power: f32) {
    let scale = size * 0.719;
    let stroke = sat(power);
    let left = if lane < 2 { -1. } else { 1. };
    let high = matches!(lane, 0 | 3);
    let suit = Suit::new(true);
    let body = Mount {
        origin: center - Vec3::Y * (1.36 * scale),
        turn: Quat::from_rotation_y(-0.13),
        scale,
    };
    let bob = (time * 4.672).sin();
    let hip = vec3(0.039 * bob, 1. + 0.043 * bob - 0.074 * stroke, 0.);
    let torso = body.on(
        hip,
        Quat::from_rotation_x(0.071 + 0.187 * stroke)
            * Quat::from_rotation_y(-left * stroke * 0.263),
    );
    suit.legs(b, body, hip);
    suit.torso(b, torso, stroke);
    suit.helmet(
        b,
        torso.on(
            vec3(0., 1.153, 0.071),
            Quat::from_rotation_y(0.127 + left * stroke * 0.49)
                * Quat::from_rotation_x(0.075 * bob),
        ),
    );
    for side in [-1., 1.] {
        let drive = if side == left { stroke } else { 0. };
        let dir = vec3(
            side * if high { 0.462 } else { 0.061 },
            if high { 0.167 } else { -0.407 },
            0.926,
        )
        .normalize();
        let tip = suit.arm(
            b,
            torso,
            side,
            Drum {
                drive,
                wind: 0.49 + 0.31 * bob * side,
                victory: 0.,
                direction: dir,
            },
        );
        if drive > 0. {
            let color = NOTE[lane];
            b.ring(
                tip,
                dir,
                scale * (0.724 - 0.353 * drive),
                scale * drive * 0.053,
                color,
            );
            b.glow(tip + dir * scale * 0.073, scale * 0.86, color, drive * 0.74);
        }
    }
}

pub(super) fn draw(b: &mut Batch, player: bool, g: &Game, f: &Frame, run: &Run, target: Vec3) {
    let suit = Suit::new(player);
    let strike = if player { g.player } else { g.rival };
    let gesture = g.gestures[usize::from(!player)];
    let win = player == g.won(run);
    let finale = g.finale(f);
    let victory = if win { finale } else { 0. };
    let age = f.t - strike.time;
    let hit = strike.power(f.t);
    let stun = strike.hurt(f.t) + if win { 0. } else { finale * 0.77 };
    let beat = f.beat * PI;
    let s = suit.sign;
    let surge = gesture.bloom(f.t);
    let prep = g.windup(player, f);
    let orbit = (beat + s * 0.52).sin();
    let pulse = 0.5 - 0.5 * (f.beat * TAU + 1.277 * s).cos();
    let pull = (prep + 0.381 * pulse).min(1.) * (1. - hit);
    let attack = hit * (0.25 + 0.75 * ease(age / 0.054));
    let dual = strike.keys.count_ones() == 2;
    let hand = if dual {
        0.
    } else if strike.keys & 3 != 0 {
        1.
    } else {
        -1.
    };
    let yaw = s * (if player { 0.803 } else { 0.977 } + 0.116 * orbit + 0.117 * attack);
    let bounce = if player {
        (0.159 * attack + 0.094 * surge + 0.114 * victory) * ease(age / 0.072)
    } else {
        0.
    };
    let body = Mount {
        origin: vec3(-3.758 * s, 0.009 + bounce, 0.),
        turn: Quat::from_rotation_y(yaw),
        scale: 1.,
    };
    let crouch = if player { 0.061 } else { 0.17 };
    let hip = vec3(
        0.071 * orbit,
        1.042 - crouch * pull - 0.128 * f.pulse - 0.187 * stun - 0.066 * attack,
        0.193 * attack - 0.146 * pull - 0.114 * stun,
    );
    let torso = body.on(
        hip,
        Quat::from_rotation_x(0.098 + 0.291 * attack - 0.446 * stun - 0.103 * pull)
            * Quat::from_rotation_y(s * (0.128 * orbit + 0.153 * attack * hand))
            * Quat::from_rotation_z(0.106 * beat.cos() - 0.185 * s * stun),
    );
    suit.legs(b, body, hip);
    suit.torso(b, torso, (attack + 0.675 * surge + 0.48 * pulse).min(1.3));
    let head = torso.on(
        vec3(0., 1.163, 0.068),
        Quat::from_rotation_y(s * 0.163 - s * 0.189 * attack * hand)
            * Quat::from_rotation_x(
                -0.062 + f.pulse * 0.113 - 0.101 * attack + stun * 0.823 - victory * 0.274,
            ),
    );
    suit.helmet(b, head);
    if stun > 0.01 {
        // A missed stroke visibly collapses the guard.
        for j in 0..3 {
            let p = head.at(vec3(
                -s * (0.497 + j as f32 * 0.173),
                0.112 - j as f32 * 0.303,
                -0.23,
            ));
            let offset = vec3(-s * 0.432, 0.153, 0.) * stun;
            b.tri(
                p + Vec3::Y * 0.053 * stun,
                p - Vec3::Y * 0.053 * stun,
                p + offset,
                0xff8353,
            );
        }
    }
    for (i, &arm) in gesture.hands.iter().enumerate() {
        let side = if i == 0 { 1. } else { -1. };
        let age = f.t - arm.time;
        let power = arm.power(f.t);
        let drive = power * (0.37 + 0.63 * ease(age / if player { 0.051 } else { 0.074 }));
        let high = arm.keys & 0b1001 != 0;
        let slope = if high { 0.187 } else { -0.074 };
        let direction = vec3(s, slope + side * 0.213 - stun * 0.607, 0.091).normalize();
        let pose = Drum {
            drive,
            wind: pull + 0.145 * side * orbit - stun * 0.91,
            direction,
            victory: if side < 0. {
                victory
            } else if player {
                0.438 * victory
            } else {
                0.
            },
        };
        let start = suit.arm(b, torso, side * s, pose);
        if drive > 0. {
            blast(
                b,
                start,
                target,
                age,
                power,
                side,
                mix(suit.light, GOLD, surge * 0.48),
            );
        }
    }
}

fn blast(b: &mut Batch, origin: Vec3, target: Vec3, age: f32, power: f32, side: f32, color: u32) {
    let cap = 0.18 + 0.82 * ease(age / 0.098);
    let tail = ease((age - 0.124) / 0.182);
    let normal = (target - origin).normalize();
    let mut last = origin;
    for i in 0..=14 {
        let u = tail + (cap - tail) * i as f32 / 14.;
        let arc = (u * PI).sin();
        let wave = (u * 10.37 - age * 19.143).sin();
        let p = origin.lerp(target, u) + vec3(0., arc * (side * 0.428 + wave * 0.094), arc * 0.562);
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
