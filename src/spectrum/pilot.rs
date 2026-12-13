//! The photon pilot and twin-engine glider. The face is drawn directly onto
//! the curved visor so that its highlights and expressions survive banking.
use super::*;

const SHELL: u32 = 0xff9228;
const CREAM: u32 = 0xfff5cb;
const COBALT: u32 = 0x3345b4;
const GLASS: u32 = 0x10103e;
const BLUSH: u32 = 0xff638c;
const VISOR: Vec2 = Vec2::new(0.554, 0.389);
const EYE_LEVEL: f32 = 0.131;

pub(super) struct Pose {
    pub time: f32,
    pub look: f32,
    pub lean: f32,
    pub cheer: f32,
    pub hurt: f32,
    pub boost: f32,
    pub wave: f32,
}

#[derive(Clone, Copy)]
struct Part {
    center: Vec3,
    size: f32,
    rot: Quat,
}

impl Part {
    fn at(self, x: f32, y: f32, z: f32) -> Vec3 {
        self.center + self.rot * (vec3(x, y, z) * self.size)
    }

    fn ball(self, b: &mut Batch, at: Vec3, radii: Vec3, color: u32) {
        b.orb(at, radii * self.size, self.rot, color);
    }

    fn star(self, b: &mut Batch, at: Vec3, radius: f32, color: u32) {
        let mut a = self.rot * Vec3::Y * radius * self.size;
        let mut m = self.rot * vec3(0.29, 0.29, 0.0) * radius * self.size;
        let turn = self.rot * Quat::from_rotation_z(-PI * 0.5) * self.rot.conjugate();
        for _ in 0..4 {
            b.tri(at, at + a, at + m, color);
            a = turn * a;
            b.tri(at, at + m, at + a, color);
            m = turn * m;
        }
    }

    fn visor(self, x: f32, y: f32, lift: f32) -> Vec3 {
        let d = vec2(x, y - EYE_LEVEL) / VISOR;
        self.at(x, y, 0.631 - 0.166 * d.length_squared() + lift)
    }

    // A paraboloid with a rolled ceramic lip. The visor, its trim and every
    // expression share the same surface, including when seen from the side.
    fn glass(self, b: &mut Batch) {
        let section = |i: i32| {
            let (s, c) = (TAU * i as f32 / 24.0).sin_cos();
            let x = VISOR.x * c;
            let y = VISOR.y * s;
            let n = |slope: f32| {
                self.rot * vec3(c * slope / VISOR.x, s * slope / VISOR.y, 1.0).normalize()
            };
            let glass = |r: f32| (self.visor(x * r, EYE_LEVEL + y * r, 0.0), n(r * 0.332));
            let rim = |r: f32, z: f32, slope: f32| (self.at(x * r, EYE_LEVEL + y * r, z), n(slope));
            [
                glass(0.0),
                glass(0.25),
                glass(0.50),
                glass(0.75),
                glass(1.0),
                rim(1.030, 0.468, -0.06),
                rim(1.084, 0.445, 0.49),
                rim(1.121, 0.375, 3.0),
                rim(1.099, 0.210, 7.0),
            ]
        };
        let mut prev = section(0);
        for i in 1..=24 {
            let next = section(i);
            for j in 0..prev.len() - 1 {
                let tint = if j < 4 { GLASS } else { CREAM };
                let (a, p, q, d) = (prev[j], prev[j + 1], next[j + 1], next[j]);
                b.face([a.0, p.0, q.0], [a.1, p.1, q.1], tint);
                if j != 0 {
                    b.face([a.0, q.0, d.0], [a.1, q.1, d.1], tint);
                }
            }
            prev = next;
        }
    }

    fn decal(self, b: &mut Batch, pos: Vec3, size: Vec2, color: u32) {
        let (x, y, h) = (pos.x, pos.y, pos.z);
        let p = self.visor(x, y, h);
        let mut prev = self.visor(x + size.x, y, h);
        for i in 1..=14 {
            let (s, c) = (TAU * i as f32 / 14.0).sin_cos();
            let next = self.visor(x + c * size.x, y + s * size.y, h);
            b.tri(p, prev, next, color);
            prev = next;
        }
    }

    fn face(self, b: &mut Batch, pose: &Pose) {
        let blink = smooth(((pose.time - 1.8).rem_euclid(3.73) - 0.070).abs() / 0.062);
        let happy = pose.cheer > 0.55 && (pose.time * 2.4).cos() > 0.1;
        let upset = pose.hurt > 0.26;
        for s in [-1.0, 1.0] {
            let x = 0.209 * s + 0.040 * pose.look;
            let y = 0.151 + pose.cheer * 0.012;
            if upset || happy {
                let (p, a, d) = if upset {
                    (
                        self.visor(x - s * 0.060, y, 0.027),
                        self.visor(x + s * 0.055, y + 0.079, 0.024),
                        self.visor(x + s * 0.055, y - 0.079, 0.024),
                    )
                } else {
                    (
                        self.visor(x, y + 0.058, 0.026),
                        self.visor(x - 0.070, y - 0.017, 0.026),
                        self.visor(x + 0.070, y - 0.017, 0.026),
                    )
                };
                let c = if upset { 0xff9e8d } else { 0xabffff };
                b.rod(a, p, 0.024 * self.size, c);
                b.rod(p, d, 0.024 * self.size, c);
                b.dot(p, 0.026 * self.size, c);
            } else {
                let h = 0.013 + 0.111 * blink;
                self.decal(b, vec3(x, y, 0.014), vec2(0.066, h), 0x69f5ff);
                self.decal(
                    b,
                    vec3(x - 0.007, y + h * 0.24, 0.019),
                    vec2(0.052, h * 0.70),
                    0xf0ffff,
                );
                if blink > 0.65 {
                    self.star(b, self.visor(x - 0.026, y + 0.085, 0.031), 0.053, 0xffffff);
                }
                b.glow(self.visor(x, y, 0.036), self.size * 0.15, ICE, 0.22);
            }
            self.decal(b, vec3(0.335 * s, -0.002, 0.017), vec2(0.066, 0.029), BLUSH);
            self.decal(
                b,
                vec3(0.335 * s - 0.012, 0.007, 0.025),
                vec2(0.025, 0.010),
                0xffc8bb,
            );
        }
        if upset {
            self.decal(b, vec3(0.0, -0.010, 0.011), vec2(0.046, 0.060), 0xffb1a6);
        } else {
            let smile = 0.024 + 0.032 * pose.cheer;
            let point = |x: f32, bottom: f32| {
                self.visor(x * 0.078, 0.018 - (smile + bottom) * (1.0 - x * x), 0.016)
            };
            for i in 0..8 {
                let x = -1.0 + i as f32 * 0.25;
                b.quad(
                    point(x, -0.009),
                    point(x + 0.25, -0.009),
                    point(x + 0.25, 0.020),
                    point(x, 0.020),
                    0xffc2b2,
                );
            }
        }
        // Small off-centre reflections along the curved edge of the glass.
        self.decal(b, vec3(-0.316, 0.368, 0.025), vec2(0.067, 0.025), 0x7da6d7);
        self.decal(b, vec3(-0.205, 0.400, 0.017), vec2(0.026, 0.017), 0xb9dcff);
    }

    fn helmet(self, b: &mut Batch, pose: &Pose) {
        for s in [-1.0, 1.0] {
            // Two swept light collectors, each with a recessed amber crystal.
            let flex = 0.045 * (pose.time * 5.0 + s).sin() - 0.072 * s * pose.lean;
            let p = |x, y, z| self.at(s * x, y, z);
            let a = p(0.175, 0.573, -0.044);
            let l = p(0.665, 0.430, -0.013);
            let tip = p(0.634 + flex, 1.015 + flex, -0.10);
            let peak = p(0.519, 0.679, 0.133);
            let back = p(0.440, 0.630, -0.213);
            b.tri(a, tip, peak, 0xffe780);
            b.tri(tip, l, peak, SHELL);
            b.tri(a, peak, l, GOLD);
            b.tri(a, tip, back, SHELL);
            b.tri(l, tip, back, 0xed5f29);
            b.tri(a, l, back, SHELL);
            b.rod(a, tip, 0.033 * self.size, GOLD);
            b.rod(l, tip, 0.033 * self.size, SHELL);
            b.dot(tip, 0.035 * self.size, CREAM);
            b.tri(
                p(0.321, 0.600, 0.146),
                p(0.595 + flex * 0.85, 0.916 + flex, 0.015),
                p(0.604, 0.505, 0.152),
                0xf45a46,
            );
            b.tri(
                p(0.401, 0.639, 0.155),
                p(0.565 + flex * 0.70, 0.849 + flex, 0.080),
                p(0.578, 0.590, 0.148),
                0xffac66,
            );
            self.ball(b, p(0.621, 0.164, -0.04), vec3(0.128, 0.222, 0.186), COBALT);
            self.ball(b, p(0.656, 0.172, 0.035), vec3(0.114, 0.166, 0.163), ICE);
        }
        self.ball(
            b,
            self.at(0.0, 0.220, 0.0),
            vec3(0.704, 0.561, 0.517),
            SHELL,
        );
        self.glass(b);
        self.face(b, pose);
        self.star(b, self.at(0.0, 0.660, 0.383), 0.099, 0xfffcd4);
        b.glow(self.at(0.0, 0.660, 0.396), 0.14 * self.size, GOLD, 0.5);
    }

    fn wing(self, b: &mut Batch, s: f32, pose: &Pose) {
        let p = |x, y, z| self.at(s * x, y, z);
        let flex = 0.09 * (s * pose.lean + pose.cheer);
        let top = p(1.388, -0.165 + flex, -0.06);
        let back = p(1.190, -0.643 + flex, 0.328);
        let keel = p(0.571, -0.702, 0.088);
        let inner = p(0.507, -0.458, -0.261);
        let join = p(1.031, -0.442 + flex, 0.205);
        b.tri(inner, top, join, 0xd9fcff);
        b.tri(keel, inner, join, 0x79bbff);
        b.tri(top, back, join, 0x427fea);
        b.tri(join, back, keel, COBALT);
        b.tri(inner, back, top, COBALT);
        b.tri(keel, back, inner, INK);
        b.rod(top, back, 0.032 * self.size, ICE);
        b.rod(top, join, 0.020 * self.size, 0xffffff);
        b.tri(
            top.lerp(back, 0.22),
            top.lerp(back, 0.44),
            join + self.rot * Vec3::Z * 0.012,
            GOLD,
        );
        b.glow(top, 0.18 * self.size, ICE, 0.65);

        // A dark collar and luminous inner lip keep the exhaust readable
        // during turns, even against a bright section of the tunnel.
        let nozzle = |z| p(0.888, -0.645, z);
        let k = self.size;
        b.cone(nozzle(-0.325), nozzle(0.269), 0.135 * k, 0.240 * k, SHELL);
        b.cone(nozzle(0.265), nozzle(0.335), 0.245 * k, 0.220 * k, CREAM);
        b.cone(nozzle(0.331), nozzle(0.406), 0.213 * k, 0.202 * k, GLASS);
        b.ring(nozzle(0.409), self.rot * Vec3::Z, 0.143 * k, 0.036 * k, ICE);
        let fire = 0.7 + 0.18 * (pose.time * 44.0 + s).sin() + 0.12 * pose.boost;
        b.cone(
            nozzle(0.407),
            nozzle(0.50 + 0.17 * fire),
            0.099 * k,
            0.026 * k,
            0xbefeff,
        );
        b.glow(nozzle(0.486), (0.24 + 0.18 * fire) * k, ICE, 0.85);
    }
}

pub(super) fn draw(b: &mut Batch, center: Vec3, size: f32, rot: Quat, pose: Pose) {
    let ship = Part { center, size, rot };
    let p = |x, y, z| ship.at(x, y, z);
    for s in [-1.0, 1.0] {
        ship.wing(b, s, &pose);
    }
    ship.ball(b, p(0.0, -0.745, 0.026), vec3(0.776, 0.251, 0.601), COBALT);
    ship.ball(
        b,
        p(0.0, -0.661, 0.060),
        vec3(0.803, 0.229, 0.665),
        0x49eeed,
    );
    ship.ball(b, p(0.0, -0.594, 0.047), vec3(0.817, 0.208, 0.706), CREAM);
    ship.ball(b, p(0.0, -0.397, 0.057), vec3(0.402, 0.228, 0.342), COBALT);
    ship.ball(
        b,
        p(0.0, -0.290, 0.080),
        vec3(0.421, 0.121, 0.392),
        0xff3766,
    );
    ship.star(b, p(0.0, -0.623, 0.793), 0.169, 0xf77d24);
    ship.star(b, p(0.0, -0.623, 0.810), 0.108, GOLD);
    b.rod(
        p(-0.505, -0.459, 0.486),
        p(0.505, -0.459, 0.486),
        0.052 * size,
        COBALT,
    );
    for s in [-1.0, 1.0] {
        let wave = if s < 0.0 { 0.0 } else { pose.wave };
        let x = 0.405 + 0.43 * wave + 0.048 * (pose.time * 11.0).sin() * wave;
        let glove = p(x * s, -0.428 + 0.52 * wave, 0.485);
        b.rod(p(0.309 * s, -0.35, 0.126), glove, 0.102 * size, SHELL);
        ship.ball(b, glove, vec3(0.147, 0.139, 0.140), 0xfff8d9);
        b.dot(
            glove + rot * vec3(-s * 0.096, -0.017, 0.077) * size,
            0.065 * size,
            CREAM,
        );
    }
    let bob = 0.023 * (pose.time * 6.0).sin() + 0.052 * pose.cheer - 0.07 * pose.hurt;
    let head = Part {
        center: p(-0.050 * pose.lean, bob, 0.054),
        size,
        rot: rot
            * Quat::from_rotation_z(0.14 * pose.lean + 0.04 * (pose.time * 3.6).sin())
            * Quat::from_rotation_y(0.12 * pose.look)
            * Quat::from_rotation_x(-0.11 * pose.cheer),
    };
    head.helmet(b, &pose);
}
