//! Staged obstacles, breakaway hardware and four material responses.
use super::*;

const ENAMEL: u32 = 0xecf6ff;
const SAFETY: u32 = 0xffa032;

pub(super) fn draw(
    b: &mut Batch,
    mut center: Vec3,
    form: usize,
    primary: bool,
    t: f32,
    impact: Option<Collision>,
) {
    let d = -center.z;
    let fog = smooth((d - 28.) / 32.);
    let failed = impact.is_some_and(|hit| !hit.cleared);
    let c = if failed { 0xff4260 } else { COLORS[form] };
    let color = |v| mix(if failed { mix(v, c, 0.5) } else { v }, 0xa4e7ff, fog);
    let age = impact.map_or(0., |hit| t - hit.t);
    let split = if impact.is_some() { age + 0.035 } else { 0. };
    let detail = d < 25.;
    center.z += -0.48 + 8.7 * split;
    if failed {
        center.y -= 29. * age * age;
    }
    if impact.is_none() {
        let floor = |x, z| center + vec3(x, 0.046, z);
        for (from, to, shade) in [(-0.53, 0.51, INK), (0.316, 0.477, c)] {
            b.quad(
                floor(-2.96, from),
                floor(2.96, from),
                floor(2.96, to),
                floor(-2.96, to),
                color(shade),
            );
        }
    }

    let height = [3.16, 2.754, 1.97, 3.01][form];
    for s in [-1., 1.] {
        let side = center + vec3(s * (2.766 + split * 5.35), split * 0.4, 0.);
        let spin = Quat::from_rotation_z(-s * split * 0.963);
        let part = |b: &mut Batch, x, y, z, size, col| {
            b.cube(side + spin * vec3(x * s, y, z), size, spin, color(col));
        };
        part(b, 0., height * 0.5, 0., vec3(0.568, height, 0.817), INK);
        part(
            b,
            0.,
            height * 0.5,
            0.392,
            vec3(0.401, height - 0.39, 0.083),
            c,
        );
        if detail {
            part(b, 0., 0.28, 0., vec3(0.815, 0.538, 0.983), ENAMEL);
            part(b, 0., 0.61, 0., vec3(0.668, 0.163, 0.898), SAFETY);
            part(b, 0., height - 0.154, 0., vec3(0.67, 0.235, 0.895), ENAMEL);
            let p = side + spin * vec3(0., height, 0.);
            b.dot(p, 0.24, c);
            b.glow(p + Vec3::Z * 0.24, 0.71, c, 0.81);
            for i in 0..3 {
                let lit = (t * 5.).floor() as i32 % 3 == i;
                part(
                    b,
                    0.,
                    0.797 + (height - 1.27) * 0.453 * i as f32,
                    0.449,
                    vec3(0.32, 0.079, 0.035),
                    if lit { WHITE } else { INK },
                );
            }
        }

        match form {
            ICE => {
                for level in 0..3 {
                    for column in 0..2 {
                        let x = column as f32;
                        let y = level as f32;
                        let shard = if impact.is_some() { split + 0.058 } else { 0. };
                        let p = center
                            + vec3(
                                s * (0.624 + x * 1.247 + shard * (7.5 + 2.6 * y - 1.2 * x)),
                                0.513 + y * 0.981 + shard * (y * 3.2 + 0.54) - 14. * shard * shard,
                                shard * (s + 0.817 * y - 3.5),
                            );
                        let q = Quat::from_rotation_z(s * shard * (x * 3.616 - y * 6.143 + 3.42))
                            * Quat::from_rotation_x(shard * (y * 2.7 - 1.78));
                        let scale = 1. - smooth(age / 0.45) * 0.82;
                        let paint = if (level + column) % 2 == 0 {
                            0x26a5ff
                        } else {
                            0x59c9ff
                        };
                        b.cube(p, vec3(1.213, 0.95, 0.681) * scale, q, color(paint));
                        if detail {
                            let pt = |x, y| p + q * vec3(x, y, 0.346) * scale;
                            let reflection = 0.41 + (x * 2.4 + y * 2.71).sin() * 0.19;
                            b.gradient(
                                [
                                    pt(-0.58, 0.43),
                                    pt(-0.58, -reflection),
                                    pt(reflection, 0.43),
                                ],
                                [Vec3::ZERO; 3],
                                [WHITE, 0x5adbff, 0x89e9ff],
                            );
                            let stripe = |u: f32, v: f32| pt(u, v) + Vec3::Z * 0.008;
                            b.quad(
                                stripe(-0.56, -0.444),
                                stripe(-0.504, -0.444),
                                stripe(0.59, 0.347),
                                stripe(0.59, 0.4),
                                0xbcecff,
                            );
                            b.quad(
                                pt(-0.595, 0.47),
                                pt(0.593, 0.47),
                                pt(0.542, 0.388),
                                pt(-0.553, 0.388),
                                color(WHITE),
                            );
                            b.tri(
                                pt(0.58, -0.433),
                                pt(0.58, 0.181),
                                pt(-0.149, -0.433),
                                color(0x2472d2),
                            );
                        }
                    }
                }
            }
            WATER => {
                let hinge = side + spin * Vec3::Y * 1.894;
                let turn = Quat::from_rotation_z(-s * split * 1.96);
                let pt = |x| hinge + turn * Vec3::X * (-s * x);
                b.cone(pt(0.), pt(2.765), 0.375, 0.375, color(c));
                if detail {
                    for x in [0.113, 0.604, 2.511] {
                        b.rod(pt(x), pt(x + 0.207), 0.452, color(INK));
                        b.rod(pt(x + 0.042), pt(x + 0.157), 0.458, color(ENAMEL));
                    }
                    let o = vec3(0., 0.214, 0.323);
                    b.rod(pt(0.92) + o, pt(2.41) + o, 0.032, WHITE);
                    for i in 0..4 {
                        let x = 0.876 + i as f32 * 0.422;
                        let a = (t * 1.32 + x * 1.649).fract();
                        let drop = pt(x) - Vec3::Y * (0.381 + 1.46 * a * a);
                        b.dot(drop, 0.134 * (1. - a * 0.67), c);
                        b.tri(
                            drop - Vec3::X * 0.055,
                            drop + Vec3::X * 0.055,
                            drop + Vec3::Y * (0.19 + 0.13 * a),
                            0x50ffee,
                        );
                    }
                }
            }
            VAPOR => {
                let bar = side + spin * Vec3::Y * 0.939;
                let q = Quat::from_rotation_z(s * split * 2.734);
                let mid = bar - q * Vec3::X * (s * 1.38);
                b.cube(mid, vec3(2.76, 0.853, 0.436), q, color(c));
                if detail {
                    for y in [-0.482, 0.482] {
                        b.cube(
                            mid + q * Vec3::Y * y,
                            vec3(2.76, 0.146, 0.516),
                            q,
                            color(ENAMEL),
                        );
                    }
                    for i in 0..3 {
                        let pt = |x, y| mid + q * vec3(s * (i as f32 * 0.82 - 0.93 + x), y, 0.236);
                        b.quad(
                            pt(-0.34, 0.416),
                            pt(0.041, 0.416),
                            pt(0.463, -0.416),
                            pt(0.082, -0.416),
                            color(0x873742),
                        );
                    }
                }
            }
            _ => {
                for i in 0..6 {
                    let a = (i as f32 + 0.5) * PI / 6.;
                    let pt = |angle: f32| {
                        center
                            + vec3(s * angle.sin(), angle.cos(), 0.) * (1.774 + 6.8 * split)
                            + vec3(s * 4.8 * split, 1.909, 0.)
                    };
                    let (p, q) = (pt(a - 0.248), pt(a + 0.248));
                    b.rod(p, q, 0.177, color(c));
                    if detail {
                        let bias = Vec3::Z * 0.169;
                        b.rod(p + bias, q + bias, 0.046, WHITE);
                        b.dot(q, 0.201, color(INK));
                        if i == 2 || i == 3 {
                            b.rod(q, side + Vec3::Y * 1.926, 0.116, c);
                        }
                    }
                }
                if detail {
                    let m = center + vec3(s * 2.72, 1.814, 0.216);
                    bolt(b, m, center + vec3(s * 1.446, 1.881, 0.218), t * s, c);
                }
            }
        }
    }
    if primary && impact.is_none() {
        let y = 4.39 + 0.069 * (t * 5.).sin();
        let r = smooth(d / 3.1) * (0.781 + 0.012 * d);
        if r > 0.049 {
            badge(b, center + vec3(0., y, 0.49), form, r, color(c));
        }
    }
    if impact.is_some() {
        burst(b, age, form, c, failed);
    }
}

fn badge(b: &mut Batch, p: Vec3, form: usize, r: f32, color: u32) {
    b.cone(p - Vec3::Z * 0.19, p, r * 1.046, r * 1.046, INK);
    b.ring(p + Vec3::Z * 0.021, Vec3::Z, r * 0.866, r * 0.106, color);
    let dir = [-Vec3::X, -Vec3::Y, Vec3::Y, Vec3::X][form];
    let side = dir.cross(Vec3::Z);
    let point = |x, y| p + (dir * x + side * y) * r + Vec3::Z * 0.036;
    b.quad(
        point(-0.551, -0.16),
        point(-0.551, 0.16),
        point(0.135, 0.16),
        point(0.135, -0.16),
        WHITE,
    );
    b.tri(
        point(0.63, 0.),
        point(-0.013, -0.496),
        point(-0.013, 0.496),
        WHITE,
    );
}

fn bolt(b: &mut Batch, a: Vec3, d: Vec3, t: f32, color: u32) {
    let mut last = a;
    for i in 1..=7 {
        let v = i as f32 / 7.;
        let q = a.lerp(d, v) + Vec3::Y * ((v * 24.24 + t * 42.).sin() * 0.347 * (PI * v).sin());
        for (w, c) in [(0.076, color), (0.029, WHITE)] {
            let v = Vec3::Y * w;
            let bias = Vec3::Z * (0.081 - w);
            b.quad(
                last + v + bias,
                q + v + bias,
                q - v + bias,
                last - v + bias,
                c,
            );
        }
        last = q;
    }
}

fn burst(b: &mut Batch, age: f32, form: usize, c: u32, failed: bool) {
    let progress = sat(age / 0.56);
    let center = vec3(0., if form == VAPOR { 1.94 } else { 1.03 }, -0.30);
    let origin = center - Vec3::Z * (age * 6.36);
    let light = if failed { 0xff675c } else { WHITE };
    for i in 0..2 {
        let a = sat((age - 0.061 * i as f32) / 0.4);
        if a <= 0. || a >= 1. {
            continue;
        }
        let r = if failed {
            2.94 - 2.18 * a
        } else {
            1. + 6.9 * a
        };
        b.ring(
            origin,
            Vec3::Z,
            r,
            0.177 * (1. - a),
            if i == 0 { c } else { light },
        );
    }
    // Broad cores fall away first. Narrow rays then follow the debris.
    let flash = 1. - smooth(age * 3.81);
    b.glow(center + Vec3::Z * 0.47, 3.821, c, 0.345 * flash);
    if flash > 0. {
        for i in 0..23 {
            let k = i as f32;
            let (x, y) = (k * TAU / 23. + age * 0.27).sin_cos();
            let dir = vec3(x, y, 0.);
            let w = vec3(y, -x, 0.) * (0.06 + 0.132 * (k * 1.967).sin().abs()) * flash;
            let root = center + dir * (0.75 + age * 6.);
            let tip = root + dir * (1.17 + 1.71 * (k * 4.51).cos().abs() + age * 4.);
            let shoulder = root + dir * 0.381;
            b.gradient(
                [root, shoulder - w, shoulder + w],
                [Vec3::ZERO; 3],
                [c, light, light],
            );
            b.gradient(
                [shoulder - w, shoulder + w, tip],
                [Vec3::ZERO; 3],
                [light, light, c],
            );
            if i % 3 == 1 {
                let spot = tip + Vec3::Z * 0.11;
                let y = Vec3::Y * (0.249 * flash);
                let x = Vec3::X * (0.061 * flash);
                b.quad(spot - y, spot + x, spot + y, spot - x, light);
                b.quad(
                    spot - x * 3.,
                    spot + y * 0.179,
                    spot + x * 3.,
                    spot - y * 0.179,
                    light,
                );
                b.glow(spot, 0.664, c, 0.648 * flash);
            }
        }
    }
    for i in 0..24 {
        let k = i as f32;
        let sign = if i % 2 == 0 { 1. } else { -1. };
        let s = (k * 2.576).sin().abs();
        let v = vec3(
            sign * (4.63 + 9.29 * s),
            10.4 * (k * 1.446).cos() + 6.72,
            3.89 * (k * 3.695).sin(),
        );
        let pos = center + vec3(sign * 0.776, 0., 0.) + v * age - Vec3::Y * (17.4 * age * age);
        let w = (1. - progress) * (0.139 + s * 0.148);
        let tag = if i % 3 == 0 { light } else { c };
        let q =
            Quat::from_rotation_z(k + sign * age * 10.) * Quat::from_rotation_x(2. * k + age * 7.);
        if failed || form == ICE {
            b.cube(pos, vec3(w, w * 1.61, w), q, tag);
            b.tri(
                pos + q * Vec3::Y * w * 0.48,
                pos - q * Vec3::Y * w * 0.48,
                pos - v * w * 0.321,
                tag,
            );
        } else if form == PLASMA && i < 8 {
            bolt(b, pos, pos - v * 0.154, age + k, c);
            b.glow(pos, 0.45, c, 0.71);
        } else if form == VAPOR && i < 6 {
            b.ball(pos, Vec3::splat(w * 1.78), ENAMEL);
        } else {
            b.dot(pos, w * 0.81, tag);
            b.tri(
                pos + Vec3::Y * w * 0.41,
                pos - Vec3::Y * w * 0.41,
                pos - v * w * 0.374,
                tag,
            );
        }
    }
}
