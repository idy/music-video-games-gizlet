//! The geometry of each obstacle tells the player how to clear it.
//! Only the ice wall breaks. The other three gates stay in one piece.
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
    let cleared = impact.is_some_and(|hit| hit.cleared);
    let detail = d < 25.;
    center.z -= 0.48;
    // Keep the road clear during the recovery pose. The overhead rail
    // retracts up its pistons, while the low hurdle passes under the lens.
    let mut rise = 0.;
    let mut span = 2.766;
    if failed {
        if age >= 0.40 {
            return;
        }
        center.y -= 27.0 * age * age;
    } else if cleared {
        match form {
            WATER => {
                spray(b, age);
                if age >= 0.36 {
                    return;
                }
                center.z += 4.48 * smooth(age / 0.36);
                rise = 55.0 * age * age;
                // Once above the rider, the telescopic supports clear
                // the sides before they can crowd the near camera.
                span += 3.1 * smooth((age - 0.17) / 0.18);
            }
            VAPOR => {
                updraft(b, age);
                if age >= 0.36 {
                    return;
                }
                center.z += 4.38 * smooth(age / 0.36);
                center.y -= 2.3 * smooth((age - 0.145) / 0.20);
            }
            PLASMA => {
                discharge(b, age);
                // The energized hoop overtakes its mounting pylons.
                if age >= 0.29 {
                    return;
                }
                center.z += 3.9 * smooth(age / 0.29);
                center.y -= 3.6 * smooth(age / 0.29);
            }
            _ => {
                fracture(b, age);
                if age >= 0.37 {
                    return;
                }
                center.z += 4.35 * smooth(age / 0.37);
                center.y -= 3.5 * smooth(age / 0.37);
            }
        }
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

    let height = [3.16, 2.754, 1.97, 3.01][form] + rise;
    for s in [-1., 1.] {
        let side = center + Vec3::X * (s * span);
        let part = |b: &mut Batch, x, y, z, size, col| {
            b.cube(side + vec3(x * s, y, z), size, Quat::IDENTITY, color(col));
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
            let p = side + Vec3::Y * height;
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
            ICE if !cleared => {
                for level in 0..3 {
                    for column in 0..2 {
                        let x = column as f32;
                        let y = level as f32;
                        let p = center + vec3(s * (0.624 + x * 1.247), 0.513 + y * 0.981, 0.);
                        let paint = if (level + column) % 2 == 0 {
                            0x26a5ff
                        } else {
                            0x59c9ff
                        };
                        b.cube(p, vec3(1.213, 0.95, 0.681), Quat::IDENTITY, color(paint));
                        if detail {
                            let pt = |x, y| p + vec3(x, y, 0.346);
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
                let pipe = center + Vec3::Y * (1.864 + rise);
                // One continuous cylinder, with couplings only at the sides.
                if s < 0. {
                    let span = Vec3::X * span;
                    b.cone(pipe - span, pipe + span, 0.348, 0.348, color(c));
                    if detail {
                        let glint = pipe + vec3(0., 0.198, 0.286);
                        b.rod(glint - span, glint + span, 0.031, color(0xc8ffed));
                    }
                }
                if detail {
                    let at = |x| pipe + Vec3::X * (s * x);
                    for x in [span - 0.781, span - 0.355] {
                        b.rod(at(x), at(x + 0.202), 0.421, color(INK));
                        b.rod(at(x + 0.038), at(x + 0.164), 0.427, color(ENAMEL));
                    }
                    if impact.is_none() {
                        for x in [1.16, 1.78] {
                            let u = (t * 1.62 + x * 1.323 + s * 0.088).fract();
                            let p = at(x) - Vec3::Y * (0.37 + 1.47 * u * u);
                            b.dot(p, 0.089 * (1.0 - 0.51 * u), c);
                            b.tri(
                                p - Vec3::X * 0.063,
                                p + Vec3::X * 0.063,
                                p + Vec3::Y * 0.164,
                                0x69ffed,
                            );
                        }
                    }
                }
            }
            VAPOR => {
                let bar = center + Vec3::Y * 0.899;
                if s < 0. {
                    b.cube(bar, vec3(5.53, 0.829, 0.436), Quat::IDENTITY, color(c));
                    if detail {
                        for y in [-0.464, 0.464] {
                            b.cube(
                                bar + Vec3::Y * y,
                                vec3(5.53, 0.129, 0.516),
                                Quat::IDENTITY,
                                color(ENAMEL),
                            );
                        }
                    }
                }
                if detail {
                    for i in 0..3 {
                        let p = |x, y| bar + vec3(s * (i as f32 * 0.854 + 0.19 + x), y, 0.229);
                        b.quad(
                            p(-0.18, 0.394),
                            p(0.124, 0.394),
                            p(0.591, -0.394),
                            p(0.287, -0.394),
                            color(0x92423c),
                        );
                    }
                }
            }
            PLASMA if !cleared => {
                let p = center + Vec3::Y * 1.844;
                if s < 0. {
                    hoop(b, p, 1.745, 0.144, color(c), detail);
                }
                let mount = side + Vec3::Y * 1.844;
                let end = p + Vec3::X * (s * 1.765);
                b.rod(mount, end, 0.103, color(INK));
                if detail {
                    let z = Vec3::Z * 0.21;
                    bolt(b, mount + z, end + z, t * s, 0.118, c);
                    b.glow(end + z, 0.68, c, 0.48);
                }
            }
            _ => {}
        }
    }
    if primary && impact.is_none() {
        let y = 4.39 + 0.069 * (t * 5.).sin();
        let r = smooth(d / 3.1) * (0.781 + 0.012 * d);
        if r > 0.049 {
            badge(b, center + vec3(0., y, 0.49), form, r, color(c));
        }
    }
    if failed {
        // A failed gate drops away unbroken. The red brackets recoil
        // inwards, well outside the character's silhouette.
        let k = 1. - smooth(age / 0.35);
        for s in [-1.0_f32, 1.] {
            let edge = vec3(s * (1.12 + 0.68 * k), 0.93, -0.45);
            let v = Vec3::Y * (0.53 * k);
            let x = Vec3::X * (s * 0.29 * k);
            b.tri(edge - x, edge + v, edge - v, c);
            b.glow(edge, 0.92, c, 0.51 * k);
        }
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

// The ring has a dark outer casing and an inset strip of ionized gas.
// Its centre stays hollow through both the approach and the discharge.
fn hoop(b: &mut Batch, p: Vec3, r: f32, w: f32, c: u32, detail: bool) {
    b.ring(p, Vec3::Z, r, w * 1.54, INK);
    b.ring(p + Vec3::Z * 0.028, Vec3::Z, r, w, c);
    if detail {
        b.ring(
            p + Vec3::Z * 0.039,
            Vec3::Z,
            r - 0.15 * w,
            w * 0.21,
            0xffd3f5,
        );
        for i in 0..8 {
            let (x, y) = (PI * (i as f32 + 0.5) / 4.).sin_cos();
            let at = p + vec3(x * r, y * r, 0.046);
            b.dot(at, w * 0.73, INK);
            b.dot(at + Vec3::Z * w * 0.57, w * 0.396, c);
        }
    }
}

fn bolt(b: &mut Batch, a: Vec3, d: Vec3, t: f32, width: f32, c: u32) {
    let normal = (d - a).cross(Vec3::Z).normalize_or_zero();
    let mut last = a;
    for i in 1..=6 {
        let u = i as f32 / 6.;
        let q = a.lerp(d, u) + normal * ((u * 24.24 + t * 39.).sin() * width * (PI * u).sin());
        for (weight, hue, bias) in [(0.264, c, 0.), (0.088, 0xffdefd, 0.014)] {
            let across = normal * width * weight;
            let z = Vec3::Z * bias;
            b.quad(
                last + across + z,
                q + across + z,
                q - across + z,
                last - across + z,
                hue,
            );
        }
        last = q;
    }
}

fn discharge(b: &mut Batch, age: f32) {
    let p = vec3(0., 1.844, -0.48 + 4.1 * age);
    let energy = 1. - smooth(age / 0.48);
    let r = 1.745 + age * 7.9;
    let c = COLORS[PLASMA];
    if energy <= 0.01 {
        return;
    }
    hoop(
        b,
        p,
        r,
        0.144 * energy,
        mix(c, 0xffbef4, energy * 0.52),
        false,
    );
    b.ring(
        p - Vec3::Z * 0.24,
        Vec3::Z,
        r + 0.19 + age * 1.54,
        0.042 * energy,
        0xba72ff,
    );
    // Two opposing fans of current sweep out of the ring. Avoid the HUD
    // above it and the pilot passing through the clear centre.
    for s in [-1.0_f32, 1.] {
        for i in -2..=2 {
            let k = i as f32;
            let (y, x) = (k * 0.462 + age * 0.47 * s).sin_cos();
            let normal = vec3(s * x, y, 0.);
            let foot = vec3(0., 1.67, -0.22) + normal * (1.46 + age * 4.37);
            let tip = foot + normal * (1.30 + energy * (0.51 + 0.27 * k.cos())) + Vec3::Z * 0.391;
            if tip.y < 0. {
                continue;
            }
            let tint = if i % 2 == 0 { c } else { 0xc88cff };
            bolt(b, foot, tip, age + k * 0.21, 0.312 * energy, tint);
            b.glow(foot, 0.67, tint, 0.68 * energy);
        }
    }
}

fn spray(b: &mut Batch, age: f32) {
    let fade = 1. - smooth(age / 0.51);
    if fade <= 0.01 {
        return;
    }
    let water = COLORS[WATER];
    for s in [-1.0_f32, 1.] {
        // The two curved wakes rise at the edges and trail along the deck.
        let edge = |u: f32| {
            let x = s * (0.862 + u * (0.83 + age * 3.47));
            let z = -0.28 + u * (1.44 + age * 1.72);
            let mid = vec3(x, 0.043 + 0.062 * u, z);
            let height = (PI * u).sin() * fade * (0.28 + u * 0.41);
            let lip = mid + vec3(s * height * 0.53, height, 0.);
            (mid, lip)
        };
        let mut prev = edge(0.);
        for i in 1..=10 {
            let next = edge(i as f32 / 10.);
            let foam = mix(water, 0xc9fff5, i as f32 / 12.);
            b.gradient(
                [prev.0, prev.1, next.1],
                [Vec3::ZERO; 3],
                [0x208de0, foam, foam],
            );
            b.gradient(
                [prev.0, next.1, next.0],
                [Vec3::ZERO; 3],
                [0x208de0, foam, 0x2595c8],
            );
            let crest = Vec3::Y * 0.039 * fade;
            b.quad(prev.1, next.1, next.1 + crest, prev.1 + crest, 0xb8fff3);
            prev = next;
        }
        for i in 0..7 {
            let k = i as f32;
            let u = age + 0.043;
            let v = vec3(
                s * (1.68 + 0.62 * k),
                2.44 + (k * 3.37 + s).cos() * 1.52,
                1.3 + 0.27 * k,
            );
            let pos = vec3(s * (0.74 + 0.091 * k), 0.088, 0.34) + u * v - Vec3::Y * (6.13 * u * u);
            if pos.y < 0.02 {
                continue;
            }
            let r = fade * (0.063 + 0.02 * (k + age).sin());
            b.dot(pos, r, 0x83fff2);
            b.tri(
                pos - Vec3::Y * r,
                pos + Vec3::Y * r,
                pos - v * (r * 0.78),
                water,
            );
        }
    }
}

fn updraft(b: &mut Batch, age: f32) {
    let fade = 1. - smooth(age / 0.51);
    if fade <= 0.01 {
        return;
    }
    let amber = COLORS[VAPOR];
    for s in [-1.0_f32, 1.] {
        // Corkscrews of steam climb beside the jumper. Their expanding
        // radius leaves the silhouette and the next overhead sign visible.
        for i in 0..2 {
            let phase = s * 1.37 + i as f32 * PI;
            let edge = |u: f32| {
                let theta = phase + 5.4 * u - 5.6 * age;
                let x = s * (1.19 + 0.74 * u + 0.36 * theta.sin() + age * 1.22);
                let height = 0.099 + age * 4.4 + u * (2.23 + 0.42 * i as f32);
                let p = vec3(x, height, 0.092 + 0.26 * theta.cos());
                let width = Vec3::X * (0.091 * fade * (PI * u).sin());
                (p - width, p + width)
            };
            let mut a = edge(0.);
            for k in 1..=12 {
                let u = k as f32 / 12.;
                let end = edge(u);
                b.quad(a.0, a.1, end.1, end.0, mix(amber, 0xffedbb, u));
                a = end;
            }
        }
        for i in 0..3 {
            let u = i as f32;
            let p = vec3(
                s * (1.04 + 0.38 * u + age * 2.66),
                0.249 + age * (3.4 + u * 1.3),
                0.13,
            );
            let size = fade * (0.34 - 0.034 * u);
            if size > 0.02 {
                b.ball(p, vec3(size, size * 0.74, size), 0xffe9be);
                b.glow(p, 0.75, amber, 0.27 * fade);
            }
        }
    }
}

fn fracture(b: &mut Batch, age: f32) {
    // A central crack ejects both halves away from the runner. The big
    // pieces tumble first, the thin splinters follow separate ballistic arcs.
    for s in [-1.0_f32, 1.] {
        for i in 0..6 {
            let y = (i / 2) as f32;
            let x = (i % 2) as f32;
            let v = vec3(
                s * (4.35 + y * 1.02 + 0.91 * x),
                0.88 + 2.87 * y,
                1.54 - x + 0.328 * y,
            );
            let pos = vec3(s * (1.23 + 1.08 * x), 0.577 + 0.95 * y, -0.38) + age * v
                - Vec3::Y * (13.1 * age * age);
            let q = Quat::from_rotation_z(s * (0.23 + age * (3.82 - 2.76 * y + 2.11 * x)))
                * Quat::from_rotation_x(age * (2.7 * y - 2.81))
                * Quat::from_rotation_y(s * (0.14 + age * (0.93 + 1.62 * x)));
            let size = 0.83 * (1. - smooth(age / 0.55));
            if pos.y < -0.65 || size < 0.024 {
                continue;
            }
            let at = |u, v, z| pos + q * vec3(u * s, v, z) * size;
            let rim = [
                at(-0.52, 0.39, -0.04),
                at(0.57, 0.22 + 0.12 * y, 0.066),
                at(0.34, -0.42, 0.0),
                at(-0.53 + 0.49 * x, -0.38 - 0.16 * y, -0.09),
            ];
            let ridge = at(-0.19 + 0.23 * x, 0.08, 0.355);
            let back = at(0.083, -0.097, -0.315);
            for j in 0..4 {
                let a = rim[j];
                let btm = rim[(j + 1) % 4];
                let tint = [0xcaf6ff, 0x358af7, 0x1663ca, 0x51cfff][j];
                b.gradient(
                    [a, btm, ridge],
                    [Vec3::ZERO; 3],
                    [tint, mix(tint, 0x2a90ff, 0.47), mix(tint, 0xd7ffff, 0.51)],
                );
                b.tri(a, btm, back, 0x2373c8);
            }
            b.glow(ridge, 0.65 * size, 0x87e5ff, 0.26);
        }
        if age > 0.41 {
            continue;
        }
        for i in 0..7 {
            let k = i as f32;
            let u = age + 0.036;
            let dir = vec3(
                s * (3.74 + 0.67 * k),
                2.42 + 6.6 * (k * 5.4).sin(),
                1.66 * (k * 2.65).cos(),
            );
            let p = vec3(0.92 * s, 1.32, -0.14) + u * dir - Vec3::Y * (10.63 * u * u);
            if p.y < 0.04 {
                continue;
            }
            let r = (1. - smooth(age / 0.41)) * (0.086 + 0.051 * (k * 1.8).cos());
            let a = Vec3::Y * r;
            let d = Vec3::Z * r + Vec3::X * (s * r * 0.75);
            b.tri(p + a, p + d, p - dir * r * 0.36, 0xccf9ff);
            b.tri(p + d, p - a, p - dir * r * 0.36, 0x56d1ff);
        }
    }
}
