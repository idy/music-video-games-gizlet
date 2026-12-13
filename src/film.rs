//! Four shots of the same bay, scored to the sample cursor. All geometry
//! lives in the same coordinates, including the two paper boats.
use crate::{
    stage::{mix, Batch},
    ui::{Ui, GOLD, MILK},
};
use glam::{vec3, Quat, Vec3};
use std::f32::consts::TAU;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Scene {
    Pier,
    Night,
    Snow,
    Dawn,
}
pub const REEL: [Scene; 4] = [Scene::Pier, Scene::Night, Scene::Snow, Scene::Dawn];
impl Scene {
    pub fn name(self) -> &'static str {
        ["pier", "night", "snow", "dawn"][self as usize]
    }
    pub fn duration(self) -> f32 {
        [12., 10., 12., 21.][self as usize]
    }
    pub fn title(self, zh: bool) -> &'static str {
        (if zh {
            ["一   桥头", "二   逆风", "三   初雪", "四   天亮"]
        } else {
            [
                "I     THE PIER",
                "II     HEADWIND",
                "III     FIRST SNOW",
                "IV     DAYBREAK",
            ]
        })[self as usize]
    }
}
fn s(a: f32, b: f32, t: f32) -> f32 {
    let u = ((t - a) / (b - a)).clamp(0., 1.);
    u * u * (3. - 2. * u)
}
fn rnd(i: usize) -> f32 {
    let mut x = (i as u32 + 193).wrapping_mul(0x61749c87);
    x ^= x >> 17;
    x = x.wrapping_mul(0x786329fd);
    x ^= x >> 13;
    x as f32 / u32::MAX as f32
}
fn strip(b: &mut Batch, p: [Vec3; 4], top: u32, bottom: u32) {
    b.gradient([p[0], p[1], p[2]], [Vec3::ZERO; 3], [top, top, bottom]);
    b.gradient([p[0], p[2], p[3]], [Vec3::ZERO; 3], [top, bottom, bottom]);
}
fn square(b: &mut Batch, p: Vec3, w: f32, h: f32, c: u32) {
    let u = Vec3::X * w;
    let v = Vec3::Y * h;
    b.quad(p - u - v, p - u + v, p + u + v, p + u - v, c);
}
fn flame(b: &mut Batch, p: Vec3, h: f32, v: f32) {
    if v < 0.015 {
        return;
    }
    let size = h * v;
    let top = p + vec3(size * 0.13, size, 0.);
    b.tri(
        top,
        p + vec3(-0.32, -0.28, 0.) * size,
        p + vec3(0.32, -0.28, 0.) * size,
        0xfff6ca,
    );
    b.dot(p, size * 0.28, 0xffbe4e);
    b.glow(p + Vec3::Z * 0.06, 3.7 * size, 0xff8a27, 0.89);
    b.glow(p + Vec3::Z * 0.06, 1.4 * size, 0xffe76a, 0.98);
}
fn boat(b: &mut Batch, x: f32, z: f32, scale: f32, t: f32, lit: f32, red: bool) {
    let center = vec3(x, 0.035 + 0.026 * (t * 2.75 + x).sin(), z);
    let q = Quat::from_rotation_y(0.28 * (t * 0.48 + x).sin() + if red { 0.36 } else { -0.32 })
        * Quat::from_rotation_z(0.065 * (t * 1.88 + x).sin());
    let point = |x, y, z| center + q * vec3(x, y, z) * scale;
    let hull = if red { 0xdc4b43 } else { 0xffc957 };
    for k in [-1., 1.] {
        let f = point(0., 0.41, k * 0.445);
        let bot = point(0., 0., k * 0.28);
        for j in [-1., 1.] {
            let prow = point(1.31 * j, 0.68, 0.);
            let keel = point(0.79 * j, 0., 0.);
            let fold = point(0.66 * j, 0.47, k * 0.245);
            let c = mix(0x514468, hull, lit * 0.55 + 0.25);
            b.tri(prow, fold, keel, mix(c, 0xffcc96, 0.3));
            b.tri(keel, fold, bot, c);
            b.tri(fold, bot, f, mix(c, 0xffd88f, 0.26));
            b.tri(
                prow,
                fold,
                point(0., 0.29, 0.),
                mix(0x727298, 0xffd699, lit),
            );
            b.tri(fold, point(0., 0.29, 0.), f, mix(0x685582, 0xfff7be, lit));
            b.tri(
                prow,
                point(1.17 * j, 0.55, k * 0.04),
                fold,
                mix(hull, 0xffffff, 0.7),
            );
            b.tri(fold, point(0., 0.38, k * 0.45), f, 0xffeda9);
        }
    }
    let p = point(0., 0.66, 0.);
    // Red paper seal and gold cord on the boat nearest us.
    for side in [-1., 1.] {
        let seal = point(0., 0.246, 0.417 * side);
        let v = Vec3::Y * scale * 0.088;
        let u = q * Vec3::X * scale * 0.096;
        b.quad(
            seal - u,
            seal + v,
            seal + u,
            seal - v,
            if red { 0xffe49a } else { 0xc64034 },
        );
        b.dot(
            seal + Vec3::Z * 0.013,
            scale * 0.041,
            if red { 0xd24229 } else { 0xffdfa4 },
        );
    }
    b.cone(
        point(0., 0.26, 0.),
        p,
        scale * 0.19,
        scale * 0.17,
        mix(0x796879, 0xffefa6, lit),
    );
    flame(
        b,
        p + Vec3::Y * 0.067,
        scale * (0.32 + 0.023 * (t * 17.).sin()),
        lit,
    );
    for j in 0..16 {
        let k = j as f32;
        let pp = center
            + vec3(
                (k * 3. + t).sin() * 0.136,
                -center.y + 0.008,
                0.18 + k * 0.11,
            );
        let u = Vec3::X * (0.123 + 0.08 * (k + t * 3.).cos()) * scale;
        b.tri(
            pp - u,
            pp + u,
            pp + Vec3::Z * 0.09,
            mix(0x323763, 0xffb950, lit * (1. - k / 16.)),
        );
    }
    for k in 0..3 {
        let u = (t * 0.46 + k as f32 / 3.).fract();
        b.ring(
            vec3(x, 0.009, z),
            Vec3::Y,
            scale * (0.53 + 1.65 * u),
            0.011,
            mix(0x607ba2, 0x263459, u),
        );
    }
}
pub fn landscape(b: &mut Batch, t: f32, warm: f32, light: f32, flight: f32) {
    let night = 0x080d2b;
    let top = mix(night, 0x225c9b, warm);
    let mid = mix(0x2a376e, 0xfc8581, warm);
    let horizon = mix(0x687ab1, 0xffdd92, warm);
    b.sky(top, horizon);
    // Four uninterrupted, slightly different colour bands in the sky.
    let c = [
        horizon,
        mix(mid, horizon, 0.12),
        mix(0x293b7b, 0x9b72a5, warm),
        top,
        night,
    ];
    let levels = [-2., 7., 18., 35., 94.];
    for j in 0..4 {
        let p = |x, y| vec3(x, y, -91.);
        strip(
            b,
            [
                p(-146., levels[j + 1]),
                p(146., levels[j + 1]),
                p(146., levels[j]),
                p(-146., levels[j]),
            ],
            c[j + 1],
            c[j],
        );
    }
    for j in 0..280 {
        let p = vec3(rnd(j) * 161. - 80., rnd(j + 235) * 50. + 2., -76.);
        let r = 0.018 + 0.068 * rnd(j + 483);
        let v = 0.69 + 0.31 * (t * 2.15 + j as f32).sin();
        let color = mix(
            mix(0x222d64, 0xd08a92, warm),
            0xffffda,
            (1. - light * 0.77) * v,
        );
        if j % 13 == 0 {
            square(b, p, r * 0.51, r * 4., color);
            square(b, p, r * 3., r * 0.53, color);
            b.glow(p, 1.25, color, 0.4 * v);
        } else {
            square(b, p, r, r, color);
        }
    }
    let orb = vec3(4. - flight * 4., 10.4 + light * 5., -73.);
    let size = 3.15 + light * 2.58;
    let col = mix(0xffecd9, 0xffffe6, light);
    b.ring(orb, Vec3::Z, size * 0.5, size, col);
    b.glow(
        orb + Vec3::Z,
        17. + light * 14.,
        mix(0x6b8dff, 0xff9b40, warm),
        0.91,
    );
    b.glow(orb + Vec3::Z, 6. + light * 9., col, 0.36);
    for i in 0..34 {
        let y = 1.6 + rnd(i + 340) * 18.;
        let p = vec3((i as f32 * 28.589 + t * 0.12) % 104. - 52., y, -64.);
        let width = 2. + rnd(i + 7) * 9.;
        if (p.x - orb.x * 0.88).abs() < size + width + 2.8
            && (p.y - orb.y * 0.88).abs() < size + 1.8
        {
            continue;
        }
        let base = mix(0x465080, 0xf9aa92, warm);
        let c = mix(base, mid, rnd(i + 41) * 0.7);
        let x = Vec3::X * width;
        let dy = Vec3::Y * (0.04 + 0.28 * rnd(i + 12));
        b.tri(p - x, p + x, p + dy, c);
        b.tri(
            p - x * 0.53,
            p + x * 0.4,
            p - dy * 0.47,
            mix(horizon, c, 0.76),
        );
    }
    // Receding, broken ridge lines, each reflected below the waterline.
    for (j, z) in [-56., -39., -26.].into_iter().enumerate() {
        let v = j as f32;
        let c = mix(
            [0x3e5286, 0x233165, 0x111b43][j],
            [0xc6788a, 0x854d77, 0x402e5c][j],
            warm,
        );
        let ridge = |i: usize| {
            let x = i as f32 * 1.35 - 62.;
            let y = (1.8
                + 3.1 * rnd(i / 6 + 527 * j)
                + 0.6 * rnd(65 + i)
                + 0.96 * (x * 0.45 + v * 8.).sin())
                * (1. - v * 0.16)
                * (0.17 + 0.83 * s(2., 14., x.abs()));
            vec3(x, y, z)
        };
        for i in 0..92 {
            let a = ridge(i);
            let d = ridge(i + 1);
            let low = |p: Vec3| vec3(p.x, -0.1, p.z);
            strip(
                b,
                [a, d, low(d), low(a)],
                c,
                mix(c, horizon, 0.24 - v * 0.1),
            );
            if d.y - a.y > 0.15 {
                let lift = Vec3::Z * 0.14;
                b.tri(a + lift, low(d) + lift, d + lift, mix(c, night, 0.14));
            }
        }
    }
    let water = mix(0x0a163e, 0x422d57, warm);
    strip(
        b,
        [
            vec3(-100., 0., -65.),
            vec3(100., 0., -65.),
            vec3(100., 0., 12.),
            vec3(-100., 0., 12.),
        ],
        mix(mid, horizon, 0.32),
        water,
    );
    for i in 0..950 {
        let z = 5.8 - 31. * rnd(i + 215);
        let x = (rnd(i * 2 + 12) - 0.5) * (i % 3 + 1) as f32 * 13.6;
        let p = vec3(x, 0.004, z);
        let shine =
            s(3.65, 0., (x + 0.18 * z).abs()) * (0.36 + 0.64 * (i as f32 + t * 2.).sin().abs());
        let c = mix(
            mix(water, mid, 0.34 + 0.48 * rnd(i + 483)),
            mix(0x8dbcee, 0xffdf79, warm),
            shine,
        );
        let dx = Vec3::X * (0.04 + 0.37 * rnd(i) * (-z / 12.).clamp(0.3, 1.6));
        b.tri(
            p - dx,
            p + dx,
            p + Vec3::Z * (0.025 + 0.082 * rnd(i + 45)),
            c,
        );
    }
    for i in 0..46 {
        let x = i as f32 * 0.9 - 21.;
        if x.abs() < 3.6 {
            continue;
        }
        let k = rnd(i);
        let h = 0.39 + 1.35 * k;
        let p = vec3(x, 0., -20. + rnd(i + 12) * 2.);
        let tint = mix(0x162449, 0x573659, warm);
        square(b, p + Vec3::Y * h * 0.5, 0.46, h * 0.5, tint);
        b.tri(
            p + vec3(-0.58, h, 0.),
            p + vec3(0., h + 0.5, 0.),
            p + vec3(0.56, h, 0.),
            mix(night, tint, 0.52),
        );
        if k > 0.24 || light > 0.5 {
            for u in [-0.14, 0.14] {
                let w = p + vec3(u, h * 0.64, 0.01);
                square(b, w, 0.057, 0.11, 0xffd484);
                b.glow(w + Vec3::Z * 0.03, 0.57, 0xff9f48, 0.5);
            }
            let a = p + Vec3::Y * 0.012;
            b.tri(
                a - Vec3::X * 0.064,
                a + Vec3::X * 0.064,
                a + Vec3::Z * 3.,
                0xc78b77,
            );
        }
    }
}
fn pier(b: &mut Batch, t: f32, warm: f32) {
    for i in 0..21 {
        let z = i as f32 * 0.385 + 1.0;
        let color = mix(0x423453, 0x97605a, warm * 0.75 + rnd(i) * 0.2);
        b.cube(
            vec3(0., 0.155, z),
            vec3(3.85 - rnd(i + 72) * 0.14, 0.16, 0.371),
            Quat::IDENTITY,
            color,
        );
        for side in [-1., 1.] {
            b.dot(vec3(side * 1.43, 0.242, z), 0.022, 0xb57b68);
        }
    }
    for side in [-1., 1.] {
        for j in 0..4 {
            let v = vec3(side * 1.9, 0.02, 1. + j as f32 * 2.36);
            b.rod(v, v + Vec3::Y * 1.2, 0.127, 0x312441);
            for y in [0.84, 0.92, 1., 1.16] {
                b.rod(v + Vec3::Y * y, v + Vec3::Y * (y + 0.053), 0.146, 0xb48069);
            }
            if j < 3 {
                let path = |u: f32| v + vec3(0., 0.92 - 1.25 * u * (1. - u), u * 2.36);
                for q in 0..8 {
                    let u = q as f32 / 8.;
                    b.rod(path(u), path(u + 0.125), 0.028, 0x9a6761);
                }
            }
            if j == 0 {
                let p = v + Vec3::Y * 1.22;
                b.cube(
                    p + Vec3::Y * 0.25,
                    vec3(0.29, 0.51, 0.29),
                    Quat::IDENTITY,
                    0xffbf65,
                );
                for i in [-1., 1.] {
                    for k in [-1., 1.] {
                        let a = p + vec3(i * 0.156, 0., k * 0.156);
                        b.rod(a, a + Vec3::Y * 0.5, 0.018, 0x211934);
                    }
                }
                b.cone(p + Vec3::Y * 0.49, p + Vec3::Y * 0.72, 0.34, 0.02, 0x252344);
                b.glow(
                    p + vec3(0., 0.25, 0.19),
                    1.55,
                    0xff8921,
                    0.69 + 0.08 * (t * 6.).sin(),
                );
            }
        }
    }
    // A red scarf streams from the post, with a line of gold thread.
    let hem = |u: f32, h: f32| {
        vec3(
            -1.9 + u * 1.68,
            1.07 - 0.47 * (u * 3.12).sin() + 0.073 * u * (t * 5. - u * 9.).cos() + h,
            1.19 + u * 0.46,
        )
    };
    for i in 0..21 {
        let a = i as f32 / 21.;
        let d = a + 1. / 21.;
        b.quad(
            hem(a, 0.),
            hem(d, 0.),
            hem(d, -0.153),
            hem(a, -0.153),
            mix(0xac1437, 0xff5244, a),
        );
        b.quad(
            hem(a, -0.1) + Vec3::Z * 0.01,
            hem(d, -0.1) + Vec3::Z * 0.01,
            hem(d, -0.114) + Vec3::Z * 0.01,
            hem(a, -0.114) + Vec3::Z * 0.01,
            0xffc665,
        );
    }
}
pub fn lantern(b: &mut Batch, p: Vec3, h: f32, seed: f32) {
    let c = mix(0xf76a3a, 0xffbf59, seed);
    let r = Vec3::X * h * 0.37;
    let u = Vec3::Y * h;
    b.quad(p - r, p + r, p + u + r * 0.68, p + u - r * 0.68, c);
    let offset = Vec3::Z * 0.034;
    b.tri(
        p - r + offset,
        p + u * 0.64 + offset,
        p + r + offset,
        0xffdf7a,
    );
    b.glow(p + u * 0.36 + Vec3::Z * 0.08, 2.2 * h, 0xff8844, 0.97);
}
pub fn draw(b: &mut Batch, ui: &Ui, scene: Scene, t: f32, zh: bool, sent: Option<f32>) {
    let dawn = scene == Scene::Dawn;
    let light = if dawn { s(7.95, 10.8, t) } else { 0. };
    let warm = if scene == Scene::Pier {
        0.81 * (1. - s(4.14, 7., t))
    } else {
        light
    };
    let pull = if dawn { s(7.5, 19., t) } else { 0. };
    let float = if scene == Scene::Pier {
        s(0., 6., t)
    } else {
        0.
    };
    let (eye, at, angle) = match scene {
        Scene::Pier => (
            vec3(-1.4 + 1.9 * float, 2.05 - float * 0.96, 6.8 - 4.3 * float),
            vec3(0., 0.73, -1.9),
            44.,
        ),
        Scene::Night => (
            vec3(1.6 - t * 0.24, 0.71, -0.67 - 0.25 * t),
            vec3(-0.21, 0.84, -6.65 - 0.36 * t),
            38.,
        ),
        Scene::Snow => (
            vec3(-1.8 + 0.065 * t, 2.1 + t * 0.17, 4.9),
            vec3(-0.38, 0.81, -1.),
            45.,
        ),
        Scene::Dawn => (
            vec3(0.93 - 3.33 * pull, 0.99 + 5.8 * pull, 3.91 + 4.56 * pull),
            vec3(0.18, 0.76 + 3.15 * pull, -1.24 - pull * 10.),
            38. + 15. * pull,
        ),
    };
    b.camera(eye, at, angle);
    landscape(b, t, warm, light, pull);
    if matches!(scene, Scene::Pier | Scene::Snow) {
        pier(b, t, warm);
    }
    let z = match scene {
        Scene::Night => -6.02 - t * 0.31,
        Scene::Dawn => -0.78 - 1.2 * s(0., 8., t) - 6.6 * pull,
        _ => -1.28 - t * 0.155,
    };
    let drift = 0.193 * (t * 0.76).sin();
    let second = match scene {
        Scene::Pier => 1. - s(4.95, 5.46, t),
        Scene::Dawn => s(7.9, 8.26, t),
        _ => 0.,
    };
    let release = s(sent.unwrap_or(7.3), 8.21, t);
    let r = if dawn { 0.83 + 0.075 * release } else { 0.87 };
    boat(b, -0.71 + drift, z, r, t, 1., true);
    if scene != Scene::Night {
        boat(
            b,
            1.37 + drift * 0.2,
            z - 0.93
                - if dawn {
                    0.55 * (1. - release)
                } else {
                    2.9 * s(5.5, 11.8, t) * (1. - second)
                },
            1.11,
            t + 3.,
            second,
            false,
        );
    }
    if scene == Scene::Snow || dawn {
        for j in 0..163 {
            let pos = vec3(
                (rnd(j) - 0.5) * 18. + (t * 0.65 + j as f32).cos(),
                (rnd(j + 329) * 15. - t * (0.34 + rnd(j + 84) * 0.3)).rem_euclid(15.),
                2.81 - 13. * rnd(j + 768),
            );
            let v = rnd(j + 660) * 0.026 + 0.009;
            square(b, pos, v, v, mix(0xa2c7ef, 0xffeca2, warm));
        }
    }
    if scene == Scene::Night || dawn {
        // A loose V, with each gull independently banking and beating its wings.
        for j in 0..9 {
            let k = j as f32;
            let span = 0.43 + 0.21 * rnd(170 + j);
            let root = vec3(
                11. - t * 1.90 + 0.49 * k,
                4.71 + 0.27 * k + 0.12 * (t + k).cos(),
                -31. - 0.58 * k,
            );
            let flap = (t * 4.6 + k * 8.28).sin();
            for sign in [-1., 1.] {
                let tip = root + vec3(sign * span, span * 0.54 * flap, sign * 0.13);
                let elbow = root.lerp(tip, 0.50) + Vec3::Y * 0.17;
                let wing = root.lerp(tip, 0.54) + Vec3::Y * 0.089;
                b.tri(root, elbow, wing, 0x2b2445);
                b.tri(tip, elbow, wing, 0x2b2445);
            }
        }
    }
    if dawn {
        let onset = sent.unwrap_or(7.8).min(7.8);
        let u = s(onset, 8.16, t);
        if t >= onset && t < 8.36 {
            let p = vec3(
                -0.75 + u * 2.1,
                0.73 + 1.06 * (u * TAU * 0.5).sin(),
                z - 0.93 * u,
            );
            b.glow(p, 1.2, 0xff8833, 0.94);
            b.dot(p, 0.04, 0xffdc79);
        }
        if light > 0. {
            for j in 0..148 {
                let age = (t - 8.15 - rnd(j + 17) * 5.9).max(0.);
                if age <= 0. {
                    continue;
                }
                let p = vec3(
                    (rnd(j + 8) - 0.5) * 45. + (t * 0.42 + j as f32).cos() * 0.9,
                    age * (0.56 + 1.24 * rnd(j * 18)) + 0.12,
                    -3.3 - rnd(j + 767) * 32.,
                );
                lantern(
                    b,
                    p,
                    (0.15 + rnd(j + 35) * 0.33) * s(0., 1.2, age),
                    rnd(j + 200),
                );
            }
        }
    }
    b.flush(ui.w, ui.h);
    if dawn {
        ui.tint(0xfff6cf, (209. * s(7.84, 8.195, t) * s(9.55, 8.2, t)) as u8);
    }
    let edge = ui.top();
    ui.panel(
        ui.left(),
        edge,
        ui.right() - ui.left(),
        40. - edge,
        0.,
        0x060916,
        251,
    );
    ui.panel(
        ui.left(),
        391.,
        ui.right() - ui.left(),
        ui.bottom() - 391.,
        0.,
        0x060916,
        248,
    );
    ui.print(23., 12., 16., scene.title(zh), GOLD);
    ui.text(
        556.,
        12.,
        15.,
        if zh { "START  跳过" } else { "START   Skip" },
        0xb8bfd7,
    );
    let lines = match scene {
        Scene::Pier => [
            (
                0.25,
                "小时候，妈妈教我折了两盏河灯。",
                "Mum taught me to fold two paper lanterns.",
            ),
            (
                3.56,
                "她说，靠在一起，就不会怕黑。",
                "She said, “Side by side, we won't fear the dark.”",
            ),
            (
                7.27,
                "有一年冬天，只有我来到河边。",
                "One winter, I came to the river alone.",
            ),
        ],
        Scene::Night => [
            (
                0.25,
                "我追着那盏灯，跑了好久。",
                "I ran after that little light.",
            ),
            (
                3.55,
                "每次风起，我都忍不住回头。",
                "Every time the wind stirred, I turned around.",
            ),
            (
                6.85,
                "总觉得，是她在喊我的小名。",
                "I thought I heard her calling me.",
            ),
        ],
        Scene::Snow => [
            (
                0.25,
                "她织的围巾，已经短了一大截。",
                "Her scarf barely fits me now.",
            ),
            (
                4.14,
                "可一听见那首歌，",
                "But when I hear the tune she used to hum,",
            ),
            (
                7.71,
                "我又是那个站在桥头等她的小孩了。",
                "I'm a child again, waiting on the pier.",
            ),
        ],
        Scene::Dawn => [
            (
                0.25,
                "今天，我终于学会了她的折法。",
                "Today my hands remembered every fold.",
            ),
            (4.35, "妈，换我给你留一盏灯。", "Mum, this one's for you."),
            (
                13.36,
                "天亮了。我们一起回家吧。",
                "Look, it's morning. Let's go home together.",
            ),
        ],
    };
    if let Some((start, cn, en)) = lines.iter().rev().find(|(start, _, _)| t > *start) {
        let fade_after = lines
            .iter()
            .find(|(at, _, _)| at > start)
            .map_or(1., |(at, _, _)| s(*at, *at - 0.36, t));
        let alpha = fade_after
            * s(*start, *start + 0.46, t)
            * if dawn && t < 13.36 {
                s(8.45, 7.55, t)
            } else {
                1.
            };
        ui.fit_text(
            320.,
            411.,
            25.,
            594.,
            if zh { cn } else { en },
            mix(0x060916, MILK, alpha),
        );
    }
    if dawn && t > 3.2 && t < 7.8 {
        ui.text(
            320.,
            451.,
            16.,
            if sent.is_some_and(|at| t >= at) {
                if zh {
                    "寄出去了"
                } else {
                    "On its way"
                }
            } else if zh {
                "按 A  放河灯"
            } else {
                "A    Send your lantern"
            },
            GOLD,
        );
    }
    let dark = s(0.53, 0., t).max(s(scene.duration() - 0.82, scene.duration(), t));
    ui.tint(0x060916, (dark * 255.) as u8);
}
