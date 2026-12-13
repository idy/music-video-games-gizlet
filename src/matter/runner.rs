//! The runner's local forward axis is -Z. Only the album portrait rotates
//! the complete skeleton to face the viewer.
use super::*;

const CERAMIC: u32 = 0xf9f5e8;
const TITANIUM: u32 = 0x9fb7db;
const RUBBER: u32 = 0x10142c;
const CARBON: u32 = 0x242e54;
const RED: u32 = 0xff3521;
const SUN: u32 = 0xffbd3a;

#[derive(Clone, Copy)]
struct Bone {
    p: Vec3,
    q: Quat,
    size: f32,
}
impl Bone {
    fn pos(self, local: Vec3) -> Vec3 {
        self.p + self.q * local * self.size
    }
    fn at(self, p: Vec3, q: Quat) -> Self {
        Self {
            p: self.pos(p),
            q: self.q * q,
            ..self
        }
    }
    fn rod(self, b: &mut Batch, a: Vec3, c: Vec3, r: f32, color: u32) {
        b.rod(self.pos(a), self.pos(c), r * self.size, color);
    }
    fn light(self, b: &mut Batch, p: Vec3, r: f32, color: u32, intensity: f32) {
        b.glow(self.pos(p), r * self.size, color, intensity);
    }

    // A section is (height, half width, half depth, center line, paint).
    // Different slopes at the bow and stern give the helmet its chin and
    // the boots a curved toe without using spheres for body segments.
    fn shell<const N: usize>(self, b: &mut Batch, sections: &[(f32, f32, f32, f32, u32)]) {
        let arc: [(f32, f32); N] = std::array::from_fn(|i| (TAU * i as f32 / N as f32).sin_cos());
        let mut prev = [(Vec3::ZERO, Vec3::Y); N];
        for (i, &(y, w, d, offset, col)) in sections.iter().enumerate() {
            let (a, x0, z0, o0, c0) = sections[i.saturating_sub(1)];
            let (c, x1, z1, o1, _) = sections[(i + 1).min(sections.len() - 1)];
            let mut ring = prev;
            for (j, &(x, z)) in arc.iter().enumerate() {
                let normal = vec3(
                    x * (c - a),
                    x * x * (x0 - x1) + z * z * (z0 - z1) + z * (o0 - o1),
                    z * (c - a),
                );
                ring[j] = (
                    self.pos(vec3(w * x, y, d * z + offset)),
                    self.q * normal.normalize_or_zero(),
                );
            }
            if i > 0 {
                for j in 0..N {
                    let k = (j + 1) % N;
                    let (p, n) = prev[j];
                    let (q, m) = prev[k];
                    let (u, v) = ring[j];
                    let (r, s) = ring[k];
                    if x0 > 0. {
                        b.gradient([p, q, r], [n, m, s], [c0, c0, col]);
                    }
                    if w > 0. {
                        b.gradient([p, r, u], [n, s, v], [c0, col, col]);
                    }
                }
            }
            prev = ring;
        }
    }

    fn limb(self, b: &mut Batch, start: Vec3, end: Vec3, width: f32, plate: u32, sleeve: bool) {
        let axis = end - start;
        let h = axis.length();
        let joint = self.at(start, Quat::from_rotation_arc(Vec3::Y, axis / h));
        let paint = if sleeve { CARBON } else { plate };
        joint.shell::<8>(
            b,
            &[
                (-0.035, 0., 0., 0., RUBBER),
                (h * 0.06, width * 0.79, width * 0.82, 0., RUBBER),
                (h * 0.22, width, width * 0.98, 0., paint),
                (h * 0.52, width * 0.96, width * 0.92, 0., paint),
                (
                    h * 0.78,
                    width * 0.78,
                    width * 0.74,
                    0.,
                    if sleeve { CARBON } else { TITANIUM },
                ),
                (h * 0.83, width * 0.74, width * 0.71, 0., RUBBER),
                (h * 0.965, width * 0.66, width * 0.61, 0., RUBBER),
                (h + 0.041, 0., 0., 0., RUBBER),
            ],
        );
    }
}

#[derive(Clone, Copy)]
struct Suit {
    form: usize,
    tint: u32,
    shell: u32,
    trim: u32,
    partner: bool,
}

impl Suit {
    fn new(form: usize, partner: bool) -> Self {
        Self {
            form,
            tint: if partner { 0xffe46e } else { COLORS[form] },
            shell: if partner { 0xffbb3d } else { CERAMIC },
            trim: if partner { 0xfffada } else { RED },
            partner,
        }
    }

    fn helmet(self, b: &mut Batch, h: Bone) {
        let shell = self.shell;
        let hue = self.tint;
        let profile = [
            (-0.273, 0., 0., -0.093, RUBBER),
            (-0.248, 0.224, 0.296, -0.077, RUBBER),
            (-0.219, 0.292, 0.371, -0.043, shell),
            (-0.142, 0.329, 0.395, -0.016, shell),
            (0.043, 0.355, 0.404, 0., shell),
            (0.158, 0.328, 0.373, 0.014, shell),
            (0.254, 0.263, 0.302, 0.026, shell),
            (0.319, 0.173, 0.211, 0.019, shell),
            (0.358, 0.071, 0.106, 0.016, shell),
            (0.366, 0., 0., 0.011, shell),
        ];
        h.shell::<20>(b, &profile);
        // A single smoked visor winds past the temples. A reflective brow,
        // recessed gasket and lower luminous seam follow the visor curvature.
        let visor = |i: i32, j: usize| {
            let a = (i as f32 - 9.) * 0.185;
            let (s, c) = a.sin_cos();
            let (y, w, d, col) = [
                (-0.162, 0.333, 0.447, RUBBER),
                (-0.141, 0.344, 0.454, hue),
                (-0.121, 0.353, 0.46, RUBBER),
                (-0.059, 0.367, 0.463, 0x0a1638),
                (0.056, 0.367, 0.457, 0x173261),
                (0.132, 0.352, 0.432, 0x3094b6),
                (0.154, 0.339, 0.415, RUBBER),
            ][j];
            let n = vec3(s, 2.27 * y, -c).normalize();
            (h.pos(vec3(s * w, y + 0.014 * c, -c * d)), h.q * n, col)
        };
        for i in 0..18 {
            for j in 0..6 {
                let (a, n, c) = visor(i, j);
                let (d, m, e) = visor(i, j + 1);
                let (v, o, _) = visor(i + 1, j + 1);
                let (u, p, _) = visor(i + 1, j);
                b.gradient([a, d, v], [n, m, o], [c, e, e]);
                b.gradient([a, v, u], [n, o, p], [c, e, c]);
            }
        }
        for side in [-1., 1.] {
            let ear = h.at(vec3(0.347 * side, -0.043, 0.015), Quat::IDENTITY);
            for (x, r, c) in [
                (0.048, 0.124, CARBON),
                (0.073, 0.087, hue),
                (0.08, 0.06, RUBBER),
            ] {
                ear.rod(b, Vec3::ZERO, Vec3::X * x * side, r, c);
            }
            // Swept side vanes echo the racing stripe at the nape.
            let point = |x, y, z| h.pos(vec3(side * x, y, z));
            b.quad(
                point(0.344, 0.001, 0.132),
                point(0.308, 0.072, 0.227),
                point(0.257, 0.127, 0.281),
                point(0.326, -0.037, 0.216),
                CARBON,
            );
            b.tri(
                point(0.344, 0.014, 0.159),
                point(0.283, 0.095, 0.274),
                point(0.329, -0.012, 0.213),
                hue,
            );
        }
        // Inlaid stripe over the crown and down the spine.
        for rows in profile[2..].windows(2) {
            let p = |row: usize, k: f32| {
                let (y, x, z, o, _) = rows[row];
                h.pos(vec3(x * k, y + 0.007, z * (1. - k * k).sqrt() + o + 0.008))
            };
            for (w, c) in [(0.225, CARBON), (0.146, hue)] {
                let n = if c == hue {
                    h.q * vec3(0., 0.003, 0.004) * h.size
                } else {
                    Vec3::ZERO
                };
                b.quad(p(0, -w) + n, p(1, -w) + n, p(1, w) + n, p(0, w) + n, c);
            }
        }
        // Asymmetric unit identification marks below one ear.
        for j in 0..3 {
            let a = 0.517 + 0.093 * j as f32;
            let point =
                |y: f32, k: f32| h.pos(vec3((a + k).sin() * 0.354, y, (a + k).cos() * 0.403));
            b.quad(
                point(-0.126, 0.),
                point(-0.126, 0.057),
                point(-0.049, 0.057),
                point(-0.049, 0.),
                CARBON,
            );
        }
    }

    fn torso(self, b: &mut Batch, body: Bone) {
        body.shell::<12>(
            b,
            &[
                (-0.137, 0., 0., 0., RUBBER),
                (-0.085, 0.256, 0.189, 0., CARBON),
                (0.011, 0.308, 0.191, 0., CARBON),
                (0.083, 0.274, 0.174, 0., RUBBER),
                (0.155, 0.237, 0.163, 0., RUBBER),
                (0.266, 0.243, 0.178, 0., CARBON),
                (0.432, 0.316, 0.228, -0.016, CARBON),
                (0.587, 0.355, 0.219, -0.021, CARBON),
                (0.682, 0.319, 0.158, -0.031, CARBON),
                (0.739, 0.176, 0.128, -0.024, RUBBER),
                (0.768, 0., 0., 0., RUBBER),
            ],
        );
        body.shell::<12>(
            b,
            &[
                (0.067, 0.298, 0.19, 0., TITANIUM),
                (0.105, 0.289, 0.191, 0., self.shell),
                (0.126, 0.282, 0.186, 0., self.tint),
            ],
        );
        for s in [-1., 1.] {
            let side = |x: f32, y, z| body.pos(vec3(x * s, y, z));
            b.quad(
                side(0.251, 0.175, 0.074),
                side(0.323, 0.487, 0.056),
                side(0.298, 0.508, -0.148),
                side(0.218, 0.219, -0.1),
                self.shell,
            );
            b.tri(
                side(0.269, 0.21, 0.055),
                side(0.319, 0.467, 0.045),
                side(0.313, 0.459, -0.025),
                self.tint,
            );
            // Faceted overlapping breastplate follows the convex chest.
            let mid = side(0.172, 0.495, -0.247);
            let top = side(0.178, 0.676, -0.206);
            b.quad(
                side(0., 0.414, -0.283),
                mid,
                top,
                side(0., 0.719, -0.241),
                self.shell,
            );
            b.quad(
                mid,
                side(0.33, 0.568, -0.149),
                side(0.297, 0.679, -0.149),
                top,
                self.shell,
            );
            b.quad(
                side(0., 0.333, -0.239),
                side(0.189, 0.428, -0.242),
                mid,
                side(0., 0.386, -0.274),
                self.tint,
            );
            b.tri(
                side(0.189, 0.428, -0.242),
                mid,
                side(0.32, 0.541, -0.152),
                self.tint,
            );
            // A faceted relay insignia, repeated on the power cell.
            b.tri(
                side(0., 0.653, -0.276),
                side(0.117, 0.572, -0.291),
                side(0., 0.451, -0.296),
                CARBON,
            );
            b.tri(
                side(0., 0.619, -0.289),
                side(0.071, 0.571, -0.302),
                side(0., 0.501, -0.303),
                self.trim,
            );
        }
    }

    fn pack(self, b: &mut Batch, spine: Bone, action: f32, t: f32) {
        let pack = spine.at(vec3(0., 0.461, 0.216), Quat::IDENTITY);
        let c = self.tint;
        // Three bevels around a shield-shaped capacitive cell.
        let border = [
            (0., 0.239),
            (0.221, 0.131),
            (0.19, -0.102),
            (0., -0.266),
            (-0.19, -0.102),
            (-0.221, 0.131),
        ];
        let rim = |i: usize, r: f32, z: f32| {
            let (x, y) = border[i % 6];
            pack.pos(vec3(x * r, y * r, z))
        };
        for i in 0..6 {
            for (a, u, e, v, tint) in [
                (1.11, -0.126, 1.01, 0.068, RUBBER),
                (1.01, 0.068, 0.87, 0.137, self.shell),
                (0.87, 0.137, 0.756, 0.151, c),
                (0.756, 0.151, 0.691, 0.161, CARBON),
            ] {
                b.quad(
                    rim(i, a, u),
                    rim(i + 1, a, u),
                    rim(i + 1, e, v),
                    rim(i, e, v),
                    tint,
                );
            }
            b.tri(
                rim(i, 0.691, 0.161),
                rim(i + 1, 0.691, 0.161),
                pack.pos(Vec3::Z * 0.178),
                RUBBER,
            );
        }
        let glyph = |x, y| pack.pos(vec3(x, y, 0.184));
        match self.form {
            ICE => {
                for i in 0..3 {
                    let (u, v) = (i as f32 * PI / 3.).sin_cos();
                    pack.rod(
                        b,
                        vec3(0.098 * u, 0.098 * v, 0.184),
                        vec3(-0.098 * u, -0.098 * v, 0.184),
                        0.017,
                        c,
                    );
                }
            }
            WATER => {
                b.quad(
                    glyph(0., 0.118),
                    glyph(0.079, -0.022),
                    glyph(0., -0.117),
                    glyph(-0.079, -0.022),
                    c,
                );
                b.tri(
                    glyph(0., 0.12),
                    glyph(0., -0.091),
                    glyph(-0.075, -0.022),
                    WHITE,
                );
            }
            VAPOR => {
                for s in [-1., 1.] {
                    for y in [-0.073, 0.01] {
                        b.quad(
                            glyph(0., y + 0.061),
                            glyph(s * 0.106, y),
                            glyph(s * 0.106, y - 0.049),
                            glyph(0., y + 0.012),
                            c,
                        );
                    }
                }
            }
            _ => {
                b.tri(
                    glyph(0.058, 0.126),
                    glyph(-0.098, -0.021),
                    glyph(0.01, -0.021),
                    WHITE,
                );
                b.tri(
                    glyph(-0.072, -0.135),
                    glyph(0.092, 0.027),
                    glyph(-0.024, 0.027),
                    c,
                );
            }
        }
        pack.light(b, vec3(0., 0., 0.207), 0.241, c, 0.41 + 0.32 * action);
        for s in [-1., 1.] {
            let booster = pack.at(
                vec3(0.243 * s, 0.008, -0.049),
                Quat::from_rotation_z(-0.183 * s),
            );
            booster.shell::<7>(
                b,
                &[
                    (-0.223, 0., 0., 0., c),
                    (-0.188, 0.072, 0.094, 0., c),
                    (-0.151, 0.076, 0.112, 0., RUBBER),
                    (0.098, 0.089, 0.113, 0., self.shell),
                    (0.167, 0.071, 0.088, 0., self.shell),
                    (0.212, 0., 0., 0., c),
                ],
            );
            let flame = 0.148 + (t * 21. + s).sin() * 0.071 + 0.269 * action;
            b.cone(
                booster.pos(vec3(0., -0.191, 0.056)),
                booster.pos(vec3(0., -0.22 - flame, 0.113 + flame * 0.42)),
                0.05 * pack.size,
                0.,
                c,
            );
            booster.light(b, vec3(0., -0.196, 0.119), 0.178, c, 0.71);
        }
    }

    fn scarf(self, b: &mut Batch, neck: Bone, t: f32, menu: bool) {
        let red = self.trim;
        let shadow = if self.partner { 0xff833a } else { 0xb50522 };
        let stripe = if self.partner { 0xffbd38 } else { 0xff8c38 };
        neck.shell::<12>(
            b,
            &[
                (-0.096, 0.181, 0.162, 0., shadow),
                (-0.065, 0.272, 0.217, 0., red),
                (0.034, 0.279, 0.241, 0., red),
                (0.059, 0.245, 0.211, 0., stripe),
                (0.101, 0.221, 0.189, 0., red),
            ],
        );
        let side = if self.partner { 1. } else { -1. };
        // Offset sine phases on the two woven tails keep their tips apart.
        for j in 0..2 {
            let k = j as f32;
            let mut last = [Vec3::ZERO; 3];
            for i in 0..=15 {
                let a = i as f32 / 15.;
                let wave = (a * 7.4 - t * 9.6 + k * 1.4).sin();
                let u = if menu { 0.77 } else { 1. };
                let center = vec3(
                    side * (0.135 + u * (1.16 - k * 0.297) * a + 0.105 * wave * a),
                    -0.011
                        + a * (0.26 - k * 0.29)
                        + a * (a * 8.67 - t * 10.2 + k * 0.6).sin() * 0.195,
                    0.139 + a * (1.14 + wave * 0.194) * u,
                );
                let width = (0.106 - k * 0.031) * (1. - 0.397 * a);
                let across = vec3(
                    0.038 * side * wave,
                    width * (1. - 0.31 * wave.abs()),
                    0.061 * wave,
                );
                let rim = if i == 15 {
                    vec3(0.16 * side, 0.018, 0.081)
                } else {
                    Vec3::ZERO
                };
                let next = [
                    neck.pos(center - across),
                    neck.pos(center + across * 0.67 + rim * 0.8),
                    neck.pos(center + across + rim),
                ];
                if i > 0 {
                    let color = mix(shadow, red, 0.75 + 0.31 * wave);
                    b.quad(last[0], next[0], next[1], last[1], color);
                    b.quad(last[1], next[1], next[2], last[2], stripe);
                }
                last = next;
            }
        }
    }
}

// A contact patch moves rearward, the heel lifts, then the foot passes
// under the hip and extends before the next strike. Each key stores height,
// fore/aft position and shoe pitch. Catmull-Rom keeps velocity continuous.
fn stride(phase: f32) -> Vec3 {
    const KEYS: [[f32; 3]; 8] = [
        [0.154, -0.523, 0.092],
        [0.148, -0.076, -0.01],
        [0.203, 0.391, -0.196],
        [0.493, 0.748, -1.02],
        [0.91, 0.822, -1.31],
        [0.801, 0.29, -0.944],
        [0.563, -0.31, -0.253],
        [0.319, -0.67, 0.077],
    ];
    let key = phase.rem_euclid(1.) * 8.;
    let u = key.fract();
    let i = key as usize;
    let [a, b, c, d] = [7, 0, 1, 2].map(|k| Vec3::from_array(KEYS[(i + k) % 8]));
    b + (c - a + (2. * a - 5. * b + 4. * c - d + (3. * (b - c) + d - a) * u) * u) * (0.5 * u)
}

// Project a hint into the flexion plane, solving the two equal length
// links geometrically. The knee and elbow bend in opposite directions.
fn joint(base: Vec3, tip: Vec3, hint: Vec3, length: f32) -> Vec3 {
    let axis = tip - base;
    let dir = axis.normalize_or_zero();
    let bend = (hint - dir * dir.dot(hint)).normalize_or_zero();
    let depth = (length * length - axis.length_squared() * 0.25)
        .max(0.)
        .sqrt();
    base + axis * 0.5 + bend * depth
}

struct Motion {
    time: f32,
    beat: f32,
    action: f32,
    windup: f32,
    hurt: f32,
    shift: f32,
    reach: f32,
    portrait: bool,
}

impl Suit {
    fn run(self, b: &mut Batch, root: Bone, m: &Motion) {
        let lane = |index| if self.form == index { m.action } else { 0. };
        let (ice, slide, leap, zap) = (lane(ICE), lane(WATER), lane(VAPOR), lane(PLASMA));
        let stride_angle = m.beat * TAU;
        let cycle = stride_angle.cos();
        let bounce = 0.074 * (2. * stride_angle).sin();
        let regular = 1. - m.action;
        let hip = vec3(
            -0.051 * cycle * regular,
            (1.307 - bounce) * regular + 1.153 * ice + 0.358 * slide + 2.864 * leap + 1.451 * zap
                - 0.229 * m.hurt
                - 0.157 * m.windup,
            -0.315 * ice + 0.114 * slide,
        );
        let spin = (m.time * 15.36).sin() * zap;
        let twist =
            0.286 * cycle * regular + 0.546 * ice - 0.224 * slide + spin * 0.683 - 0.44 * m.windup;
        let pitch = if m.portrait { -0.367 } else { -0.274 } - 0.192 * ice - 0.903 * slide
            + 0.147 * leap
            - 0.149 * m.hurt;
        let bank = 0.099 * stride_angle.sin() * regular
            + 0.167 * ice
            + 0.177 * slide
            + 0.163 * spin
            + m.hurt * 0.242;
        let upper = root.at(
            hip,
            Quat::from_rotation_z(bank)
                * Quat::from_rotation_x(pitch)
                * Quat::from_rotation_y(twist),
        );
        self.torso(b, upper);
        self.pack(b, upper, m.action, m.time);
        let neck = Bone {
            p: upper.pos(vec3(0., 0.775, -0.017)),
            ..root
        };
        neck.rod(
            b,
            Vec3::Y * (-0.128),
            vec3(0., 0.172, -0.079),
            0.176,
            RUBBER,
        );
        self.scarf(b, neck, m.time, m.portrait);
        let helmet = neck.at(
            vec3(0., 0.267 - 0.104 * slide, -0.087 - 0.148 * slide),
            Quat::from_rotation_y(twist * 0.386 + 0.053 * cycle)
                * Quat::from_rotation_z(bank * 0.464)
                * Quat::from_rotation_x(-0.034 + 0.071 * cycle - 0.117 * slide),
        );
        self.helmet(b, helmet);
        let local = |point: Vec3| root.q.conjugate() * (point - root.p) / root.size;
        for s in [-1., 1.] {
            let right = s > 0.;
            let knee_base = hip + vec3(0.169 * s, 0., -0.047 * s * cycle * regular);
            let key = stride(m.beat + if right { 0. } else { 0.5 });
            let foot = vec3(s * (0.133 + key.x * 0.126), key.x, key.y);
            let (target, pitch) = match self.form {
                ICE => (vec3(s * 0.291, 0.161, -0.12 - s * 0.61), -0.104),
                WATER => {
                    if right {
                        (vec3(0.231, 0.156, -1.062), 0.159)
                    } else {
                        (vec3(-0.51, 0.171, 0.687), -0.204)
                    }
                }
                VAPOR => {
                    if right {
                        (hip + vec3(0.36, -0.604, -0.214), -0.36)
                    } else {
                        (hip + vec3(-0.332, -0.751, 0.886), -0.9)
                    }
                }
                _ => (hip + vec3(0.376 * s, -1.02, -0.33 * s), -0.26),
            };
            let ankle = foot.lerp(target, m.action);
            let knee = joint(
                knee_base,
                ankle,
                vec3(s * (0.071 + 0.694 * slide), 0.13 * slide, -1.),
                0.64,
            );
            root.limb(b, knee_base, knee, 0.152, self.shell, true);
            root.limb(b, knee, ankle, 0.129, self.shell, false);
            let outer = Vec3::X * s;
            // The calf graphic follows the shin's pitch during heel lift.
            let axis = (ankle - knee).normalize();
            let normal = axis.cross(Vec3::X).normalize();
            let across = normal.cross(axis);
            let shin = |u: f32, x: f32, depth: f32| {
                root.pos(knee.lerp(ankle, u) + normal * depth + across * x)
            };
            b.tri(
                shin(0.216, -0.057, 0.133),
                shin(0.216, 0.057, 0.133),
                shin(0.752, 0., 0.116),
                CARBON,
            );
            b.tri(
                shin(0.245, -0.038, 0.139),
                shin(0.245, 0.038, 0.139),
                shin(0.583, 0., 0.133),
                self.tint,
            );
            root.rod(
                b,
                knee_base.lerp(knee, 0.26) + outer * 0.142,
                knee_base.lerp(knee, 0.714) + outer * 0.111,
                0.028,
                self.tint,
            );
            b.dot(root.pos(knee), 0.098 * root.size, RUBBER);
            let boot = root.at(
                ankle,
                Quat::from_rotation_y(-s * 0.095)
                    * Quat::from_rotation_x(key.z * regular + pitch * m.action),
            );
            self.boot(b, boot);
            if !m.portrait {
                self.exhaust(b, boot, m, ankle.y, s);
            }

            let shoulder = local(upper.pos(vec3(s * 0.358, 0.589, -0.029)));
            let swing = s * cycle;
            let angle = 0.316 + swing * 1.035;
            let upper_arm = vec3(s * 0.23, -angle.cos(), angle.sin()).normalize();
            let elbow_angle = angle - 1.616;
            let forearm = vec3(-s * 0.099, -elbow_angle.cos(), elbow_angle.sin()).normalize();
            let free =
                shoulder + upper_arm * 0.389 + forearm * 0.378 + Vec3::Z * m.windup * s * 0.216;
            let aim = match self.form {
                ICE => {
                    if right {
                        shoulder + vec3(0.181, 0.134, -0.725)
                    } else {
                        shoulder + vec3(-0.265, -0.438, 0.361)
                    }
                }
                WATER => vec3(0.681 * s, 0.148, if right { -0.34 } else { -0.051 }),
                VAPOR => shoulder + vec3(s * 0.596, 0.357 + 0.117 * s, -0.223),
                _ => shoulder + vec3(s * 0.512, 0.41 * s * spin, -0.397 * s),
            };
            let link = if self.partner { !right } else { right };
            let reaching = if link { m.reach } else { 0. };
            let meet = if self.partner {
                vec3(-0.763, 1.695, 0.052)
            } else {
                vec3(0.679, 1.497, 0.014)
            };
            let wrist = free.lerp(aim, m.action).lerp(meet, reaching);
            let elbow = joint(shoulder, wrist, vec3(0.373 * s, -0.913, 0.804), 0.388);
            root.limb(b, shoulder, elbow, 0.105, self.shell, true);
            root.limb(b, elbow, wrist, 0.109 + 0.049 * ice, self.shell, false);
            let guard = root.at(shoulder, Quat::from_rotation_z(-s * 0.217));
            guard.shell::<9>(
                b,
                &[
                    (-0.139, 0., 0., 0., RUBBER),
                    (-0.091, 0.136, 0.152, 0., self.tint),
                    (-0.038, 0.151, 0.174, 0., self.shell),
                    (0.066, 0.142, 0.149, 0., self.shell),
                    (0.12, 0.076, 0.116, 0., self.shell),
                    (0.133, 0., 0., 0., TITANIUM),
                ],
            );
            let glove = root.at(
                wrist,
                Quat::from_rotation_arc(Vec3::Y, (wrist - elbow).normalize()),
            );
            glove.shell::<8>(
                b,
                &[
                    (-0.103, 0., 0., 0., RUBBER),
                    (-0.077, 0.095, 0.091, 0., self.tint),
                    (-0.031, 0.098, 0.095, 0., self.tint),
                    (-0.018, 0.102, 0.096, 0., RUBBER),
                    (0.119, 0.115, 0.081, 0., CARBON),
                    (0.171, 0., 0., 0., RUBBER),
                ],
            );
            b.dot(
                glove.pos(vec3(-s * 0.073, 0.096, 0.054)),
                0.057 * root.size,
                RUBBER,
            );
            self.kit(b, upper, glove, s, m);
        }
    }

    fn boot(self, b: &mut Batch, boot: Bone) {
        boot.shell::<10>(
            b,
            &[
                (-0.143, 0., 0., -0.105, RUBBER),
                (-0.142, 0.119, 0.238, -0.11, RUBBER),
                (-0.099, 0.131, 0.251, -0.111, self.tint),
                (-0.089, 0.135, 0.25, -0.107, CARBON),
                (-0.029, 0.139, 0.238, -0.098, self.shell),
                (0.037, 0.117, 0.166, -0.038, self.shell),
                (0.112, 0.103, 0.115, 0., RUBBER),
                (0.13, 0., 0., 0., RUBBER),
            ],
        );
        boot.rod(
            b,
            vec3(-0.082, -0.016, 0.144),
            vec3(0.082, -0.016, 0.144),
            0.029,
            self.tint,
        );
        for z in [-0.242, -0.113, 0.019] {
            boot.rod(
                b,
                vec3(-0.076, -0.144, z),
                vec3(0.076, -0.144, z),
                0.011,
                TITANIUM,
            );
        }
    }

    fn kit(self, b: &mut Batch, spine: Bone, glove: Bone, side: f32, m: &Motion) {
        let c = self.tint;
        let a = m.action;
        let root = spine.at(vec3(side * 0.273, 0.521, 0.186), Quat::IDENTITY);
        let point = |x, y, z| root.pos(vec3(x * side, y, z));
        match self.form {
            ICE => {
                for i in 0..3 {
                    let x = i as f32;
                    let tip = point(
                        0.167 + x * 0.142 + a * 0.19,
                        0.383 - x * 0.137 + a * 0.187,
                        0.141,
                    );
                    b.cone(point(0.111, 0., 0.), tip, 0.118 * root.size, 0., c);
                }
                if a > 0. {
                    let tip = glove.pos(Vec3::Y * 0.314);
                    b.cone(
                        glove.pos(Vec3::Y * (-0.243)),
                        tip,
                        0.217 * a * root.size,
                        0.136 * a * root.size,
                        c,
                    );
                    glove.light(b, Vec3::Y * 0.138, 0.451, c, a * 0.69);
                }
            }
            WATER => {
                let tail = point(0.313 + a * 0.34, -0.17, 0.296 + a * 0.268);
                b.tri(point(0., 0.06, 0.), point(0., -0.134, 0.), tail, c);
                b.tri(
                    point(0., 0.06, 0.),
                    point(0., -0.017, 0.095),
                    tail,
                    self.shell,
                );
            }
            VAPOR => {
                for i in 0..3 {
                    let x = i as f32;
                    let base = point(0., 0.176 - 0.127 * x, 0.018);
                    let tip = point(
                        (0.57 - 0.095 * x) * (1. + a * 1.49),
                        0.187 - x * 0.163,
                        0.161 - 0.089 * x,
                    );
                    let fold = point(
                        (0.31 - 0.053 * x) * (1. + a * 1.34),
                        0.076 - x * 0.139,
                        0.156,
                    );
                    b.tri(base, tip, fold, self.shell);
                    b.tri(base - Vec3::Y * 0.109 * root.size, base, fold, c);
                    b.tri(fold, tip, fold - Vec3::Y * 0.055 * root.size, c);
                    b.glow(tip, 0.218, c, a * 0.83);
                }
            }
            _ => {
                let angle = m.time * 6.89 + 7.11 * a;
                let mut last = point(0., 0., 0.);
                for i in 0..20 {
                    let u = i as f32 / 19.;
                    let theta = angle - 2.85 * u;
                    let next = point(
                        -0.28 + (0.835 + a * 0.71) * theta.cos(),
                        0.34 * (theta * 1.34).sin() - 0.17,
                        0.78 * theta.sin(),
                    );
                    let up = Vec3::Y * root.size * (0.041 + 0.061 * a) * (1. - u);
                    if i > 0 {
                        b.quad(last + up, next + up, next - up, last - up, c);
                    } else {
                        b.dot(next, 0.083 * root.size, WHITE);
                        b.glow(next, 0.31 * root.size, c, 0.84);
                    }
                    last = next;
                }
            }
        }
    }

    fn exhaust(self, b: &mut Batch, foot: Bone, m: &Motion, height: f32, s: f32) {
        let c = self.tint;
        let start = foot.pos(vec3(0., -0.037, 0.134));
        let lift = sat((height - 0.195) * 1.4);
        let end = start
            + vec3(
                s * 0.148,
                -0.11 * lift,
                0.676 + 0.387 * lift + 0.615 * m.action,
            ) * foot.size;
        let w = Vec3::X * 0.061 * foot.size;
        b.gradient(
            [start - w, start + w, end],
            [Vec3::ZERO; 3],
            [WHITE, WHITE, c],
        );
        b.glow(start + Vec3::Z * 0.071, 0.302 * foot.size, c, 0.666);
        for i in 0..5 {
            let age = (m.time * 3.47 + i as f32 * 0.21 + s * 0.16).rem_euclid(1.);
            let p = start.lerp(end, age)
                + vec3(s * 0.253 * age, age * (1. - age) * 0.613, 0.) * foot.size;
            b.dot(p, 0.042 * (1. - age) * foot.size, c);
        }
    }
}

pub fn mascot(b: &mut Batch, center: Vec3, size: f32, time: f32) {
    let scale = size * 0.786;
    let m = Motion {
        time,
        beat: 0.748 + 0.033 * (time * 4.3).sin(),
        action: 0.,
        windup: 0.,
        hurt: 0.,
        shift: 0.,
        reach: 0.,
        portrait: true,
    };
    let root = Bone {
        p: center - Vec3::Y * 1.369 * scale,
        q: Quat::from_rotation_y(2.316 + (time * 1.471).sin() * 0.097),
        size: scale,
    };
    Suit::new(WATER, false).run(b, root, &m);
}

/// The two relay athletes as seen from behind, with the taller runner's
/// height scaled to twice the supplied radius.
pub fn pair(b: &mut Batch, center: Vec3, size: f32, t: f32) {
    let scale = size * 0.754;
    let motion = Motion {
        time: t,
        beat: 1.46 * t + 0.113,
        action: 0.,
        windup: 0.,
        hurt: 0.,
        shift: 1.,
        reach: 1.,
        portrait: false,
    };
    for partner in [false, true] {
        let sign = if partner { 1. } else { -1. };
        let root = Bone {
            p: center + vec3(0.658 * sign, -1.345, -0.023 * sign) * scale,
            q: Quat::from_rotation_y(0.047 * sign),
            size: scale * if partner { 0.873 } else { 1. },
        };
        let pose = Motion {
            beat: motion.beat + if partner { 0.527 } else { 0. },
            ..motion
        };
        Suit::new(WATER, partner).run(b, root, &pose);
    }
    b.glow(
        center + vec3(0., 0.147, 0.125) * scale,
        0.58 * scale,
        0xffdf72,
        0.718,
    );
}

fn shadow(b: &mut Batch, root: Bone, scale: f32, track: &course::Track, sunset: f32) {
    let center = vec3(root.p.x, 0.028, root.p.z + 0.124 * sunset);
    let point = |i: i32| {
        let (x, z) = (i as f32 * TAU / 24.).sin_cos();
        let p = center
            + vec3(
                x * (0.871 - 0.247 * sunset),
                0.,
                z * (1.028 + z.max(0.) * 1.052 * sunset),
            ) * scale
                * root.size;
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
    let action = g.action.weight(t);
    let form = if g.armed || action > 0. {
        g.action.form
    } else {
        g.form
    };
    let shift = sat((t - g.changed) / 0.339);
    let cue = f.cue(COURSE_SECONDS);
    let reunion = smooth((cue - 117.29) / 1.69);
    let departure = smooth((cue - 6.15) / 2.06);
    let reach = smooth((cue - 119.09) / 1.01);
    let opening = 1. - departure;
    let pair = opening + reunion;
    let m = Motion {
        time: t,
        beat: f.beat + 0.174,
        action,
        windup: (PI * sat((t - g.action.press) / 0.091)).sin().max(0.),
        hurt: run.hurt,
        shift,
        reach,
        portrait: false,
    };
    let sway = (t * 1.617).sin() * 0.126;
    let root = Bone {
        p: vec3(sway * (1. - pair) - 0.658 * pair, 0., -0.093),
        q: Quat::from_rotation_y(-0.049 * sway - 0.039 * reach),
        size: 1.,
    };
    let c = mix(COLORS[form], 0xff3d53, run.hurt);
    shadow(
        b,
        root,
        1. - if form == VAPOR { 0.287 * action } else { 0. },
        track,
        reunion,
    );
    if let Some(note) = f.song.notes.get(g.next) {
        let k = sat((note.t - t) / 0.836);
        let center = root.pos(Vec3::Y * 0.049);
        b.ring(center, Vec3::Y, 1.047, 0.039, c);
        b.ring(center, Vec3::Y, 0.987, 0.013, WHITE);
        if k < 1. {
            b.ring(
                center,
                Vec3::Y,
                1.046 + 1.38 * k,
                0.041,
                COLORS[note.lane as usize],
            );
        }
    }
    if m.shift < 1. {
        let center = root.pos(Vec3::Y * (m.shift * 2.27 + 0.047));
        b.ring(
            center,
            vec3(0.106, 1., 0.087),
            0.689 + m.shift * 0.728,
            0.089 * (1. - m.shift),
            c,
        );
        for i in 0..12 {
            let (x, z) = (i as f32 * TAU / 12. + m.shift * 1.218).sin_cos();
            b.dot(
                center + vec3(x, z * 0.36, z) * 0.86,
                0.081 * (1. - m.shift),
                c,
            );
        }
    }
    Suit::new(form, false).run(b, root, &m);
    if pair > 0. {
        let offset = 1. - pair;
        let partner = Bone {
            p: vec3(
                0.657 + 0.718 * offset,
                offset * 0.941,
                -0.142 - offset * 8.9,
            ),
            q: Quat::from_rotation_y(0.066 * reach),
            size: 0.873 * pair.max(0.005),
        };
        let motion = Motion {
            beat: m.beat + 0.527 + 0.146 * (t * 0.733).cos() * (1. - reach),
            hurt: 0.,
            ..m
        };
        shadow(b, partner, 0.969, track, reunion);
        if pair > 0.075 {
            Suit::new(WATER, true).run(b, partner, &motion);
        }
        let core = partner.pos(vec3(0., 1.679, 0.144));
        b.glow(core, 1.503, SUN, 0.242 * pair + 0.793 * (offset * PI).sin());
        for j in 0..17 {
            let a = (t * 0.76 + j as f32 * 0.383).fract();
            let p = core + vec3(a * (j as f32 * 4.61).sin(), (a - 0.49) * 2.47, a);
            b.dot(p, 0.054 * (1. - a) * pair, SUN);
        }
        if reach > 0. {
            let p = vec3(0., 1.525, 0.023);
            b.glow(p, 0.58 * reach, 0xffdf72, reach * 0.718);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rolling_stride_and_knee_solve() {
        assert!((stride(0.) - stride(1.)).length() < 1e-6);
        for j in 0..200 {
            let key = stride(j as f32 / 200.);
            assert!(key.x > 0.081 && key.x < 1.1);
        }
        let a = Vec3::Y * 1.28;
        let b = vec3(-0.109, 0.158, 0.163);
        let k = joint(a, b, -Vec3::Z, 0.64);
        assert!(k.z < 0.);
        assert!(((k - a).length() - 0.64).abs() < 0.0001);
        assert!(((k - b).length() - 0.64).abs() < 0.0001);
    }
}
