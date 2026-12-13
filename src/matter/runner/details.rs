//! Face, cut crystal facets, ripples, convection curls and charge trails.
//! All effects follow the local skeleton and the music clock.
use super::*;

fn twinkle(b: &mut Batch, p: Vec3, r: f32, c: u32) {
    let (x, y) = (Vec3::X * r, Vec3::Y * r);
    for s in [-1., 1.] {
        b.tri(p - y * 0.19, p + y * 0.19, p + x * 0.77 * s, c);
        b.tri(p - x * 0.23, p + x * 0.23, p + y * s, c);
    }
}

impl Avatar {
    pub(super) fn detail(&self, b: &mut Batch, body: Node) {
        let t = self.time;
        let z = self.blend([0.695, 0.723, 0.563, 0.786]);
        if self.portrait {
            let y = self.blend([0.015, -0.105, -0.012, 0.009]);
            self.face(b, body.child(vec3(0., y, -z), Quat::IDENTITY));
        } else {
            self.sash(b, body, z);
        }
        let outgoing = self.transition < 0.5;
        let form = if outgoing { self.previous } else { self.form };
        let u = (2. * self.transition - 1.).abs();
        match form {
            ICE => self.crystal(b, body, u),
            WATER => self.droplets(b, body, u),
            VAPOR => self.curls(b, body, u),
            _ => self.current(b, body, u),
        }
        if form == ICE || form == WATER {
            for side in [-1., 1.] {
                let v = body.child(vec3(side * 0.751, -0.05, 0.), Quat::IDENTITY);
                v.oval(b, Vec3::ZERO, vec3(0.106, 0.212, 0.205) * u, NAVY);
                v.oval(
                    b,
                    vec3(side * 0.048, 0., 0.),
                    vec3(0.098, 0.174, 0.174) * u,
                    SUN,
                );
                v.oval(
                    b,
                    vec3(side * 0.115, 0.018, 0.),
                    vec3(0.048, 0.089, 0.103) * u,
                    0xfff2b3,
                );
            }
        }
        if !self.portrait && self.hurt > 0. {
            body.glow(b, Vec3::Z * z, 0.99, 0xff2e44, 0.74 * self.hurt);
        }
        let sparkle = if self.portrait { -0.52 } else { 0.52 };
        let core = body.pos(vec3(-0.56, 0.56, sparkle));
        if form == ICE || form == PLASMA {
            twinkle(b, core, body.s.y * (0.073 + 0.026 * (t * 6.7).sin()), WHITE);
        }
    }

    fn face(&self, b: &mut Batch, face: Node) {
        let t = self.time;
        let blink = 1. - 0.942 * (PI * sat(((t + 0.35).rem_euclid(3.7) - 3.48) / 0.22)).sin();
        for s in [-1., 1.] {
            let eye = face.child(
                vec3(0.268 * s, 0.066, 0.024),
                Quat::from_rotation_y(if self.form == ICE { 0. } else { -0.205 * s }),
            );
            eye.oval(
                b,
                vec3(0., 0., -0.032),
                vec3(0.131, 0.205 * blink, 0.071),
                0x0a1340,
            );
            if blink > 0.37 {
                eye.oval(
                    b,
                    vec3(0., -0.093 * blink, -0.086),
                    vec3(0.083, 0.064 * blink, 0.017),
                    0x366dde,
                );
                eye.oval(
                    b,
                    vec3(0.037, 0.065 * blink, -0.096),
                    vec3(0.048, 0.052 * blink, 0.018),
                    WHITE,
                );
                eye.dot(b, vec3(-0.046, 0.006, -0.102), 0.018, WHITE);
            }
            let z = if self.form == ICE { -0.022 } else { 0.102 };
            face.oval(
                b,
                vec3(0.465 * s, -0.104, z),
                vec3(0.103, 0.052, 0.052),
                0xff7395,
            );
        }
        // Curved smile with a separate coral tongue; the corners
        // stay higher than the centre as the jaw opens on the beat.
        let mouth = face.child(vec3(0., -0.14, -0.034), Quat::IDENTITY);
        let open = 0.091 + 0.021 * (self.time * 5.3).cos();
        let point = |i: usize, row: usize| {
            let u = i as f32 / 6. - 1.;
            let upper = 0.038 * u * u;
            let drop = open * (1. - u * u);
            let y = match row {
                0 => upper,
                1 => upper - drop * 0.635,
                _ => upper - drop,
            };
            mouth.pos(vec3(0.154 * u, y, -0.023 * (1. - u * u)))
        };
        for j in 0..12 {
            for row in 0..2 {
                let c = if row == 1 && (2..10).contains(&j) {
                    0xff6173
                } else {
                    0x411433
                };
                b.quad(
                    point(j, row),
                    point(j + 1, row),
                    point(j + 1, row + 1),
                    point(j, row + 1),
                    c,
                );
            }
        }
    }

    // The knot follows the body, the delayed loose ends trail the runner.
    fn sash(&self, b: &mut Batch, body: Node, depth: f32) {
        let s = if self.partner { 1. } else { -1. };
        let cloth = if self.partner { 0xfff3b7 } else { RED };
        let base = body.pos(vec3(0.39 * s, -0.429, depth * 0.85));
        let slide = self.action_for(WATER);
        let width = 0.088 * body.s.y;
        let mut prev = base;
        for j in 1..=12 {
            let u = j as f32 / 12.;
            let wave = (u * 7.3 - self.time * 10.5).sin();
            let p = base
                + vec3(
                    s * (1.10 * u + 0.095 * wave * u),
                    u * (0.215 + 0.125 * wave) * (1. - slide),
                    u * (0.95 + 0.09 * wave),
                ) * body.s.x;
            let up = Vec3::Y * width * (1. - 0.4 * u);
            b.quad(
                prev - up,
                p - up,
                p + up,
                prev + up,
                mix(cloth, 0xff9935, 0.21 + 0.17 * wave),
            );
            b.quad(
                prev + up * 0.62,
                p + up * 0.62,
                p + up * 1.01,
                prev + up * 1.01,
                SUN,
            );
            prev = p;
        }
        body.oval(
            b,
            vec3(0.39 * s, -0.429, depth * 0.85),
            vec3(0.14, 0.115, 0.127),
            cloth,
        );
    }
    fn crystal(&self, b: &mut Batch, n: Node, k: f32) {
        let face = if self.portrait { -1. } else { 1. };
        // An asymmetric little crown grows out of three planes of the ice.
        for (x, h, r) in [
            (-0.38, 0.22, 0.136),
            (-0.124, 0.365, 0.215),
            (0.138, 0.191, 0.126),
        ] {
            let base = vec3(x, 0.662, 0.07);
            let top = base + vec3(x * 0.32, h + 0.112, 0.073) * k;
            for j in 0..5 {
                let p = |i: i32| {
                    let (sx, cz) = (i as f32 * TAU / 5.).sin_cos();
                    n.pos(base + vec3(sx, 0., cz) * r * k)
                };
                b.gradient(
                    [p(j), p(j + 1), n.pos(top)],
                    [Vec3::ZERO; 3],
                    [
                        0x3197fa,
                        if j % 2 == 0 { 0x7cd9ff } else { 0x408ffd },
                        WHITE,
                    ],
                );
            }
        }
        for side in [-1., 1.] {
            let d = n.child(
                vec3(side * 0.49, side * 0.444, 0.703 * face * k),
                Quat::from_rotation_z(-0.55),
            );
            d.oval(b, Vec3::ZERO, vec3(0.043, 0.118, 0.017), 0xcbfaff);
            d.dot(b, vec3(0.111, -0.033, 0.), 0.028, WHITE);
            d.dot(b, vec3(0., -0.221, 0.), 0.034, 0xbbfaff);
        }
        if self.portrait {
            return;
        }
        for j in 0..3 {
            let (x, y) = (j as f32 * PI / 3.).sin_cos();
            let d = n.child(
                vec3(0., 0.02, 0.704 * k),
                Quat::from_rotation_z(-j as f32 * PI / 3.),
            );
            d.line(b, vec3(0., -0.316, 0.), vec3(0., 0.316, 0.), 0.034, WHITE);
            for s in [-1., 1.] {
                let v = vec3(x, y, 0.) * s;
                for sign in [-1., 1.] {
                    let a = vec3(0., 0.02, 0.708 * k);
                    n.line(
                        b,
                        a + v * 0.156,
                        a + v * 0.238 + vec3(-v.y, v.x, 0.) * sign * 0.084,
                        0.023,
                        0xd5ffff,
                    );
                }
            }
        }
        let a = self.action_for(ICE);
        if a > 0.02 {
            for side in [-1., 1.] {
                for j in 0..3 {
                    let y = 0.39 - j as f32 * 0.31;
                    b.cone(
                        n.pos(vec3(side * 0.682, y, -0.21)),
                        n.pos(vec3(side * (0.8 + 0.32 * a), y + 0.12, -1.04 * a)),
                        0.134 * a * n.s.x,
                        0.,
                        0x96fcff,
                    );
                }
            }
        }
    }
    fn droplets(&self, b: &mut Batch, n: Node, k: f32) {
        let t = self.time;
        let side = if self.portrait { -1. } else { 1. };
        let gleam = n.child(
            vec3(0.366, 0.372, 0.394 * side * k),
            Quat::from_rotation_z(-0.65),
        );
        gleam.oval(b, Vec3::ZERO, vec3(0.078, 0.174, 0.051), 0xcdfffb);
        gleam.dot(b, vec3(-0.116, 0.154, 0.), 0.037, WHITE);
        for (i, x) in [(-0.308, 0.123), (-0.39, -0.048), (0.4, -0.18)] {
            if !self.portrait {
                let p = vec3(i, x + 0.034 * (t * 3.54 + i * 9.).sin(), 0.617 * k);
                n.oval(b, p, Vec3::splat(0.082), 0x64ffef);
                n.dot(b, p + vec3(-0.02, 0.033, 0.062), 0.028, WHITE);
            }
        }
        for j in 0..3 {
            let phase = (t * 0.91 + j as f32 / 3.).fract();
            let p = vec3(
                -0.41 - 0.316 * phase,
                0.565 + 0.54 * phase,
                0.18 + 0.23 * phase,
            );
            let r = (PI * phase).sin() * 0.093 * k;
            n.oval(b, p, vec3(r, r * 1.26, r), 0x3eedd9);
            n.dot(b, p + vec3(-0.03, 0.028, 0.054), r * 0.36, WHITE);
        }
        if !self.portrait {
            // A water mark follows the convex back, not a flat disk.
            let droplet = |x: f32, y: f32| {
                let z = (0.79 * 0.79 - x * x - (y + 0.13).powi(2)).max(0.).sqrt() * 0.93 + 0.02;
                n.pos(vec3(x, y, z * k))
            };
            for j in 0..20 {
                let at = |i: usize| {
                    let (sx, cy) = (i as f32 * TAU / 20.).sin_cos();
                    droplet(0.185 * sx * (1. - 0.54 * cy), -0.09 + 0.271 * cy)
                };
                b.tri(droplet(0., -0.094), at(j), at(j + 1), 0xd2fff3);
            }
        }
    }

    fn curls(&self, b: &mut Batch, n: Node, k: f32) {
        let a = self.action_for(VAPOR);
        for side in [-1., 1.] {
            let point = |j: i32| {
                let t = j as f32 / 21.;
                let (x, y) = (t * TAU * 1.23 - 1.92).sin_cos();
                let r = 0.274 - 0.206 * t;
                n.pos(vec3(
                    side * (1.134 + 0.17 * a + y * r) * k,
                    0.31 + x * r + 0.041 * (self.time * 3.4 + side).sin(),
                    0.055,
                ))
            };
            for j in 0..21 {
                let w = Vec3::Y * (0.034 * n.s.y);
                let p = point(j);
                let q = point(j + 1);
                let v = (q - p).cross(Vec3::Z).normalize_or_zero() * w.y;
                b.quad(p - v, p + v, q + v, q - v, WHITE);
            }
            n.dot(
                b,
                vec3(side * 1.116, 0.609 + 0.074 * (self.time * 4.).sin(), 0.12),
                0.072 * k,
                0xffdf69,
            );
            if !self.portrait {
                for j in 0..2 {
                    let y = 0.012 - j as f32 * 0.167;
                    n.line(
                        b,
                        vec3(0., y + 0.146, 0.601 * k),
                        vec3(side * 0.209, y, 0.58 * k),
                        0.045,
                        0xfd982a,
                    );
                }
            }
        }
    }
    fn current(&self, b: &mut Batch, n: Node, k: f32) {
        let t = self.time;
        let a = self.action_for(PLASMA);

        if !self.portrait {
            for (s, c, depth) in [(1.19, 0xee60fa, 0.819), (1., 0xfffddc, 0.836)] {
                let plane = |x, y| n.pos(vec3(x, y, depth * k));
                b.tri(
                    plane(0.09 * s, 0.414 * s),
                    plane(-0.206 * s, -0.045 * s),
                    plane(0.068 * s, 0.02 * s),
                    c,
                );
                b.tri(
                    plane(-0.103 * s, -0.394 * s),
                    plane(0.213 * s, 0.109 * s),
                    plane(-0.035 * s, 0.073 * s),
                    c,
                );
            }
        }
        for j in 0..2 {
            let sign = if j == 0 { 1. } else { -1. };
            let axis = Quat::from_rotation_z(sign * (0.58 + 0.14 * (t * 2.).cos() + a * 1.42))
                * Quat::from_rotation_x(if self.portrait {
                    0.81 + sign * 0.059 * (t * 2.).sin()
                } else {
                    0.535 + sign * 0.124 * (t * 3.4).sin()
                });
            let c = if j == 0 { 0xffb6fe } else { 0x8beaff };
            let orbit = n.child(Vec3::ZERO, axis);
            let point = |u: f32, r: f32| {
                let (x, z) = u.sin_cos();
                orbit.pos(vec3(x * r * (1.26 + 0.23 * a), 0., z * r * 1.065) * k)
            };
            for i in 0..40 {
                let u = i as f32 * TAU / 40.;
                let next = (i + 1) as f32 * TAU / 40.;
                let w = if self.portrait { 0.019 } else { 0.027 };
                b.quad(
                    point(u, 1. - w),
                    point(u, 1. + w),
                    point(next, 1. + w),
                    point(next, 1. - w),
                    c,
                );
            }
            let p = point(sign * (t * 3.9 + 1.62 * a) + j as f32 * 2.93, 1.);
            b.dot(p, 0.105 * k * n.s.x, c);
            b.glow(p, 0.43 * n.s.x, c, 0.83 * k);
        }
        for j in 0..6 {
            let theta = j as f32 * TAU / 6. + t * 0.667;
            let mut last = Vec3::ZERO;
            for i in 0..=15 {
                let v = (i as f32 / 15. - 0.5) * 2.47;
                let (x, z) = (theta + 0.166 * (v * 6.12 + t * 3.1).sin() + 0.18 * v).sin_cos();
                let p = n.pos(vec3(x * v.cos(), v.sin(), z * v.cos()) * (k * 0.811));
                if i > 0 && (!self.portrait || z > 0.43) {
                    let w = (p - last).cross(Vec3::Z).normalize_or_zero() * 0.013 * n.s.x;
                    b.quad(last - w, last + w, p + w, p - w, 0xff8bee);
                }
                last = p;
            }
        }
        if a > 0.05 {
            for j in 0..8 {
                let (x, y) = (j as f32 * TAU / 8. + t * 1.72).sin_cos();
                let mut last = n.pos(vec3(x, y, 0.) * 0.54);
                for i in 1..=6 {
                    let r = i as f32 * 0.232 * a + 0.57;
                    let dir = vec3(-y, x, 0.);
                    let p = n.pos(
                        vec3(x, y, 0.075) * r + dir * (0.12 * (t * 47. + i as f32 * 2.67).sin()),
                    );
                    let w = dir * 0.038 * n.s.x * a;
                    b.quad(last - w, last + w, p + w, p - w, 0xffdcff);
                    last = p;
                }
            }
        }
    }
    pub(super) fn wake(&self, b: &mut Batch, root: Node, body: Node) {
        let t = self.time;
        let c = self.hue();
        let a = self.action;
        let strength = if self.partner { 0.38 } else { 1. };
        for side in [-1., 1.] {
            let offset = if side < 0. { 0. } else { 0.39 };
            let count = if self.partner { 3 } else { 7 };
            for j in 0..count {
                let v = (j as f32 / count as f32 + t * 1.84 + offset).fract();
                let (x, y) = ((j as f32 + 2.) * 8.283).sin_cos();
                let width = 0.055 * strength * (1. - v) * (1. + a);
                let p = root.pos(vec3(
                    side * (0.54 + 0.43 * v + 0.17 * x),
                    0.092 + (0.28 + 0.21 * y) * v + 0.23 * a,
                    v * 1.29 + 0.04,
                ));
                match self.form {
                    ICE => twinkle(b, p, width * 1.68, 0xb1f6ff),
                    WATER => b.dot(p, width, if j % 3 == 0 { WHITE } else { c }),
                    VAPOR => b.dot(p + Vec3::Y * a * (1. - v) * 1.6, width * 2.21, 0xffeed1),
                    _ => b.glow(p, width * 3.64, c, 0.847),
                }
            }
        }
        if self.form == PLASMA {
            body.glow(b, Vec3::Z * 0.68, 1.21, 0xef53ff, 0.27 + 0.22 * a);
        }
    }
}
