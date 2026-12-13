//! Floating laboratory. All scenery scrolling is in world units.
use super::*;

const TILE: f32 = 3.75;
const PEARL: u32 = 0xf3f7ff;
const FOAM: u32 = 0xd8f3ff;
const COPPER: u32 = 0xff9744;
const SEA: u32 = 0x1483ba;

#[derive(Clone, Copy)]
struct Atmosphere {
    cue: f32,
    dusk: f32,
    sunrise: f32,
    escape: f32,
}
impl Atmosphere {
    fn at(t: f32) -> Self {
        Self {
            cue: t,
            dusk: smooth((t - 70.82) / 3.46) * (1. - smooth((t - 83.47) / 3.08)),
            sunrise: smooth((t - 116.83) / 1.53),
            escape: smooth((t - 115.14) / 2.94),
        }
    }
    fn paint(self, day: u32, night: u32, sun: u32) -> u32 {
        mix(mix(day, night, self.dusk), sun, self.sunrise)
    }
}

pub(super) struct Track {
    distance: f32,
    bend: f32,
    pace: f32,
    hit: f32,
    hurt: f32,
    wave: f32,
    sky: Atmosphere,
}

impl Track {
    pub(super) fn new(distance: f32, pace: f32, f: &Frame, run: &Run) -> Self {
        let sky = Atmosphere::at(f.cue(COURSE_SECONDS));
        Self {
            sky,
            distance,
            bend: ((distance * 0.0176).sin() + 0.18 * (f.t * 0.716).sin()) * (1. - sky.escape),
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

    pub(super) fn draw(&self, b: &mut Batch, f: &Frame, g: &Game) {
        let lift = g.lift(f.t);
        let slide = if g.action.form == WATER {
            g.action.weight(f.t)
        } else {
            0.
        };
        let switch = sat((f.t - g.changed) / 0.38);
        let lean = (PI * switch).sin().powi(2) * [-1., -0.46, 0.46, 1.][g.form];
        let t = f.t;
        let push = self.hit * (self.hit * PI).sin();
        let jolt = self.hurt * (t * 61.).sin() + 0.39 * push * (83. * t).sin();
        let dawn = self.sky.sunrise;
        let pair = 1. - smooth((self.sky.cue - 6.026) / 2.23) + dawn;
        let breathe = smooth((self.sky.cue - 117.54) / 3.83);
        // Dip under the pipe and follow a jump without displacing the
        // on-screen timing ring or moving the next gate on its beat.
        let y = 4.05 - 0.58 * self.pace + 0.08 * jolt + 0.144 * push - 0.46 * dawn - 0.29 * slide
            + 0.32 * lift;
        let z =
            7.41 - 0.68 * self.pace - 0.4 * push + self.hurt * 0.27 + 1.72 * breathe - 0.12 * slide;
        let lens =
            47.3 + self.pace * 5.8 - 1.07 * push - 4.2 * breathe + 1.24 * slide + 0.93 * lean.abs();
        let side = (1.213 + 0.284 * (t * 0.731).sin()) * (1. - pair * 0.862);
        let eye = vec3(side + 0.107 * jolt + 0.128 * lean, y, z);
        let angle = (y / z).atan()
            - ((0.647 - 0.079 * breathe + 0.067 * lift - 0.037 * slide) * (lens * PI / 360.).tan())
                .atan();
        let at = vec3(
            -0.161 * self.bend - 0.173 * side,
            y - angle.tan() * (z + 4.),
            -4.,
        );
        b.camera(eye, at, lens);
        let peach = (t / 13.7).sin().max(0.);
        b.sky(
            self.sky
                .paint(mix(0x1699f3, 0x476ee5, peach), 0x161646, 0xc7658b),
            self.sky
                .paint(mix(0xd0fffc, 0xffdfbb, peach), 0x937ba7, 0xffdf91),
        );
        self.sky.draw(b, t, self.distance, self.bend);
        self.road(b, f.pulse);
        self.laboratory(b, f);
        self.streaks(b);
    }

    fn paint(&self, color: u32, d: f32) -> u32 {
        let fog = smooth((d - 22.) / 39.);
        let haze = self.sky.paint(FOAM, 0x725295, 0xffedb4);
        mix(
            self.sky.paint(
                color,
                mix(color, 0x191b4d, 0.461),
                mix(color, 0x8a5466, 0.288),
            ),
            haze,
            fog,
        )
    }

    fn lane(&self, d: f32, even: bool) -> (u32, u32) {
        let energy = smooth(1. - (self.wave - d).abs() / 5.3);
        let deck = if even { 0x304488 } else { 0x354c94 };
        let scatter = 0.39 + 0.111 * (d * 1.93).sin() + 0.39 * smooth((d - 1.) / 23.);
        let middle = mix(
            self.paint(mix(deck, 0x5897f4, energy * 0.67), d),
            0xffc46c,
            self.sky.sunrise * scatter,
        );
        let edge = mix(
            self.paint(mix(0x283771, 0x24dfea, energy * 0.83), d),
            0x94525c,
            self.sky.sunrise * 0.33,
        );
        (middle, edge)
    }

    // Shadow rims blend into the exact deck gradient under each foot,
    // including the golden path reflected at the end of the race.
    pub(super) fn floor_color(&self, p: Vec3) -> u32 {
        let tile = ((self.distance - p.z) / TILE).floor();
        let (a, b) = self.lane(
            tile * TILE - self.distance,
            (tile as i32).rem_euclid(2) == 0,
        );
        mix(a, b, p.x.abs() / 1.69)
    }

    fn road(&self, b: &mut Batch, pulse: f32) {
        let step = TILE;
        let tick = (self.distance / step).floor() as i32;
        let shift = self.distance.rem_euclid(step);
        for j in -2..21 {
            let d = j as f32 * step - shift;
            let a = self.at(d);
            let c = self.at(d + step);
            let tone = |color| self.paint(color, d);
            let even = (j + tick).rem_euclid(2) == 0;
            let energy = smooth(1. - (self.wave - d).abs() / 5.3);
            let (middle, edge) = self.lane(d, even);
            let glow = mix(
                mix(self.sky.paint(0x42e9ff, 0x7b68ff, 0xffd87c), WHITE, energy),
                0xff4566,
                self.hurt,
            );
            let strip = |b: &mut Batch, l: Vec3, r: Vec3, color| {
                b.quad(a + l, a + r, c + r, c + l, tone(color));
            };
            for s in [-1., 1.] {
                let lane = Vec3::X * (1.69 * s);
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

    fn laboratory(&self, b: &mut Batch, f: &Frame) {
        let t = f.t;
        for side in 0..2 {
            let s = side as f32 * 2. - 1.;
            let step = 17.7;
            let travel = self.distance + side as f32 * step * 0.45;
            let tick = (travel / step).floor() as i32;
            for i in 0..4 {
                let d = i as f32 * step - travel.rem_euclid(step);
                // Stop placing new lab stations past the final gate, so
                // the remaining equipment streams naturally out of view.
                let arrival = Frame {
                    t: t + d / (8. + 18. * self.pace),
                    ..*f
                };
                if d < -3. || arrival.cue(COURSE_SECONDS) > 116.64 {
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
                let solution = liquid[((i + tick + side + (i + tick) / 4).rem_euclid(4)) as usize];
                let haze = smooth((d - 8.) / 30.) * 0.41;
                let color = mix(
                    mix(solution, 0xaacdfa, 0.12 + haze),
                    0x7678df,
                    self.sky.dusk * 0.491,
                );
                let pearl = mix(PEARL, 0x7781b3, self.sky.dusk);
                let copper = mix(COPPER, 0xf87d86, self.sky.dusk);
                let sea = mix(SEA, 0x37376e, self.sky.dusk);
                b.cone(p - Vec3::Y * 1.9, p, 0.68, 2.55, sea);
                b.cone(p, p + Vec3::Y * 0.29, 2.55, 2.31, pearl);
                let p = p + Vec3::Y * 0.29;
                let at = |y| p + Vec3::Y * y;
                match j {
                    0 => {
                        // A flask on an induction plate, with a light streak
                        // following the slope of the glass down to the rim.
                        b.cone(p, at(0.41), 2.28, 2.13, 0x224082);
                        b.cone(at(0.41), at(0.63), 2.13, 2.13, copper);
                        b.cone(at(0.63), at(1.14), 1.65, 2.08, color);
                        b.cone(at(1.14), at(3.27), 2.08, 1.17, color);
                        b.cone(at(3.27), at(4.26), 1.17, 0.706, 0xafebff);
                        b.cone(at(4.26), at(5.66), 0.706, 0.72, 0xa4dcfa);
                        b.cone(at(5.49), at(5.85), 0.916, 0.964, pearl);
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
                        b.cone(at(h), at(h + 1.3), 1.635, 0.847, pearl);
                        b.rod(at(h + 1.3), at(h + 2.3), 0.811, sea);
                        b.cone(at(h + 2.1), at(h + 2.43), 0.968, 1.03, copper);
                        if detail {
                            b.cone(at(h - 0.15), at(h + 0.03), 1.719, 1.69, 0x447eab);
                            b.cone(at(0.391), at(0.751), 1.877, 1.752, pearl);
                            b.cone(at(h + 1.24), at(h + 1.456), 0.967, 0.967, 0xffc44f);
                            for x in [-0.726, -0.654] {
                                let offset = vec3(x * s, 0., 1.52);
                                b.rod(at(1.) + offset, at(h - 0.49) + offset, 0.036, pearl);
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
                            b.rod(p + off, at(h - 0.7) + off, 0.19, pearl);
                            b.rod(at(h - 0.7) + off, at(h - 0.7), 0.182, copper);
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
                        b.cone(p, at(1.74), 1.88, 0.596, pearl);
                        b.rod(at(1.74), at(2.15), 0.72, copper);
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
                            b.dot(center + tilt * vec3(a, 0., c) * 2.47, 0.273, copper);
                        }
                    }
                    _ => {
                        b.cone(p, at(6.42), 1.23, 1.747, pearl);
                        b.cone(at(6.26), at(6.71), 2.21, 2.53, sea);
                        b.cone(at(6.71), at(8.03), 2.28, 1.895, 0x44cde7);
                        b.ball(at(8.09), vec3(2.22, 1.245, 2.22), pearl);
                        b.rod(at(9.05), at(10.99), 0.086, 0x235791);
                        b.dot(at(11.), 0.247, 0xff5239);
                        if detail {
                            for y in [1.69, 3.49, 5.29] {
                                let r = 1.32 + y * 0.082;
                                b.cone(at(y), at(y + 0.33), r, r + 0.044, 0x2385b8);
                                b.cone(at(y + 0.33), at(y + 0.466), r + 0.116, r + 0.11, copper);
                            }
                            for k in 0..8 {
                                let (z, x) = (PI * k as f32 / 8.).sin_cos();
                                let off = vec3(x, 0., z);
                                b.rod(at(6.67) + off * 2.32, at(8.019) + off * 1.93, 0.065, pearl);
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
        let count = (12. + 31. * self.pace + 18. * self.hit) * (1. - 0.897 * self.sky.sunrise);
        for i in 0..count as i32 {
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

// Wisps in a cloud bank differ only in position and scale. Share the
// gradient around the rim instead of rebuilding it for every single puff.
struct Mist {
    top: u32,
    center: u32,
    rim: [(f32, f32, u32); 18],
}

impl Mist {
    fn new(top: u32, shadow: u32) -> Self {
        Self {
            top,
            center: mix(top, shadow, 0.119),
            rim: std::array::from_fn(|i| {
                let (x, y) = (TAU * (i + 1) as f32 / 18.).sin_cos();
                let tint = mix(top, shadow, sat(0.5 - y * 0.63 + x * 0.29) * 0.92);
                (x, y, tint)
            }),
        }
    }

    fn draw(&self, b: &mut Batch, p: Vec3, w: f32, h: f32) {
        let mut last = p + Vec3::Y * h;
        let mut previous = self.top;
        for &(x, y, tint) in &self.rim {
            let next = p + vec3(x * w, y * h, 0.);
            b.gradient(
                [p, last, next],
                [Vec3::ZERO; 3],
                [self.center, previous, tint],
            );
            previous = tint;
            last = next;
        }
    }
}

impl Atmosphere {
    fn draw(self, b: &mut Batch, t: f32, distance: f32, bend: f32) {
        // A vertically graded sky is anchored to the world horizon so the
        // sun stays low on the road as the camera cranes out.
        let end = self.sunrise;
        let cloud = self.paint(0xf5ffff, 0x786eaa, 0xffd395);
        let underside = self.paint(0x67a5ea, 0x34306a, 0xaa5570);
        let horizon = self.paint(0xc2e8ff, 0x8062a7, 0xffedbb);
        let colors = [
            (-62., self.paint(0xcbecff, 0x292454, 0xba597c)),
            (0., horizon),
            (8., self.paint(0x66c3fe, 0x514183, 0xffd27d)),
            (18., self.paint(0x36a1f5, 0x292558, 0xff8c61)),
            (34., self.paint(0x128aea, 0x12153d, 0xac476c)),
            (81., self.paint(0x1d70c9, 0x0b102d, 0x28195c)),
        ];
        for band in colors.windows(2) {
            let (a, u) = band[0];
            let (c, v) = band[1];
            let p = |x, y| vec3(x, y, -121.);
            b.gradient(
                [p(-189., a), p(189., a), p(189., c)],
                [Vec3::ZERO; 3],
                [u, u, v],
            );
            b.gradient(
                [p(-189., a), p(-189., c), p(189., c)],
                [Vec3::ZERO; 3],
                [u, v, v],
            );
        }
        let sun = vec3(
            (-33.42 - bend * 2.) * (1. - self.escape),
            15.74 + 2.8 * self.dusk - 4.4 * end,
            -104.,
        );
        let radius = 6.84 + end * 4.13;
        let light = self.paint(0xfff1a3, 0xe0e0ff, 0xfffcda);
        Mist::new(light, mix(light, 0xffad62, end * 0.653)).draw(b, sun, radius, radius);
        let corona = sun + vec3(1.68 * (1. - self.escape), -0.571, 5.5);
        b.glow(
            corona,
            21. + end * 22.,
            self.paint(0xffde8a, 0x9d8bff, 0xffb43d),
            0.54 + 0.21 * end,
        );
        b.glow(corona, 12.6 + end * 2.37, light, 0.52);
        if self.dusk > 0. {
            for i in 0..64 {
                let k = i as f32;
                let x = (k * 5.441).sin() * 74.;
                let y = 7. + (k * 17.621).sin().abs() * 25.;
                let p = vec3(x, y, -96.);
                let life = self.dusk * (0.41 + 0.58 * (k + t * 3.).sin().abs());
                if life > 0.061 {
                    b.tri(
                        p + vec3(-0.19, 0., 0.),
                        p + vec3(0.19, 0., 0.),
                        p + Vec3::Y * 0.34,
                        mix(0x31265e, 0xfff8f5, life),
                    );
                    b.glow(p, 0.86, 0xe9cdff, life);
                }
            }
        }
        let clouds = Mist::new(cloud, underside);
        let haze = Mist::new(horizon, underside);
        for i in -5..=5 {
            let k = i as f32;
            let x = 14.94 * k - bend * 6.36;
            let y = (k * 7.938).sin() * 4.53 - end * (4.61 + 1.71 * (k * 1.04).cos());
            let p = vec3(x, y, -84. + (k * 2.74).sin() * 3.);
            for (dx, dy, r) in [(-7., -1., 7.), (0., 0., 8.), (7., -2., 6.)] {
                clouds.draw(b, p + vec3(dx, dy, dy), r, r * 0.71);
            }
            let p = vec3(
                k * 11.488 - bend * 6.94,
                -3.31 + (k * 3.69).cos() * 2.48 - 3.13 * end,
                -67.,
            );
            haze.draw(b, p + Vec3::Z * (k * 1.73).cos(), 7.68, 5.01);
            for side in [-1., 1.] {
                let travel = distance * 0.28;
                let tick = (travel / 6.12).floor() + k + side;
                let c = vec3(
                    side * (12.04 + (tick * 2.84).cos() * 3.23),
                    -6.54 + (tick * 2.47).sin() * 1.02 + 1.437 * end,
                    -(k + 5.) * 6.12 + travel.rem_euclid(6.12),
                );
                clouds.draw(b, c, 6.32, 4.28);
            }
        }
        if self.cue > 116.36 {
            self.finale(b, t);
        }
    }

    fn finale(self, b: &mut Batch, t: f32) {
        let u = sat((self.cue - 116.36) / 1.714);
        if u < 1. {
            // The wind opens a gap in the canopy. Lower wisps move along
            // the shoulders of the road, well clear of the crossing line.
            let size = (PI * u).sin();
            let low_clouds = Mist::new(0xfffffc, 0xe8aaa4);
            let crests = Mist::new(0xfffffd, 0xffd6bb);
            for s in [-1., 1.] {
                for i in 0..13 {
                    let k = i as f32;
                    let low = i % 3 == 0;
                    let x = if low {
                        6.7 + 0.61 * (k * 1.61).sin()
                    } else {
                        0.36 + 0.489 * k + 0.21 * s
                    };
                    let y = if low {
                        0.16 + 1.79 * (k * 1.27).sin()
                    } else {
                        4.79 + 0.61 * (k * 2.316).sin() + 0.116 * k
                    };
                    let spread = smooth((u - 0.36) / 0.58);
                    let p = vec3(
                        s * (x + spread * 6.98),
                        y + spread * 0.74,
                        -24.12 + 28.1 * u - k * 0.86,
                    );
                    let r = size * (2.32 + 0.086 * k);
                    low_clouds.draw(b, p, r * 1.24, r * 0.806);
                    let crest = p + vec3(s * r * 0.436, r * 0.339, 0.108);
                    crests.draw(b, crest, r * 0.849, r * 0.513);
                }
            }
        }
        let finish = self.sunrise;
        if finish < 0.024 {
            return;
        }
        for i in 0..12 {
            let k = i as f32;
            let a = k * TAU / 12.;
            let (x, y) = a.sin_cos();
            let origin = vec3((self.escape - 1.) * 32.7, 15.74 - 4.4 * finish, -101.);
            let dir = vec3(x, y, 0.);
            let rim = vec3(y, -x, 0.);
            let strength = 0.38 * finish;
            let color = mix(0xffc36d, 0xffefd7, strength);
            let p = origin + dir * 10.9;
            let len = 3.4 + 1.2 * (t + k).sin();
            let width = 0.19 + 0.09 * (k * 2.78).cos();
            b.tri(p + rim * width, p - rim * width, p + dir * len, color);
        }
        // Slender high clouds move slowly relative to the runners.
        for j in 0..12 {
            let k = j as f32;
            let side = if j % 2 == 0 { -1. } else { 1. };
            let p = vec3(
                side * (12.64 + (k * 1.292).sin().abs() * 33.),
                3.2 + (k * 4.142).sin().abs() * 11.6,
                -61.,
            );
            let span = 8.61 + 6.4 * (t * 0.17 + k).sin();
            let c = mix(0xffedd0, 0xffac79, (k * 3.161).sin().abs());
            Mist::new(c, 0xf7856c).draw(b, p, span * finish, 0.31);
        }
        // Gold motes are individually ballistic and taper out near the lens.
        for i in 0..39 {
            let k = i as f32;
            let a = (k * 0.737 + t * 0.583).fract();
            let x = (k * 5.61).sin();
            let p = vec3(
                x * 7.32,
                (k * 3.778).sin() * 3.75 + 1.31 + a * 2.59,
                -13.12 + a * 14.6,
            );
            let size = 0.092 * (a * PI).sin() * finish;
            let u = Vec3::X * size;
            let v = Vec3::Y * size;
            b.quad(p + v, p + u * 0.292, p - v, p - u * 0.292, WHITE);
            b.quad(p + u, p + v * 0.21, p - u, p - v * 0.21, 0xfff8bd);
            b.glow(p, size * 3.74, 0xffce6c, 0.87);
        }
    }
}
