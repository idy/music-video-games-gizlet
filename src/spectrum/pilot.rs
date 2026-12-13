//! A swept-wing racing glider. Its nose points down the course (-Z), with
//! the cockpit recessed between the two spars and the engines facing aft.
use super::*;
use crate::stage::Surface;

const PEARL: u32 = 0xc0d8ed;
const CERAMIC: u32 = 0x9ebbe4;
const IRIDIUM: u32 = 0x435380;
const KEEL: u32 = 0x162147;
const SEAL: u32 = 0x0a1230;
const AMBER: u32 = 0xff8e26;
const TEAL: u32 = 0x1abfcc;
const JET_X: f32 = 0.635;
const JET_Y: f32 = -0.042;
const JET_Z: f32 = 0.848;

#[derive(Clone, Copy)]
pub(super) struct Glider {
    pub center: Vec3,
    pub size: f32,
    pub rot: Quat,
    pub time: f32,
    pub turn: f32,
    pub thrust: f32,
    pub jets: [u32; 2],
    pub flash: f32,
    pub spread: f32,
    pub hurt: f32,
}

impl Glider {
    fn p(self, x: f32, y: f32, z: f32) -> Vec3 {
        self.center + self.rot * vec3(x, y, z) * self.size
    }

    pub fn outlets(self) -> [Vec3; 2] {
        [-1., 1.].map(|s| self.p(JET_X * s, JET_Y, JET_Z))
    }

    fn light(self, side: f32) -> u32 {
        mix(self.jets[(side > 0.) as usize], RED, self.hurt)
    }

    // Join elliptical stations along the longitudinal axis. Derive normals
    // from both the cross section and the changing diameter of the shell.
    // Each station is [depth, centre height, half-width, half-height].
    fn shell(
        self,
        b: &mut Batch,
        x: f32,
        sections: &[[f32; 4]],
        paint: impl Fn(usize, usize) -> u32,
    ) {
        let ring = |i: usize| {
            let [z, y, rx, ry] = sections[i];
            let a = sections[i.saturating_sub(1)];
            let d = sections[(i + 1).min(sections.len() - 1)];
            std::array::from_fn::<_, 16, _>(|j| {
                let (s, c) = (TAU * j as f32 / 16.0).sin_cos();
                let tangent = vec3(
                    s * (d[2] - a[2]),
                    d[1] - a[1] + c * (d[3] - a[3]),
                    d[0] - a[0],
                );
                let normal = tangent
                    .cross(vec3(rx * c, -ry * s, 0.0))
                    .normalize_or_zero();
                (self.p(x + rx * s, y + ry * c, z), self.rot * normal)
            })
        };
        let mut first = ring(0);
        for i in 1..sections.len() {
            let last = ring(i);
            for j in 0..16 {
                let next = (j + 1) % 16;
                let col = paint(i, j.min(15 - j));
                let (a, p, q, d) = (first[j], first[next], last[next], last[j]);
                b.face([a.0, p.0, q.0], [a.1, p.1, q.1], col);
                b.face([a.0, q.0, d.0], [a.1, q.1, d.1], col);
            }
            first = last;
        }
    }

    fn cockpit(self, b: &mut Batch) {
        // Low, uninterrupted ventral keel with a long, bright upper spine.
        self.shell(
            b,
            0.,
            &[
                [-1.77, 0.024, 0.008, 0.009],
                [-1.51, 0.040, 0.127, 0.086],
                [-1.03, 0.052, 0.280, 0.150],
                [-0.56, 0.018, 0.381, 0.218],
                [-0.06, -0.008, 0.439, 0.256],
                [0.32, -0.033, 0.384, 0.224],
                [0.62, -0.045, 0.267, 0.182],
                [0.92, -0.019, 0.085, 0.080],
                [0.99, -0.008, 0.008, 0.008],
            ],
            |i, j| match j {
                0 if i <= 3 || i >= 6 => AMBER,
                0..=1 => PEARL,
                2 => {
                    if i == 6 {
                        AMBER
                    } else {
                        CERAMIC
                    }
                }
                3 => KEEL,
                4 => TEAL,
                _ => IRIDIUM,
            },
        );
        // Curved blue canopy under the pilot. Two broad reflections move
        // across the glass as the glider banks. Reuse the shared glass pass.
        let canopy = [
            [-1.34, 0.096, 0.018, 0.025],
            [-1.06, 0.150, 0.143, 0.131],
            [-0.73, 0.202, 0.239, 0.201],
            [-0.36, 0.196, 0.294, 0.223],
            [0.05, 0.159, 0.279, 0.161],
            [0.34, 0.119, 0.194, 0.099],
            [0.51, 0.088, 0.046, 0.029],
        ];
        b.coated_grid(
            Surface::Glass,
            13,
            canopy.len(),
            canopy
                .into_iter()
                .enumerate()
                .flat_map(|(row, [z, y, w, h])| {
                    (0..=12).map(move |i| {
                        let (s, c) = ((i as f32 - 6.) * PI / 12.).sin_cos();
                        let n = vec3(s, c, (row as f32 - 2.7) * 0.15).normalize_or_zero();
                        let stripe = (1. - (s + 0.36 - self.turn * 0.43).abs() * 4.3).max(0.);
                        let col = mix(
                            if row < 3 { 0x16619e } else { 0x09173c },
                            self.light(s),
                            0.34 * stripe,
                        );
                        (self.p(w * s, y + c * h, z), self.rot * n, col)
                    })
                }),
        );
        let hat = Self {
            size: self.size * 1.225,
            center: self.p(0.048 * self.turn, 0.437 - 0.031 * self.thrust, -0.228),
            rot: self.rot
                * Quat::from_rotation_z(0.16 * self.turn)
                * Quat::from_rotation_y(-0.20 * self.turn),
            ..self
        };
        hat.shell(
            b,
            0.,
            &[
                [-0.213, 0.004, 0.012, 0.031],
                [-0.138, 0.018, 0.143, 0.144],
                [0.005, 0.005, 0.190, 0.188],
                [0.122, -0.006, 0.154, 0.151],
                [0.183, -0.007, 0.087, 0.095],
                [0.195, -0.008, 0.006, 0.007],
            ],
            |i, j| match (i, j) {
                (_, 0) => WHITE,
                (1..=2, 2..=5) | (_, 6..=7) => SEAL,
                (_, 1) => GOLD,
                _ => AMBER,
            },
        );
        for s in [-1., 1.] {
            let cap = |x| hat.p(s * x, -0.013, 0.0);
            // Gold cheek guards and a tiny V-shaped rear running light.
            b.rod(
                hat.p(s * 0.082, 0.016, 0.178),
                hat.p(0., -0.021, 0.201),
                0.014 * self.size,
                self.light(s),
            );
            b.rod(cap(0.155), cap(0.207), self.size * 0.071, KEEL);
            b.rod(cap(0.205), cap(0.215), self.size * 0.052, ICE);
            let p = |x, y, z| self.p(s * x, y, z);
            // An amber rim on a dark shoulder yoke frames the pilot.
            b.rod(
                p(0.124, 0.377, 0.017),
                p(0.210, 0.313, 0.126),
                0.029 * self.size,
                AMBER,
            );
            b.rod(
                p(0.210, 0.313, 0.126),
                p(0.091, 0.267, 0.288),
                0.024 * self.size,
                CERAMIC,
            );
            b.rod(
                p(0.065, 0.348, 0.080),
                p(0.018, 0.320, 0.172),
                0.015 * self.size,
                ICE,
            );
            // The scalloped shoulder fairings wrap the pilot's seat.
            self.shell(
                b,
                0.30 * s,
                &[
                    [-0.89, 0.044, 0.019, 0.029],
                    [-0.44, 0.096, 0.091, 0.128],
                    [0.07, 0.134, 0.127, 0.175],
                    [0.37, 0.128, 0.081, 0.149],
                    [0.64, 0.065, 0.012, 0.015],
                ],
                |i, j| match (i, j) {
                    (_, 0..=1) => PEARL,
                    (3, 2) => AMBER,
                    (_, 2..=3) => CERAMIC,
                    _ => KEEL,
                },
            );
            b.rod(
                p(0.203, 0.231, 0.334),
                p(0.027, 0.120, 0.762),
                0.021 * self.size,
                ICE,
            );
        }
        // Slotted deck behind the cockpit.
        for i in 0..4 {
            let u = i as f32;
            let x = 0.164 - u * 0.019;
            let z = 0.35 + 0.075 * u;
            let y = 0.219 - 0.021 * u;
            b.cube(
                self.p(0., y, z),
                vec3(2. * x, 0.031, 0.039) * self.size,
                self.rot * Quat::from_rotation_x(0.25),
                SEAL,
            );
        }
    }

    // One articulated feather. Stations are [span, height, leading edge,
    // trailing edge, thickness]. The front and rear hinges move differently
    // under load, like a glider twisting its wingtips to turn.
    fn vane(self, b: &mut Batch, s: f32, feather: usize, sections: &[[f32; 5]]) {
        let hue = mix(self.light(s), WHITE, 0.12 + 0.38 * self.flash);
        let flex = 0.060 * (self.time * 4.1 - feather as f32 * 0.48).sin()
            + 0.051 * self.thrust
            + 0.069 * self.flash
            + 0.158 * s * self.turn;
        let extend = self.spread * [0.61, 0.54, 0.47, 0.13][feather];
        let point = |[x, y, a, d, h]: [f32; 5], t: f32, crown: f32| {
            let reach = (x - 0.74).max(0.0);
            let fan = self.spread * [0.29, 0.13, -0.075, 0.065][feather];
            self.p(
                s * (x + reach * extend),
                y + crown * h + reach * (flex * (t + 0.2) + fan),
                a + (d - a) * t + reach * self.spread * t * 0.20,
            )
        };
        let profile = [
            (0., 0.),
            (0.055, 0.57),
            (0.17, 0.91),
            (0.34, 1.),
            (0.66, 0.86),
            (0.80, 0.63),
            (0.885, 0.43),
            (0.94, 0.22),
            (1., 0.),
            (0.48, -0.65),
            (0., 0.),
        ];
        let base = [
            PEARL,
            mix(0x267cc8, hue, 0.49),
            mix(0x8ab9eb, hue, 0.33),
            AMBER,
        ][feather];
        for (i, pair) in sections.windows(2).enumerate() {
            let outer = i + 2 == sections.len();
            let a = pair[0];
            let d = pair[1];
            for (j, band) in profile.windows(2).enumerate() {
                let p = point(a, band[0].0, band[0].1);
                let q = point(a, band[1].0, band[1].1);
                let r = point(d, band[1].0, band[1].1);
                let w = point(d, band[0].0, band[0].1);
                let n = (q - p).cross(w - p).normalize_or_zero() * s;
                let col = match j {
                    0 | 6 => hue,
                    1 if feather == 0 || feather == 3 => AMBER,
                    1 | 7 => IRIDIUM,
                    5 => SEAL,
                    8 => IRIDIUM,
                    9 => CERAMIC,
                    _ if outer && feather == 0 => 0x79f4fb,
                    _ => base,
                };
                if j == 0 || j == 6 {
                    b.quad(p, q, r, w, col);
                } else if (2..=4).contains(&j) {
                    // Satin panels reflect a narrow moving highlight. Keep the
                    // edge profile legible even when banking into the sunrise.
                    let facing = n.dot(vec3(-0.42, 0.74, 0.53)).max(0.);
                    let pearlescent = mix(col, 0x435491, 0.29 * (1. - facing));
                    let rim = mix(pearlescent, 0xe9faff, facing * 0.59);
                    let rear = mix(pearlescent, IRIDIUM, 0.46);
                    let underside = [rear, rim, pearlescent, rear];
                    let c = underside[j - 2];
                    let d = underside[j - 1];
                    let flare = 0.13 + 0.37 * self.flash + 0.17 * self.turn.abs();
                    let reflected = if feather == 3 { GOLD } else { hue };
                    let eo = mix(d, reflected, flare);
                    b.gradient([p, q, r], [Vec3::ZERO; 3], [c, d, eo]);
                    b.gradient(
                        [p, r, w],
                        [Vec3::ZERO; 3],
                        [c, eo, mix(c, reflected, flare)],
                    );
                } else {
                    b.face([p, q, r], [n; 3], col);
                    b.face([p, r, w], [n; 3], col);
                }
            }
            if self.spread > 0.01 && feather < 3 {
                let p = point(d, 0.63, 1.1) + Vec3::Z * 0.19 * self.size;
                b.glow(p, 0.41 * self.size, hue, 0.11 * self.spread);
            }
        }
        if feather == 0 || feather == 1 {
            // Fine split stripes follow the bevel of the outboard panels.
            for d in [0.0, 0.102] {
                let point_at = |u: f32, v: f32| {
                    let a = sections[2];
                    let e = sections[3];
                    let station = std::array::from_fn(|j| a[j] + (e[j] - a[j]) * u);
                    point(station, v, 1.15)
                };
                b.quad(
                    point_at(d + 0.14, 0.19),
                    point_at(d + 0.20, 0.19),
                    point_at(d + 0.49, 0.64),
                    point_at(d + 0.43, 0.64),
                    if feather == 0 { 0x3877b7 } else { WHITE },
                );
            }
        }
        let tip = point(*sections.last().unwrap(), 0.5, 0.5);
        b.glow(tip, (0.172 + 0.14 * self.spread) * self.size, hue, 0.68);
        b.dot(tip, self.size * 0.029, WHITE);
        if feather < 3 {
            // Each panel leaves a short, independently tapered wake. The
            // outside wing fans further into the stream during a hard turn.
            let impulse = (0.24 + 0.58 * self.flash + 0.36 * self.thrust - 0.27 * self.turn * s
                + 0.57 * self.spread)
                .clamp(0., 1.3);
            let len = impulse * (0.88 - feather as f32 * 0.113);
            let aft = self.rot * vec3(s * 0.16, -0.23, 1.) * self.size;
            let width = self.rot * Vec3::X * self.size * 0.031 * impulse;
            let end = tip + aft * len;
            b.gradient(
                [tip - width, tip + width, end],
                [Vec3::ZERO; 3],
                [WHITE, hue, mix(KEEL, hue, 0.62)],
            );
            b.glow(
                tip + aft * len * 0.30,
                0.23 * self.size,
                hue,
                0.31 * impulse,
            );
        }
    }

    fn wing(self, b: &mut Batch, s: f32) {
        self.vane(
            b,
            s,
            0,
            &[
                [0.173, 0.029, -1.121, -0.10, 0.082],
                [0.690, 0.042, -1.146, -0.014, 0.129],
                [0.998, 0.024, -0.913, 0.051, 0.121],
                [1.315, 0.065, -0.627, 0.186, 0.096],
                [1.702, 0.227, -0.258, 0.330, 0.062],
                [1.934, 0.422, 0.044, 0.390, 0.031],
                [2.158, 0.764, 0.184, 0.229, 0.006],
            ],
        );
        self.vane(
            b,
            s,
            1,
            &[
                [0.657, -0.075, -0.133, 0.557, 0.099],
                [1.028, -0.078, -0.069, 0.525, 0.107],
                [1.339, -0.013, 0.097, 0.736, 0.077],
                [1.634, 0.099, 0.287, 0.843, 0.047],
                [1.889, 0.309, 0.621, 0.646, 0.008],
            ],
        );
        self.vane(
            b,
            s,
            2,
            &[
                [0.533, -0.137, 0.246, 0.721, 0.083],
                [0.957, -0.162, 0.473, 0.882, 0.091],
                [1.237, -0.101, 0.692, 1.061, 0.062],
                [1.568, 0.033, 1.112, 1.136, 0.006],
            ],
        );
        // Twin dorsal stabilisers rake up and back from the engine housings.
        self.vane(
            b,
            s,
            3,
            &[
                [0.487, 0.149, -0.412, 0.481, 0.048],
                [0.647, 0.294, -0.054, 0.582, 0.044],
                [0.813, 0.499, 0.352, 0.789, 0.032],
                [1.009, 0.942, 0.850, 0.936, 0.008],
            ],
        );
    }

    fn engine(self, b: &mut Batch, s: f32) {
        let x = JET_X * s;
        let opening = 0.24 + 0.019 * self.thrust;
        let power =
            (0.57 + self.thrust * 0.43 + self.turn * s * 0.10 - self.hurt * 0.35).clamp(0.0, 1.0);
        let ion = self.light(s);
        self.shell(
            b,
            x,
            &[
                [-0.998, 0.046, 0.036, 0.029],
                [-0.678, 0.015, 0.167, 0.150],
                [-0.293, 0.007, 0.247, 0.215],
                [0.076, 0.013, 0.282, 0.247],
                [0.379, -0.008, 0.300, 0.285],
                [0.554, JET_Y, 0.309, 0.305],
                [0.604, JET_Y, 0.303, 0.299],
                [0.707, JET_Y, 0.282, 0.282],
                [0.773, JET_Y, opening, opening],
                [0.794, JET_Y, opening - 0.018, opening - 0.018],
                [0.743, JET_Y, 0.167, 0.167],
                [0.693, JET_Y, 0.008, 0.008],
            ],
            |i, j| match (i, j) {
                (6, _) => AMBER,
                (7, _) => IRIDIUM,
                (8, _) => PEARL,
                (9, _) => 0x76efff,
                (10.., _) => SEAL,
                (_, 0..=2) => PEARL,
                (_, 3) => TEAL,
                (_, 4) => SEAL,
                _ => IRIDIUM,
            },
        );
        let k = self.size;
        let pos = |z| self.p(x, JET_Y, z);
        let axis = self.rot * Vec3::Z;
        // Polished, rounded intake lips pick up the hue of the current band.
        b.coated_grid(
            Surface::Charged,
            17,
            5,
            (0..5).flat_map(|row| {
                let (v, w) = (row as f32 * PI * 0.25).sin_cos();
                (0..=16).map(move |j| {
                    let (y, u) = (j as f32 * TAU / 16.).sin_cos();
                    let radius = 0.217 + 0.026 * w;
                    (
                        self.p(x + u * radius, JET_Y + y * radius, 0.80 + 0.023 * v),
                        self.rot * vec3(u * w, y * w, v),
                        mix(KEEL, ion, 0.34 + 0.46 * v),
                    )
                })
            }),
        );
        b.ring(pos(0.832), axis, 0.124 * k, 0.030 * k, WHITE);
        // A rotating segmented annulus interlocks with the stationary ceramic
        // collar. The visible open gaps make its rotation read at small sizes.
        let at = |a: f32, r: f32| self.p(x + a.cos() * r, JET_Y + a.sin() * r, 0.819);
        for i in 0..6 {
            let u = TAU * i as f32 / 6. + self.time * (4.0 + 1.8 * self.thrust) * s;
            let c = if i % 3 == 0 { WHITE } else { ion };
            b.quad(
                at(u, 0.212),
                at(u + 0.70, 0.212),
                at(u + 0.57, 0.162),
                at(u - 0.12, 0.162),
                c,
            );
        }
        let length = 0.10 + 0.14 * power + 0.043 * (self.time * 68.0 + s).sin();
        b.cone(pos(0.75), pos(JET_Z), 0.122 * k, 0.102 * k, ion);
        b.cone(pos(JET_Z), pos(JET_Z + length), 0.100 * k, 0.006 * k, WHITE);
        b.glow(
            pos(0.90),
            k * (0.29 + 0.12 * self.flash),
            ion,
            0.21 + 0.28 * power,
        );
        if self.flash > 0.16 {
            let at = pos(JET_Z + 0.30 + 0.54 * (1. - self.flash));
            b.ring(
                at,
                axis,
                (0.20 - 0.07 * self.flash) * k,
                0.026 * k * self.flash,
                ion,
            );
        }
        b.glow(pos(0.97), k * 0.16, ICE, 0.52);
    }

    pub fn draw(self, b: &mut Batch) {
        self.cockpit(b);
        for s in [-1., 1.] {
            self.wing(b, s);
            self.engine(b, s);
        }
    }
}
