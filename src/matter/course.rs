//! Floating laboratory. All scenery scrolling is in world units.
use super::*;

const PEARL: u32 = 0xf3f7ff;
const FOAM: u32 = 0xd8f3ff;
const COPPER: u32 = 0xff9744;
const SEA: u32 = 0x1483ba;

pub(super) struct Track {
    distance: f32,
    bend: f32,
    pace: f32,
    hit: f32,
    hurt: f32,
    wave: f32,
}

impl Track {
    pub(super) fn new(distance: f32, pace: f32, f: &Frame, run: &Run) -> Self {
        Self {
            distance,
            bend: (distance * 0.0176).sin() + 0.18 * (f.t * 0.716).sin(),
            pace,
            hit: run.impact,
            hurt: run.hurt,
            wave: run.age * 48.,
        }
    }

    pub(super) fn at(&self, d: f32) -> Vec3 {
        let v = d.max(0.);
        vec3(self.bend * v * v / (135. + v * 2.1), v * v * 0.00068, -d)
    }

    pub(super) fn draw(&self, b: &mut Batch, f: &Frame) {
        let t = f.t;
        let push = self.hit * (self.hit * PI).sin();
        let jolt = self.hurt * (t * 61.).sin() + 0.39 * push * (83. * t).sin();
        let y = 4.32 - 0.60 * self.pace + 0.08 * jolt + 0.144 * push;
        let z = 7.54 - 0.62 * self.pace - 0.45 * push + self.hurt * 0.29;
        let lens = 47.3 + self.pace * 5.5 - 1.02 * push;
        let eye = vec3(0.295 * (t * 0.93).sin() + 0.161 * jolt, y, z);
        let angle = (y / z).atan() - (0.64 * (lens * PI / 360.).tan()).atan();
        let at = vec3(-0.145 * self.bend, y - angle.tan() * (z + 4.), -4.);
        b.camera(eye, at, lens);
        let peach = (t / 13.7).sin().max(0.);
        b.sky(
            mix(0x1699f3, 0x476ee5, peach),
            mix(0xd0fffc, 0xffdfbb, peach),
        );
        skyline(b, self.distance, self.bend);
        self.road(b, f.pulse);
        self.laboratory(b, t);
        self.streaks(b);
    }

    fn road(&self, b: &mut Batch, pulse: f32) {
        let step = 3.75;
        let tick = (self.distance / step).floor() as i32;
        let shift = self.distance.rem_euclid(step);
        for j in -2..21 {
            let d = j as f32 * step - shift;
            let a = self.at(d);
            let c = self.at(d + step);
            let fog = smooth((d - 22.) / 39.);
            let tone = |color| mix(color, FOAM, fog);
            let even = (j + tick).rem_euclid(2) == 0;
            let energy = smooth(1. - (self.wave - d).abs() / 5.3);
            let deck = if even { 0x304488 } else { 0x354c94 };
            let glow = mix(mix(0x42e9ff, WHITE, energy), 0xff4566, self.hurt);
            let strip = |b: &mut Batch, l: Vec3, r: Vec3, color| {
                b.quad(a + l, a + r, c + r, c + l, tone(color));
            };
            for s in [-1., 1.] {
                let lane = Vec3::X * (1.69 * s);
                let middle = tone(mix(deck, 0x5897f4, energy * 0.67));
                let edge = tone(mix(0x283771, 0x24dfea, energy * 0.83));
                b.gradient(
                    [a, a + lane, c + lane],
                    [Vec3::ZERO; 3],
                    [middle, edge, edge],
                );
                b.gradient([a, c + lane, c], [Vec3::ZERO; 3], [middle, edge, middle]);
                let xy = |x: f32, y: f32| vec3(x * s, y, 0.);
                for (l, r, color) in [
                    (xy(1.69, 0.), xy(1.753, 0.), 0x667dc8),
                    (xy(1.753, 0.), xy(2.87, 0.), 0x263669),
                    (xy(2.87, 0.), xy(3.025, 0.), glow),
                    (xy(3.025, 0.), xy(3.33, 0.), 0x162655),
                    (xy(3.33, 0.), xy(3.54, 0.24), 0xa3bfe1),
                    (xy(3.54, 0.24), xy(3.91, 0.24), PEARL),
                    (xy(3.91, 0.24), xy(4.11, 0.09), 0x6a9ecf),
                    (xy(4.11, 0.09), xy(4.11, -0.46), 0x34669b),
                ] {
                    strip(b, l, r, color);
                }
                if d > 39. {
                    continue;
                }
                let pt = |x: f32, y: f32, v: f32| a.lerp(c, v) + xy(x, y);
                let dash =
                    |b: &mut Batch, x: f32, w: f32, y: f32, u: f32, v: f32, k: f32, color| {
                        b.quad(
                            pt(x, y, u),
                            pt(x + w, y, u + k),
                            pt(x + w, y, v + k),
                            pt(x, y, v),
                            tone(color),
                        );
                    };
                dash(b, 1.86, 0.056, 0.011, 0.07, 0.73, 0., 0x6376c3);
                dash(b, 2.868, 0.157, 0.014, 0.231, 0.468, 0., PEARL);
                dash(b, 1.468, 0.216, 0.014, 0.03, 0.044, -0.024, 0x7b92d4);
                dash(b, 3.58, 0.23, 0.246, 0.015, 0.075, 0., 0x4976ad);
                for i in 0..3 {
                    let u = 0.16 + i as f32 * 0.213;
                    dash(
                        b,
                        2.28,
                        0.56,
                        0.016,
                        u,
                        u + 0.087,
                        0.115,
                        mix(if even { 0x3659a8 } else { 0x5086c7 }, glow, energy),
                    );
                }
                if even {
                    let led = mix(0xffce5e, WHITE, pulse * 0.58);
                    b.cube(
                        pt(3.75, 0.506, 0.44),
                        vec3(0.368, 0.64, 0.427),
                        Quat::IDENTITY,
                        tone(INK),
                    );
                    b.cube(
                        pt(3.75, 0.806, 0.44),
                        vec3(0.42, 0.19, 0.478),
                        Quat::IDENTITY,
                        tone(led),
                    );
                }
                strip(b, xy(3.67, 0.584), xy(3.67, 0.756), 0x327dab);
                strip(b, xy(3.67, 0.756), xy(3.85, 0.756), 0x91efff);
                strip(b, xy(3.65, 0.671), xy(3.65, 0.734), PEARL);
            }
            if d < 25. {
                b.quad(
                    a + vec3(-1.69, 0.012, 0.),
                    a + vec3(1.69, 0.012, 0.),
                    a + vec3(1.69, 0.012, -0.025),
                    a + vec3(-1.69, 0.012, -0.025),
                    0x5063ad,
                );
            }
        }
    }

    fn laboratory(&self, b: &mut Batch, t: f32) {
        for side in 0..2 {
            let s = side as f32 * 2. - 1.;
            let step = 17.7;
            let travel = self.distance + side as f32 * step * 0.45;
            let tick = (travel / step).floor() as i32;
            for i in 0..4 {
                let d = i as f32 * step - travel.rem_euclid(step);
                if d < -3. {
                    continue;
                }
                let j = (i + tick + side * 2).rem_euclid(4);
                let p = self.at(d)
                    + vec3(
                        s * (7.47 + if j == 2 { 1.84 } else { 0. }),
                        -2.41 + 0.48 * (t * 1.6 + (i + tick) as f32).sin(),
                        0.,
                    );
                let detail = d < 29.;
                let liquid = [0x2ed0cc, 0x458dff, 0xff8b35, 0xd75bff];
                let color = liquid[((i + tick + side + (i + tick) / 4).rem_euclid(4)) as usize];
                b.cone(p - Vec3::Y * 1.9, p, 0.68, 2.55, SEA);
                b.cone(p, p + Vec3::Y * 0.29, 2.55, 2.31, PEARL);
                let p = p + Vec3::Y * 0.29;
                let at = |y| p + Vec3::Y * y;
                match j {
                    0 => {
                        // A flask on an induction plate, with a light streak
                        // following the slope of the glass down to the rim.
                        b.cone(p, at(0.41), 2.28, 2.13, 0x224082);
                        b.cone(at(0.41), at(0.63), 2.13, 2.13, COPPER);
                        b.cone(at(0.63), at(1.14), 1.65, 2.08, color);
                        b.cone(at(1.14), at(3.27), 2.08, 1.17, color);
                        b.cone(at(3.27), at(4.26), 1.17, 0.706, 0xafebff);
                        b.cone(at(4.26), at(5.66), 0.706, 0.72, 0xa4dcfa);
                        b.cone(at(5.49), at(5.85), 0.916, 0.964, PEARL);
                        if detail {
                            b.cone(at(3.21), at(3.35), 1.227, 1.152, 0xf4ffff);
                            let reflect = |y: f32, x: f32| {
                                let r = 2.16 - 0.426 * (y - 1.14);
                                at(y) + vec3((x * s).sin() * r, 0., (x * s).cos() * r)
                            };
                            b.quad(
                                reflect(1.24, -0.91),
                                reflect(1.24, -0.787),
                                reflect(3.89, -0.787),
                                reflect(3.89, -0.91),
                                0xd9fbff,
                            );
                            for k in 0..3 {
                                let v = (t * 0.69 + k as f32 * 0.336).fract();
                                let pt = at(5.8 + v * 2.89)
                                    + vec3((v * 3.23 + t * 1.54).sin() * 0.66, 0., 0.);
                                b.dot(pt, 0.281 * (1. - v) + 0.118, color);
                            }
                        }
                    }
                    3 => {
                        // A graduated mixing vessel with a luminous meniscus,
                        // stopper, rising bubbles and a separate pressure tube.
                        let h = 6.22;
                        b.cone(p, at(0.47), 1.91, 1.73, 0x2b5c96);
                        b.cone(at(0.47), at(h), 1.605, 1.605, color);
                        b.cone(at(h), at(h + 1.3), 1.635, 0.847, PEARL);
                        b.rod(at(h + 1.3), at(h + 2.3), 0.811, SEA);
                        b.cone(at(h + 2.1), at(h + 2.43), 0.968, 1.03, COPPER);
                        if detail {
                            b.cone(at(h - 0.15), at(h + 0.03), 1.719, 1.69, 0x447eab);
                            b.cone(at(0.391), at(0.751), 1.877, 1.752, PEARL);
                            b.cone(at(h + 1.24), at(h + 1.456), 0.967, 0.967, 0xffc44f);
                            for x in [-0.726, -0.654] {
                                let offset = vec3(x * s, 0., 1.52);
                                b.rod(at(1.) + offset, at(h - 0.49) + offset, 0.036, PEARL);
                            }
                            for k in 1..8 {
                                let y = 0.57 + k as f32 * (h - 0.87) / 8.;
                                b.cube(
                                    at(y) + vec3(0., 0., 1.615),
                                    vec3(if k % 2 == 0 { 0.67 } else { 0.32 }, 0.067, 0.059),
                                    Quat::IDENTITY,
                                    WHITE,
                                );
                            }
                            let off = vec3(s * 2.023, 0., 0.296);
                            b.rod(p + off, at(h - 0.7) + off, 0.19, PEARL);
                            b.rod(at(h - 0.7) + off, at(h - 0.7), 0.182, COPPER);
                            for k in 0..3 {
                                let v = (t * 0.46 + k as f32 * 0.34).fract();
                                let pos = at(h + 2.4 + v * 3.4)
                                    + Vec3::X * (v * 1.24 + t * 2.).sin() * 0.57;
                                b.dot(pos, 0.23 * (1. - v) + 0.068, color);
                                let bubble = at(1.04 + 4.321 * v)
                                    + vec3(-s * (0.666 + (v * 5.).sin() * 0.33), 0., 1.52);
                                b.dot(bubble, 0.18, 0xc1faff);
                            }
                        }
                    }
                    1 => {
                        // The particle accelerator spins independently of the track.
                        b.cone(p, at(1.74), 1.88, 0.596, PEARL);
                        b.rod(at(1.74), at(2.15), 0.72, COPPER);
                        let center = at(4.95);
                        b.ball(center, Vec3::splat(0.96), color);
                        b.glow(center + Vec3::Z * 1.19, 2.24, color, 0.162);
                        for i in 0..3 {
                            let tilt = Quat::from_rotation_z(PI / 3. * i as f32)
                                * Quat::from_rotation_x(0.435);
                            b.ring(center, tilt * Vec3::Y, 2.47, 0.156, 0x4689c6);
                            if detail {
                                b.ring(center, tilt * Vec3::Y, 2.365, 0.074, 0xe6ffff);
                            }
                            let (a, c) = (t * 1.65 + i as f32 * 1.32).sin_cos();
                            b.dot(center + tilt * vec3(a, 0., c) * 2.47, 0.273, COPPER);
                        }
                    }
                    _ => {
                        b.cone(p, at(6.42), 1.23, 1.747, PEARL);
                        b.cone(at(6.26), at(6.71), 2.21, 2.53, SEA);
                        b.cone(at(6.71), at(8.03), 2.28, 1.895, 0x44cde7);
                        b.ball(at(8.09), vec3(2.22, 1.245, 2.22), PEARL);
                        b.rod(at(9.05), at(10.99), 0.086, 0x235791);
                        b.dot(at(11.), 0.247, 0xff5239);
                        if detail {
                            for y in [1.69, 3.49, 5.29] {
                                let r = 1.32 + y * 0.082;
                                b.cone(at(y), at(y + 0.33), r, r + 0.044, 0x2385b8);
                                b.cone(at(y + 0.33), at(y + 0.466), r + 0.116, r + 0.11, COPPER);
                            }
                            for k in 0..8 {
                                let (z, x) = (PI * k as f32 / 8.).sin_cos();
                                let off = vec3(x, 0., z);
                                b.rod(at(6.67) + off * 2.32, at(8.019) + off * 1.93, 0.065, PEARL);
                            }
                            b.ring(at(8.032), Vec3::Y, 2.157, 0.419, 0xffc157);
                            b.glow(at(11.) + Vec3::Z * 0.269, 0.77, 0xff5f2b, 0.811);
                        }
                    }
                }
            }
        }
    }

    fn streaks(&self, b: &mut Batch) {
        for i in 0..(12 + (31. * self.pace + self.hit * 18.) as i32) {
            let k = i as f32;
            let d = (k * 6.731 - self.distance * 1.317).rem_euclid(23.) - 2.;
            let s = if i % 2 == 0 { -1. } else { 1. };
            let x = s * (4.35 + (k * 2.842).sin().abs() * 5.97);
            let start = vec3(x, 1.72 + (k * 5.74).sin() * 4.16, -d);
            b.tri(
                start + Vec3::Y * 0.024,
                start - Vec3::Y * 0.024,
                start - Vec3::Z * (0.68 + 4.11 * self.pace + self.hit * 4.),
                if i % 3 == 0 { 0xfffdb7 } else { PEARL },
            );
        }
    }
}

fn disc(b: &mut Batch, p: Vec3, w: f32, h: f32, c: u32) {
    let mut last = p + Vec3::Y * h;
    let mut previous = c;
    for i in 1..=18 {
        let (x, y) = (TAU * i as f32 / 18.).sin_cos();
        let next = p + vec3(x * w, y * h, 0.);
        let tint = mix(c, 0x67a5ea, sat(0.5 - y * 0.63 + x * 0.29) * 0.86);
        b.gradient([p, last, next], [Vec3::ZERO; 3], [c, previous, tint]);
        previous = tint;
        last = next;
    }
}

fn skyline(b: &mut Batch, distance: f32, bend: f32) {
    let sun = vec3(-33.42 - bend * 2., 15.74, -104.);
    disc(b, sun, 6.88, 6.88, 0xfff1a3);
    let corona = sun + vec3(1.68, -0.57, 5.5);
    b.glow(corona, 21.2, 0xffde8a, 0.54);
    b.glow(corona, 12.6, 0xfff0ca, 0.52);
    for i in -5..=5 {
        let k = i as f32;
        let x = 14.94 * k - bend * 6.36;
        let y = (k * 7.938).sin() * 4.53;
        let p = vec3(x, y, -84. + (k * 2.74).sin() * 3.);
        for (dx, dy, r) in [(-7., -1., 7.), (0., 0., 8.), (7., -2., 6.)] {
            disc(b, p + vec3(dx, dy, dy), r, r * 0.71, 0xf5ffff);
        }
        let p = vec3(
            k * 11.488 - bend * 6.94,
            -3.31 + (k * 3.69).cos() * 2.48,
            -67.,
        );
        let mist = if i % 2 == 0 { 0xc2e8ff } else { 0xd5f5ff };
        disc(b, p + Vec3::Z * (k * 1.73).cos(), 7.68, 5.01, mist);
        for side in [-1., 1.] {
            let cloud = (k + 5.) * 6.12;
            let tick = (distance * 0.28 / 6.12).floor() + k + side;
            let c = vec3(
                side * (12.04 + (tick * 2.84).cos() * 3.23),
                -6.54 + (tick * 2.47).sin() * 1.02,
                -cloud + (distance * 0.28).rem_euclid(6.12),
            );
            disc(b, c, 6.32, 4.28, 0xe5f8ff);
        }
    }
}
