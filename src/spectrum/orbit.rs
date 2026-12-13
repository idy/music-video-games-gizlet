//! The open sky beyond the pressure hull. The moon, upper atmosphere,
//! sun and near weather are separate depth layers with different drift.
use super::*;

fn sky(x: f32, y: f32, distance: f32) -> Vec3 {
    let k = distance / 376.;
    vec3(k * x, k * y - 0.38, -distance)
}

fn wash(b: &mut Batch, p: [Vec3; 4], c: [u32; 4]) {
    b.gradient([p[0], p[1], p[2]], [Vec3::ZERO; 3], [c[0], c[1], c[2]]);
    b.gradient([p[0], p[2], p[3]], [Vec3::ZERO; 3], [c[0], c[2], c[3]]);
}

// A stable distribution in the sky, independent of the simulation rate.
fn scatter(x: u32) -> f32 {
    let mut n = x.wrapping_mul(0x92d68ca3).wrapping_add(0xd71352fc);
    n ^= n >> 16;
    n = n.wrapping_mul(0x7feb352d);
    n ^= n >> 15;
    (n & 0xffff) as f32 * (1. / 65535.)
}

fn stars(b: &mut Batch, t: f32, amount: f32, dawn: f32) {
    // A winding, diffuse band of starlight above and behind the moon.
    for i in 0..20 {
        let x = -464. + i as f32 * 48.;
        let y = 66. + x * 0.21 + (x * 0.009).cos() * 34.;
        let col = if i % 3 == 1 { 0x7047eb } else { 0x2d62e9 };
        b.glow(
            sky(x, y, 205.),
            88.,
            col,
            0.092 * amount * (1. - dawn * 0.75),
        );
    }
    for i in 0..510 {
        let x = (scatter(i * 4) - 0.5) * 1030. + (t - 140.) * 0.90;
        let y = if i < 340 {
            (scatter(i * 4 + 1) - 0.5) * 558.
        } else {
            66. + x * 0.21 + (x * 0.009).cos() * 34. + (scatter(i * 4 + 1) - 0.5) * 80.
        };
        // Low stars disappear into the dawn, leaving the rim clear.
        let fade = 1.0 - dawn * smooth((148. - y) / 75.);
        if fade < 0.08 {
            continue;
        }
        let size = fade * (0.17 + 0.68 * scatter(i * 4 + 2).powi(4));
        let brightness =
            (0.42 + 0.34 * scatter(i * 4 + 3) + 0.22 * (t * 1.27 + i as f32).sin()) * amount;
        let tint = if i % 6 == 0 { 0xffdebb } else { 0xbcddff };
        let tint = mix(0x1d1b55, tint, brightness.max(0.66 * dawn));
        let p = sky(x, y, 190.);
        let dx = Vec3::X * size * 0.63;
        let dy = Vec3::Y * size * 0.63;
        b.quad(p - dx - dy, p - dx + dy, p + dx + dy, p + dx - dy, tint);
        if i % 17 == 0 {
            b.glow(p, 6.2, tint, brightness * 0.84 * fade);
            let d = 2.0 + 1.5 * brightness;
            b.quad(p - dx * d, p + dy * 0.42, p + dx * d, p - dy * 0.42, tint);
            b.quad(p - dy * d, p + dx * 0.42, p + dy * d, p - dx * 0.42, tint);
        }
    }
}

fn moon(b: &mut Batch, t: f32, visible: f32, ending: f32) {
    let r = (61. - 22. * ending) * visible;
    let x = -166. + 0.80 * (t - 138.0);
    let y = 101. - 26. * (t * 0.22).cos();
    let p = sky(x, y, 167.);
    let orbit = |angle: f32, radius: f32, d: f32| {
        let (s, c) = angle.sin_cos();
        let v = vec2(c - 0.084 * s, 0.26 * s + 0.324 * c) * (radius * r);
        sky(x + v.x, y + v.y, d)
    };
    b.glow(p - Vec3::Z * 10., r * 1.32, 0x595fff, 0.35 * visible);
    // The near half of each fine tilted ring crosses in front of the disc.
    for j in 0..64 {
        let a = TAU * j as f32 / 64.;
        let e = TAU * (j + 1) as f32 / 64.;
        let z = if j < 32 { 173. } else { 163. };
        for (index, (rad, w)) in [(1.31, 0.019), (1.50, 0.097), (1.72, 0.018)]
            .into_iter()
            .enumerate()
        {
            let c = if index == 1 { 0x716ab9 } else { 0xcca9da };
            let col = mix(0x273777, c, (0.58 + 0.41 * a.cos()) * visible);
            b.quad(
                orbit(a, rad, z),
                orbit(e, rad, z),
                orbit(e, rad + w, z),
                orbit(a, rad + w, z),
                col,
            );
        }
    }
    let point = |i: usize, rho: f32| {
        let (s, c) = (TAU * i as f32 / 48.).sin_cos();
        let lit = (0.80 * c - 0.60 * s).max(0.0);
        let night = mix(
            0x242158,
            0x483b95,
            rho * 0.58 + 0.14 * ((s - 0.31 * c) * rho * 10.).sin(),
        );
        let dusk = mix(0x4e83fa, 0xffaea2, ending);
        let day = mix(night, dusk, lit * lit * rho.powi(4));
        let color = mix(day, 0xffecd9, (rho * lit).powi(18));
        (sky(x + c * r * rho, y + s * r * rho, 167.), color)
    };
    // Adjacent bands share the same sampled vertices and lighting.
    let radii = [0.0, 0.21, 0.38, 0.56, 0.77, 0.89, 0.96, 1.0];
    let disc = (0..=48).flat_map(|i| {
        radii.into_iter().map(move |rho| {
            let (p, c) = point(i, rho);
            (p, Vec3::ZERO, c)
        })
    });
    b.grid(radii.len(), 49, disc);
    let satellite = sky(x + r * 1.82, y + r * 0.96, 162.);
    b.ball(satellite, Vec3::splat(r * 0.053), 0xc4beff);
}

fn horizon(b: &mut Batch, t: f32, rise: f32, dawn: f32) {
    // Earth's limb climbs into view as the last circular arch slips away.
    let limb = |x: f32| 29.0 - 344.0 * (1.0 - rise) - 0.00070 * x * x - 0.072 * x;
    let x_sun = 29.0 + 29.0 * dawn;
    let y_sun = limb(x_sun) - 28. + dawn * 49.;
    let sun = sky(x_sun, y_sun, 137.);
    let halo = sun - Vec3::Z * 6.;
    b.glow(halo, 100., 0xff472f, 0.30);
    b.glow(halo, 50., 0xff922e, 0.34);
    b.glow(halo, 24., 0xffdc76, 0.43);
    b.ring(sun, Vec3::Z, 6.3, 12.60, 0xfff8ce);
    // A graduated rim, then violet cloud banks on the night side. The
    // transition is curved across the full viewport rather than a flat sky.
    let levels = [
        (2.24, 0x6c9afb, 0xffde91),
        (1.3, 0x86c5ff, 0xffdd96),
        (0.0, 0xb9e9ff, 0xffedb9),
        (-1.7, 0x9bdcff, 0xffd295),
        (-5.3, 0x427efa, 0xff8460),
        (-11.0, 0x254fbb, 0xd34d74),
        (-24.0, 0x243686, 0x853472),
        (-45.0, 0x1b2568, 0x4b2766),
        (-84.0, 0x101d49, 0x221c51),
        (-163.0, 0x091239, 0x131540),
        (-325.0, 0x070d24, 0x090d24),
    ];
    let edge = |x: f32, (y, night, day): (f32, u32, u32)| {
        let warmth = (1.0 - ((x - x_sun).abs() / 320.).min(1.)).powi(2) * (0.4 + 0.6 * dawn);
        (sky(x, limb(x) + y, 106.), mix(night, day, warmth))
    };
    let atmosphere = levels.into_iter().flat_map(|level| {
        (0..=48).map(move |j| {
            let (p, c) = edge(-720. + j as f32 * 30., level);
            (p, Vec3::ZERO, c)
        })
    });
    b.grid(49, levels.len(), atmosphere);
    for j in 0..48 {
        let x = -720. + j as f32 * 30.;
        if x.abs() < 510. {
            let warmth = (1. - (x - x_sun).abs() / 300.).max(0.);
            let col = mix(0x177aff, 0xff6032, warmth);
            b.glow(sky(x, limb(x), 100.), 24., col, 0.094);
        }
    }
    // Narrow broken ribbons of high cloud pick up just a little of the
    // dawn. Vary their scale and drift with distance below the limb.
    for j in 0..44 {
        let u = scatter(j * 31 + 2);
        let x = (scatter(j * 27) - 0.5) * 850. + (t - 150.) * (1.2 + 4. * u);
        let depth = 14.0 + u * u * 190. + (t - 149.) * (1. + 9. * u);
        let width = (40. + 72. * scatter(j * 23)) * (0.41 + u);
        let sample = |k: u32| {
            let v = k as f32 / 9.;
            let dx = width * (v - 0.5);
            let yy = -depth - 0.12 * dx + (v * 5. + j as f32).sin() * 4. * u;
            let thickness = (PI * v).sin() * (1.3 + 9. * u) * (0.55 + 0.95 * scatter(j * 21 + k));
            let x = x + dx;
            let y = limb(x) + yy;
            let lower = levels
                .partition_point(|l| l.0 > yy)
                .clamp(1, levels.len() - 1);
            let a = levels[lower - 1];
            let d = levels[lower];
            let c = mix(edge(x, a).1, edge(x, d).1, (yy - a.0) / (d.0 - a.0));
            let gold = mix(
                0x4868b2,
                0xff8793,
                (1. - (x_sun - x).abs() / 290.).max(0.) * dawn,
            );
            let light = mix(
                c,
                gold,
                (PI * v).sin() * (0.13 + 0.25 * scatter(j * 12 + k)) * (1. - u * 0.62),
            );
            (
                sky(x, y + thickness, 102.),
                sky(x, y - thickness, 102.),
                c,
                light,
            )
        };
        let mut a = sample(0);
        for k in 1..=9 {
            let d = sample(k);
            wash(b, [a.0, d.0, d.1, a.1], [a.3, d.3, d.2, a.2]);
            a = d;
        }
    }
    // The colored arches return as a curtain of light on the night side.
    // Match both ends of each strip to the atmospheric gradient underneath.
    let surface = |x: f32, depth: f32| {
        let k = levels
            .partition_point(|row| row.0 > -depth)
            .clamp(1, levels.len() - 1);
        let (p, q) = (levels[k - 1], levels[k]);
        mix(edge(x, p).1, edge(x, q).1, (-depth - p.0) / (q.0 - p.0))
    };
    for side in [-1.0, 1.0] {
        let curtain = (0..=62).flat_map(|i| {
            let u = i as f32 / 62.;
            let alpha = (u * PI).sin().max(0.) * rise;
            let x = side * (65. + 310. * u);
            let f = TAU * u * 2.6 + t * 0.66 * side;
            let fold = f.sin() * 6. + (f * 1.63).sin() * 5.;
            let depth = 49. + u * 32. + fold;
            let h = alpha * (11. + 6. * (t + 31. * u).cos() + 18. * scatter(i + 31));
            let col = mix(0x24f1e6, 0xb177ff, (u * 5.0 + t * 0.7).sin() * 0.5 + 0.5);
            [
                (depth - h, 0.),
                (depth - h * 0.29, 0.16),
                (depth, 0.42),
                (depth + 2., 0.19),
                (depth + 10., 0.),
            ]
            .map(|(level, amount)| {
                let c = surface(x, level);
                (
                    sky(x, limb(x) - level, 100.),
                    Vec3::ZERO,
                    mix(c, col, alpha * amount),
                )
            })
        });
        b.grid(5, 63, curtain);
    }
    // Bright points below the thin atmosphere drift outwards under the ship.
    // Clustering them along arcs gives the dark side a sense of scale.
    for j in 0..34 {
        let u = (t - 147.) * 0.031;
        let x = (scatter(j * 7) - 0.5) * 850.;
        let base = 0.045 + (scatter(j * 7 + 1) * 0.75 + u).fract();
        let scale = base * base;
        let width = 61. * base;
        for k in 0..20 {
            let r = j * 100 + k;
            let du = scatter(r + 17) - 0.50;
            let x = x + width * du;
            let drop = scale * 328.
                + 11.
                + width * (0.22 * (du * 6.).sin() + (scatter(r + 87) - 0.50) * 0.25);
            if drop > 312. {
                continue;
            }
            let p = sky(x, limb(x) - drop, 97.);
            let strength = 0.48 + 0.51 * scatter(r + 214);
            let col = mix(0x361f63, 0xffc378, strength);
            let size = (0.069 + scale * 0.20) * strength;
            let w = Vec3::X * size;
            let h = Vec3::Y * size;
            b.quad(p - w - h, p - w + h, p + w + h, p + w - h, col);
            if k % 6 == 0 {
                b.glow(p, 0.72 + scale * 1.6, 0xff7b44, 0.48 * strength);
            }
        }
    }
    // Crossing the terminator: a warm halo grows over the cockpit.
    let centre = sky(x_sun, limb(x_sun) + 3., 90.);
    b.glow(centre, 46., 0xff4626, 0.29 * dawn);
    b.glow(centre, 20., 0xff9336, 0.30 * dawn);
    b.glow(centre, 8.4, 0xffef76, 0.33 * dawn);
}

pub fn draw(b: &mut Batch, cue: f32, night: f32, ending: f32) {
    let amount = night.max(ending);
    if amount < 0.001 {
        return;
    }
    let rise = smooth((cue - 146.45) / 2.95);
    let dawn = smooth((cue - 148.36) / 3.57);
    let bands = [
        (470., 0x030317, 0x080625),
        (196., 0x070820, 0x171040),
        (138., 0x101336, 0x392069),
        (91., 0x151841, 0x903f7d),
        (58., 0x161940, 0xea5f75),
        (26., 0x121636, 0xffb257),
        (-48., 0x10102e, 0xf69044),
        (-430., 0x050819, 0x0b123b),
    ];
    for pair in bands.windows(2) {
        let color = |(h, night, day): (f32, u32, u32)| {
            let bg = mix(0x130934, 0x2363b5, 0.47 - h / 480.);
            mix(bg, mix(night, day, dawn), amount)
        };
        let a = pair[0].0;
        let d = pair[1].0;
        let c = color(pair[0]);
        let e = color(pair[1]);
        wash(
            b,
            [
                sky(-900., a, 248.),
                sky(900., a, 248.),
                sky(900., d, 248.),
                sky(-900., d, 248.),
            ],
            [c, c, e, e],
        );
    }
    // A matched pair of meteor trails passes over the sun as the wings open.
    if ending > 0.1 {
        for j in 0..2 {
            let u = ((cue - 148.0 - j as f32 * 0.42) / 8.0).clamp(0., 1.);
            let a = (PI * u).sin().max(0.);
            let x = 332. - u * 290.;
            let y = 199. - u * 86. + 17. * j as f32;
            let p = sky(x, y, 156.);
            let tip = sky(x + 65. * a, y + 19.2 * a, 156.);
            let dy = Vec3::Y * 0.43 * a;
            let light = if j == 0 { 0xffde95 } else { 0x8deaff };
            b.gradient(
                [p - dy, p + dy, tip],
                [Vec3::ZERO; 3],
                [WHITE, light, 0x261950],
            );
            b.glow(p, 8.5 * a, light, 0.72 * a);
        }
    }
    stars(b, cue, amount, dawn);
    moon(b, cue, amount, ending);
    if rise > 0.01 {
        horizon(b, cue, rise, dawn);
    }
}

/// The last pickup catches up and holds station just beyond the starboard
/// wing. A pair of thin, oscillating wakes catches the sunlight behind it.
pub fn companion(b: &mut Batch, time: f32, ship: Vec3) {
    let elapsed = time - LAST_PICKUP;
    if elapsed <= 0.0 {
        return;
    }
    let u = smooth(elapsed / 2.68);
    let orbit = |age: f32| {
        let f = (elapsed - age).max(0.);
        let approach = smooth(f / 2.68);
        let swing = (f * 1.8).sin();
        let reach = 0.36 + 2.86 * approach + 1.80 * (approach * PI).sin();
        let height = 1.82 - 1.04 * approach + 0.24 * swing;
        ship + vec3(
            reach + 0.12 * swing,
            height,
            -9.0 * (1. - approach) + age * 4.1 - 0.16,
        )
    };
    let star = orbit(0.);
    let k = 0.64 + 0.43 * u;
    let flare = 0.83 + 0.17 * (elapsed * 5.1).sin();
    for sign in [-1., 1.] {
        let sample = |v: f32| {
            let a = elapsed * 5.9 - 8.4 * v;
            let offset = vec3(0.03, 0.082 * a.sin(), 0.043 * a.cos()) * (sign * k * v.sqrt());
            let centre = orbit(0.32 * v) + offset;
            let half = vec3(0.016, 0.021, 0.0) * k * (1. - v);
            (centre - half, centre + half, mix(0xffef9b, 0xf0693b, v))
        };
        let mut a = sample(0.);
        for i in 1..=20 {
            let q = sample(i as f32 / 20.);
            wash(b, [a.0, q.0, q.1, a.1], [a.2, q.2, q.2, a.2]);
            a = q;
        }
    }
    b.glow(star, 0.85 * k, 0xff7622, 0.52 * flare);
    b.glow(star, 0.39 * k, 0xffb737, 0.74 * flare);
    b.glow(star, 0.20 * k, 0xffeda4, 1.);
    let x = Vec3::X * 0.257 * k * flare;
    let y = Vec3::Y * 0.33 * k * flare;
    b.quad(star - x, star + y * 0.24, star + x, star - y * 0.24, WHITE);
    b.quad(star - x * 0.21, star + y, star + x * 0.21, star - y, WHITE);
    for i in 0..8 {
        let u = (elapsed * 0.9 + i as f32 / 8.).fract();
        let p = orbit(u * 0.34) + vec3(0.14 * (i as f32).cos(), (i as f32 * 4.2).sin() * 0.19, 0.);
        b.dot(p, 0.018 * k * (1. - u), WHITE);
        b.glow(p, 0.087, 0xffcd79, (1. - u) * 0.58);
    }
}
