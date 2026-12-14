//! Retopologized CC0 chick skins. The scarf, flippers and
//! eyelids bend with the dance, so they are sampled in their posed shape.
use super::{cast::Pose, *};

const BLUE: u32 = 0x2c4677;
const INK: u32 = 0x0c193b;
const GOLD: u32 = 0xffbb35;
const SCARLET: u32 = 0xff3048;

#[derive(Clone, Copy)]
struct Rig {
    at: Vec3,
    q: Quat,
    size: f32,
}

impl Rig {
    fn point(self, v: Vec3) -> Vec3 {
        self.at + self.q * (self.size * v)
    }

    fn joint(self, at: Vec3, rot: Quat) -> Self {
        Self {
            at: self.point(at),
            q: self.q * rot,
            ..self
        }
    }

    fn patch(self, b: &mut Batch, points: [Vec3; 4], c: u32) {
        let [p, q, r, s] = points.map(|v| self.point(v));
        b.quad(p, q, r, s, c);
    }

    // Sample an open patch or a closed loft. The adjacent rows and columns
    // give smooth normals, including at the longitudinal seam of a closed skin.
    fn skin(
        self,
        b: &mut Batch,
        columns: usize,
        rows: usize,
        closed: bool,
        shape: impl Fn(f32, f32) -> (Vec3, u32),
    ) {
        // The same samples feed both the tangent calculation and the
        // indexed grid. Each normal is computed and uploaded only once.
        const CAPACITY: usize = 33 * 15;
        let stride = columns + 1;
        let count = stride * (rows + 1);
        let mut samples = [(Vec3::ZERO, 0_u32); CAPACITY];
        let samples = &mut samples[..count];
        for (y, row) in samples.chunks_exact_mut(stride).enumerate() {
            for (x, sample) in row.iter_mut().enumerate() {
                let (p, c) = shape(x as f32 / columns as f32, y as f32 / rows as f32);
                *sample = (self.point(p), c);
            }
        }
        let samples = &*samples;
        let vertices = (0..=rows).flat_map(|y| {
            let offset = y * stride;
            let down = y.saturating_sub(1) * stride;
            let up = (y + 1).min(rows) * stride;
            (0..=columns).map(move |x| {
                let a = if x == 0 && closed {
                    columns - 1
                } else {
                    x.saturating_sub(1)
                };
                let z = if x == columns && closed {
                    1
                } else {
                    (x + 1).min(columns)
                };
                let across = samples[offset + z].0 - samples[offset + a].0;
                let along = samples[up + x].0 - samples[down + x].0;
                let (p, c) = samples[offset + x];
                (p, across.cross(along).normalize_or_zero(), c)
            })
        });
        b.grid(stride, rows + 1, vertices);
    }
}

fn arch(t: f32) -> f32 {
    (1.0 - (2.0 * t - 1.0).powi(2)).max(0.0001).sqrt()
}

fn plumage(shadow: u32, light: u32, t: f32) -> u32 {
    mix(shadow, light, t * t * (3.0 - 2.0 * t))
}

// Grab3D Cute Penguin, CC0. The retopology script strips the static
// bill/wing roots, mirrors one side and preserves the volume as two 17×17
// radial grids. Both LODs and all moving face landmarks sample this surface.
const CHICK: &[u8; 2 * 17 * 17 * 2] = include_bytes!("chick.bin");

fn profile(head: bool, lon: f32, lat: f32) -> Vec3 {
    let u = (lon.abs() * (16. / PI)).min(16.);
    let v = ((lat / PI + 0.5) * 16.).clamp(0., 16.);
    let (i, j) = ((u as usize).min(15), (v as usize).min(15));
    let row = |y: usize| {
        let pos = 2 * ((usize::from(head) * 17 + y) * 17 + i);
        let a = u16::from_le_bytes([CHICK[pos], CHICK[pos + 1]]) as f32;
        let b = u16::from_le_bytes([CHICK[pos + 2], CHICK[pos + 3]]) as f32;
        a + (b - a) * (u - i as f32)
    };
    let start = row(j);
    let r = (start + (row(j + 1) - start) * (v - j as f32)) * 0.00001;
    let (x, z) = lon.sin_cos();
    let h = lat.sin();
    if head {
        vec3(x * r * 5.65, h * 0.569, z * r * 5.01)
    } else {
        vec3(x * r * 3.77, h * 0.49, z * r * 3.47 - 0.024 * h)
    }
}

fn torso(b: &mut Batch, rig: Rig, hero: bool, quiet: f32, squash: f32) {
    let foam = mix(0xfff8ed, 0x738caf, quiet);
    rig.skin(b, if hero { 22 } else { 14 }, 10, true, |u, v| {
        let lon = TAU * (u - 0.5);
        let point = profile(false, lon, PI * (v - 0.5))
            * vec3(1. + 0.084 * squash, 1. - 0.131 * squash, 1.);
        let tummy = smooth((1.14 - lon.abs() - point.y * 0.2) * 6.);
        let feather = plumage(INK, BLUE, v);
        (
            point,
            mix(feather, mix(0xb5cee9, foam, smooth(v * 3.2)), tummy),
        )
    });
}

// Circular sections are perpendicular to the curl, so even fully raised
// flippers retain a broad leading edge and a much thinner trailing edge.
fn flipper(b: &mut Batch, rig: Rig, p: &Pose, s: f32, hero: bool) -> Vec3 {
    let swing = (-s * p.step).max(0.0) * (1.0 - p.flap);
    let wave = p.flap + p.reach * (1.0 - s) * 0.5;
    let angle = 0.55 + 1.91 * wave + 0.196 * p.bob + 0.91 * swing - 0.34 * p.bow
        + 0.86 * p.slip
        + 0.65 * p.windup;
    let start = vec3(s * 0.393, 0.177, 0.03 + 0.157 * p.clap);
    let open = start
        + vec3(
            s * 0.676 * angle.sin(),
            -0.686 * angle.cos(),
            0.127 - 0.21 * p.glide + 0.21 * p.windup - 0.24 * p.flap,
        );
    let close = vec3(-s * 0.008, 0.069 + p.bow * 0.1, 0.716);
    let drape = vec3(0.962 * s, 0.622, 0.124);
    let end = open.lerp(close, p.clap).lerp(drape, p.embrace);
    let flex = vec3(
        s * (0.118 + 0.16 * p.clap + 0.052 * wave),
        0.031 - 0.116 * p.clap + 0.088 * wave + 0.11 * p.embrace,
        0.06,
    );
    let sections = if hero { 10 } else { 7 };
    let mut axes = [(Vec3::ZERO, Vec3::ZERO); 11];
    for (k, pair) in axes.iter_mut().enumerate().take(sections + 1) {
        let v = k as f32 / sections as f32;
        let forward = (end - start + 4.0 * (1.0 - 2.0 * v) * flex).normalize();
        let cross = forward.cross(Vec3::Z).normalize_or_zero();
        *pair = (cross, cross.cross(forward));
    }
    rig.skin(b, if hero { 10 } else { 7 }, sections, true, |u, v| {
        let (a, d) = (TAU * u).sin_cos();
        let (cross, wide) = axes[(v * sections as f32).round() as usize];
        let r = arch(v) * (1.09 - 0.24 * v);
        let center = start.lerp(end, v) + 4.0 * v * (1.0 - v) * flex;
        let w = wide * (0.107 * d) + cross * (0.169 * a);
        let point = center + w * r;
        let ink = plumage(0x254775, 0x081632, v);
        (point, mix(ink, 0x5489be, (0.8 - d).max(0.0) * 0.12))
    });
    rig.point(end)
}

fn foot(b: &mut Batch, rig: Rig, hero: bool) {
    // The scalloped toe outline, continuous sole and three shallow ridges
    // are one skin. The heel tucks up under the belly on a kick.
    rig.skin(b, if hero { 20 } else { 12 }, 5, true, |u, v| {
        let (x, z) = (TAU * (u - 0.5)).sin_cos();
        let (y, r) = (PI * (v - 0.5)).sin_cos();
        let r = r.max(0.001);
        let ridge = (x * 8.0).cos() * smooth(z * 2.1);
        let point = vec3(
            0.207 * r * x * (1.0 + 0.31 * z),
            0.123 * y - r * 0.031 * z + 0.009 * ridge * r,
            0.326 * r * z + 0.028 * ridge * r,
        );
        (
            point,
            mix(0xce4d1b, GOLD, smooth(1.53 * v - 0.13) + 0.055 * ridge),
        )
    });
}

// A soft, flattened crown with full cheeks, sampled in longitude/latitude.
// The white heart-shaped bib and every facial feature follow this same skin.
fn skull(lon: f32, lat: f32) -> Vec3 {
    profile(true, lon, lat)
}

fn face(b: &mut Batch, head: Rig, p: &Pose, hero: bool, tint: u32) {
    head.skin(
        b,
        if hero { 28 } else { 16 },
        if hero { 13 } else { 9 },
        true,
        |u, v| {
            let lon = (u - 0.5) * TAU;
            let at = skull(lon, PI * (v - 0.5));
            let (shadow, cap) = if hero {
                (0x0e1c46, 0x293f77)
            } else if tint == 0x14e2cb {
                (0x174159, 0x3793a7)
            } else {
                (0x322749, 0x736699)
            };
            let base = plumage(shadow, cap, v);
            let glint = smooth((v - 0.68) * 3.2) * 0.26;
            let blue = mix(base, 0x508ad0, glint);
            let spot = ((lon.abs() - 1.35).powi(2) * 10.0 + (v - 0.44).powi(2) * 49.0).min(1.0);
            (at, mix(blue, 0xffb133, (1.0 - spot).powi(2)))
        },
    );
    let pale = mix(0xfff9ee, 0x94aad7, p.quiet);
    head.skin(
        b,
        if hero { 22 } else { 16 },
        if hero { 9 } else { 7 },
        false,
        |u, v| {
            let x = 2.0 * u - 1.0;
            let edge = arch(u);
            let brow = -0.14 + 0.97 * edge - 0.395 * (1.0 - smooth(x.abs() / 0.375));
            let chin = -0.14 - 1.094 * edge;
            let at = skull(x * 1.255, chin + v * (brow - chin)) * if hero { 1.033 } else { 1.065 };
            let blush =
                ((at.x.abs() - 0.435).powi(2) * 48.0 + (at.y + 0.12).powi(2) * 123.0).min(1.0);
            (at, mix(pale, 0xff818b, (1.0 - blush) * 0.97))
        },
    );
    for s in [-1.0_f32, 1.0] {
        let eye = head.joint(
            skull(s * 0.406, -0.026) * if hero { 1.054 } else { 1.078 },
            Quat::from_rotation_y(0.356 * s),
        );
        expression(b, eye, p, s, hero);
    }
    let mouth = head.joint(skull(0., -0.171) * 1.016, Quat::IDENTITY);
    bill(b, mouth, p, hero);
    if hero {
        headphones(b, head, p);
    } else {
        accessory(b, head, p, tint);
        return;
    }
    for (dx, dy, lean) in [
        (-0.064, 0.155, -0.139),
        (0.0, 0.211, -0.026),
        (0.071, 0.133, 0.075),
    ] {
        let bend = lean + 0.035 * p.bob - 0.023 * p.step;
        head.skin(b, 7, 5, true, |u, v| {
            let (x, z) = (TAU * u).sin_cos();
            let r = arch(v) * (1.1 - 0.52 * v);
            let at = vec3(
                dx + x * r * 0.092 + bend * v * v,
                0.483 + v * dy,
                0.052 + z * r * 0.095 - v * v * 0.133,
            );
            (at, plumage(0x19345d, 0x4277ac, v))
        });
    }
}

// The earpads travel with the skull, even while the dancer bows.
// A narrow fabric band sits just behind the little crown feathers.
fn headphones(b: &mut Batch, head: Rig, p: &Pose) {
    let band = |i: usize, dz: f32, offset: f32| {
        let (x, y) = (PI * i as f32 / 22.).sin_cos();
        head.point(vec3(
            x * (0.703 + offset),
            y * (0.599 + offset) - 0.008,
            -0.1 + dz,
        ))
    };
    for i in 0..22 {
        b.quad(
            band(i, -0.056, 0.),
            band(i, 0.056, 0.),
            band(i + 1, 0.056, 0.),
            band(i + 1, -0.056, 0.),
            0x23315f,
        );
        b.quad(
            band(i, 0.057, 0.),
            band(i, 0.057, 0.026),
            band(i + 1, 0.057, 0.026),
            band(i + 1, 0.057, 0.),
            GOLD,
        );
    }
    let power = 0.50 + 0.50 * (TAU * p.beat).cos();
    for side in [-1., 1.] {
        let at = |d: f32| head.point(vec3(d * side, -0.054, 0.));
        b.orb(
            at(0.668),
            vec3(0.132, 0.199, 0.196) * head.size,
            head.q,
            INK,
        );
        b.orb(
            at(0.723),
            vec3(0.114, 0.174, 0.178) * head.size,
            head.q,
            0xff9f29,
        );
        b.orb(
            at(0.779),
            vec3(0.079, 0.134, 0.135) * head.size,
            head.q,
            0xffe579,
        );
        b.orb(
            at(0.815),
            vec3(0.062, 0.105, 0.107) * head.size,
            head.q,
            0x2d416d,
        );
        for j in -1..=1 {
            let h = if j == 0 {
                0.038 + 0.037 * power
            } else {
                0.042 - 0.021 * power
            };
            let mid = vec3(0.88 * side, -0.054, j as f32 * 0.044);
            b.cube(
                head.point(mid),
                vec3(0.014, h * 2., 0.024) * head.size,
                head.q,
                0x72ffea,
            );
        }
    }
}

fn accessory(b: &mut Batch, head: Rig, p: &Pose, tint: u32) {
    if tint == 0x14e2cb {
        // A little flower on the outside cheek of the mint dancer.
        let pin = head.joint(
            vec3(-0.48, 0.324, 0.321),
            Quat::from_rotation_y(-0.58) * Quat::from_rotation_z(0.12 * p.bob),
        );
        for i in 0..5 {
            let (x, y) = (TAU * i as f32 / 5.).sin_cos();
            b.dot(
                pin.point(vec3(0.088 * x, 0.088 * y, 0.)),
                0.085 * head.size,
                0xff98b3,
            );
        }
        b.dot(pin.point(Vec3::Z * 0.069), 0.071 * head.size, GOLD);
    } else {
        // The little orange and its leaf bounce with the gold dancer.
        let stem = head.joint(
            vec3(0.046, 0.622 + 0.02 * p.bob, 0.),
            Quat::from_rotation_z(-0.16 + 0.2 * p.lean),
        );
        b.orb(
            stem.at,
            vec3(0.16, 0.125, 0.16) * head.size,
            stem.q,
            0xff9823,
        );
        b.orb(
            stem.point(vec3(0.076, 0.14, 0.)),
            vec3(0.109, 0.04, 0.055) * head.size,
            stem.q * Quat::from_rotation_z(0.43),
            0x71ed81,
        );
    }
}

// A shaped upper lid closes on a curved line, leaving the same stroke as
// a resting eye, an anxious squint or a broad smile.
fn expression(b: &mut Batch, eye: Rig, p: &Pose, side: f32, hero: bool) {
    let blink = p.blink.max((p.wink * side).max(0.0));
    let openness = 1.0 - blink;
    let scale = if hero { 1.285 } else { 1.28 };
    let count = if hero { 14 } else { 10 };
    let shift = p.look * 0.021;
    for i in 0..count {
        let at = |j: usize, top: f32| {
            let u = j as f32 / count as f32;
            let x = (u - 0.5) * 0.185 * scale;
            let curve = (1.0 - (2.0 * u - 1.0).powi(2)).max(0.0);
            let y = (0.065 * curve - 0.022) * blink * (1.0 - 2.0 * p.sad)
                + arch(u) * (0.018 + 0.117 * openness) * top;
            vec3(x + shift, y, 0.017 - 1.2 * x * x - y * y)
        };
        let pos = [at(i, -1.0), at(i + 1, -1.0), at(i, 0.02), at(i + 1, 0.02)];
        let tint = mix(0x344f9f, 0x17152c, blink);
        let ink = 0x100e29;
        b.gradient(
            [eye.point(pos[0]), eye.point(pos[1]), eye.point(pos[2])],
            [Vec3::ZERO; 3],
            [tint, tint, ink],
        );
        b.gradient(
            [eye.point(pos[1]), eye.point(pos[2]), eye.point(pos[3])],
            [Vec3::ZERO; 3],
            [tint, ink, ink],
        );
        eye.patch(b, [pos[2], pos[3], at(i + 1, 1.0), at(i, 1.0)], ink);
    }
    if openness > 0.26 {
        for (x, y, r, c) in [
            (-0.034, 0.053, 0.046, 0xffffff),
            (0.048, -0.041, 0.021, 0xa8eeff),
        ] {
            let center = eye.point(vec3(x + shift, y * openness, 0.018));
            b.dot(center, r * openness * eye.size, c);
        }
    }
    let arch_rig = eye.joint(
        vec3(0.001, 0.188 + p.vocal * 0.02 - p.sad * 0.028, -0.014),
        Quat::from_rotation_z(-side * (0.13 + 0.61 * p.sad - 0.81 * p.slip)),
    );
    for k in 0..6 {
        let tip = |j: usize, h: f32| {
            let t = j as f32 / 6.0;
            vec3(
                (2.0 * t - 1.0) * 0.074,
                0.021 * arch(t) + 0.012 * h * arch(t),
                0.0,
            )
        };
        arch_rig.patch(
            b,
            [tip(k, -1.0), tip(k + 1, -1.0), tip(k + 1, 1.0), tip(k, 1.0)],
            0x593745,
        );
    }
}

fn bill(b: &mut Batch, rig: Rig, p: &Pose, hero: bool) {
    let open = 0.013 + 0.065 * p.vocal.max(p.flap * 0.94).max(p.clap * 0.65);
    // The upper and lower bill have a common hinge and rounded, tapered tips.
    for (jaw, tint) in [(1.0_f32, 0xffb92f), (0.0, 0x7f203c), (-1.0, 0xfb7a27)] {
        rig.skin(b, if hero { 12 } else { 8 }, 5, true, |u, v| {
            let (x, h) = (-TAU * u).sin_cos();
            let r = arch(v) * (1.21 - 0.38 * v);
            let lip = if jaw > 0.0 {
                0.031
            } else if jaw < 0.0 {
                -0.017 - open
            } else {
                -open * 0.42
            };
            let height = if jaw > 0.0 {
                0.05
            } else if jaw < 0.0 {
                0.028
            } else {
                0.026 + open * 0.46
            };
            let depth = if jaw > 0.0 { 0.159 } else { 0.139 };
            let shape = vec3(
                0.117 * r * x * (0.88 + 0.12 * jaw),
                lip + height * r * h + 0.031 * x * x * r * r - 0.024 * v,
                v * depth,
            );
            (
                shape,
                mix(tint, 0xffe579, if jaw > 0.0 { 0.64 * v * v } else { 0.0 }),
            )
        });
    }
}

// Two knit bands cross the collar. The long end is a rippling double
// thickness ribbon with contrast hems, tasseled tips and individual stitches.
fn scarf(b: &mut Batch, neck: Rig, p: &Pose, tint: u32, hero: bool) {
    let red = if hero { SCARLET } else { tint };
    let shade = mix(red, 0x3c0c34, 0.44);
    let path = |a: f32, v: f32| {
        let (x, z) = a.sin_cos();
        let r = 0.545 + 0.072 * arch(v) - 0.019 * (1.0 - (2.0 * v - 1.0).abs()).powi(7);
        vec3(
            x * r,
            0.184 * v - 0.082 + 0.046 * x - 0.012 * z,
            z * r * 0.90 + 0.032,
        )
    };
    neck.skin(b, if hero { 30 } else { 16 }, 8, true, |u, v| {
        let a = u * TAU;
        let rib = (a * 15.0).cos() * 0.05;
        let shade = mix(shade, red, 0.64 + rib - 0.38 * (PI * 2.0 * v).cos());
        (path(a, v), shade)
    });
    if !hero {
        // Contrasting scarf knots distinguish the two supporting dancers.
        let side = if tint == 0x14e2cb { -1.0 } else { 1.0 };
        let at = path(side * 0.38, 0.43) + Vec3::Z * 0.026;
        for d in [-1., 1.] {
            let knot = neck.joint(at + Vec3::X * d * 0.079, Quat::from_rotation_z(d * 0.12));
            let p = |x, y, z| knot.point(vec3(d * x, y, z));
            b.tri(
                p(-0.088, 0., 0.036),
                p(0.076, 0.093, 0.0),
                p(0.081, -0.076, 0.0),
                tint,
            );
            b.tri(
                p(-0.088, 0., 0.037),
                p(0.081, -0.076, 0.0),
                p(0.081, -0.027, 0.023),
                mix(tint, INK, 0.31),
            );
        }
        b.dot(
            neck.point(at + Vec3::Z * 0.058),
            neck.size * 0.062,
            0xfff9bc,
        );
        return;
    }
    for j in 0..30 {
        let a = j as f32 * TAU / 30.0;
        let radial = vec3(a.sin(), 0.0, a.cos()) * 0.012;
        for s in [-1.0_f32, 1.0] {
            let x = path(a, 0.572) + radial;
            let v = path(a + s * 0.054, 0.769) + radial;
            neck.patch(
                b,
                [x, v, v + Vec3::Y * 0.013, x + Vec3::Y * 0.013],
                0xff775f,
            );
        }
    }
    // The same wishing star is stitched on the chest and on the back.
    for a in [0.12_f32, PI] {
        let badge = neck.joint(
            path(a, 0.45) + vec3(a.sin(), 0.0, a.cos()) * 0.025,
            Quat::from_rotation_y(a),
        );
        for j in 0..8 {
            let pos = |k: usize| {
                let theta = TAU * k as f32 / 8.0;
                let r = if k.is_multiple_of(2) { 0.083 } else { 0.029 };
                badge.point(vec3(theta.cos() * r, theta.sin() * r, 0.0))
            };
            b.tri(badge.at, pos(j), pos(j + 1), 0xffe383);
        }
    }
    for (length, depth, drift) in [(0.8, -0.17, 0.0), (0.63, -0.28, 0.67)] {
        let path = |u: f32, v: f32| {
            let w = u * 2.0 - 1.0;
            let wave = 0.096 * (5.5 * v - p.beat * 1.14 + drift).sin() * v;
            let x = -0.442 - length * v * (0.54 - 0.06 * p.flap + 0.28 * p.quiet) - 0.04 * wave;
            let y = -0.012 - (0.27 + 0.23 * drift) * v
                + wave
                + 0.091 * w * (1.0 - v * 0.29)
                + p.wind * v * v;
            vec3(
                x,
                y,
                depth + 0.065 * w * w + 0.069 * wave - 0.23 * v * drift,
            )
        };
        // Dye both sides of the fluttering cloth. Modulate its folds
        // without a hard specular highlight when it twists in the wind.
        for i in 0..16 {
            let v = i as f32 / 16.0;
            let w = v + 1.0 / 16.0;
            for j in 0..3 {
                let u = j as f32 / 3.0;
                let z = u + 1.0 / 3.0;
                let shade_at = |x: f32, y: f32| {
                    let fold = 0.64 + 0.31 * (5.5 * y - p.beat * 1.14 + drift).cos() - 0.16 * x;
                    if i == 12 || i == 14 {
                        mix(0xf57932, 0xffed91, fold)
                    } else {
                        mix(shade, red, fold)
                    }
                };
                wash(
                    b,
                    [path(u, v), path(z, v), path(z, w), path(u, w)].map(|x| neck.point(x)),
                    [
                        shade_at(u, v),
                        shade_at(z, v),
                        shade_at(z, w),
                        shade_at(u, w),
                    ],
                );
            }
        }
        for j in 0..5 {
            let a = j as f32 * 0.2;
            let z = a + 0.119;
            let tip = vec3(-0.056, -0.021 + 0.023 * (a * 15.0).sin(), 0.0);
            neck.patch(
                b,
                [
                    path(a, 1.0),
                    path(z, 1.0),
                    path(z, 1.0) + tip,
                    path(a, 1.0) + tip,
                ],
                0xf04240,
            );
        }
    }
}

pub(super) struct Contacts {
    pub shoes: [Vec3; 2],
    pub wings: [Vec3; 2],
    pub chest: Vec3,
}

pub(super) fn penguin(
    b: &mut Batch,
    at: Vec3,
    size: f32,
    p: &Pose,
    tint: u32,
    hero: bool,
) -> Contacts {
    let base = Rig {
        at: at + Vec3::Y * p.jump * size,
        size,
        q: Quat::from_rotation_y(p.yaw),
    };
    let mut shoes = [Vec3::ZERO; 2];
    for (k, s) in [-1.0_f32, 1.0].into_iter().enumerate() {
        let lift = p.lift[k];
        let step = (p.step * s).max(0.0);
        let shoe = base.joint(
            vec3(
                s * (0.219 + 0.174 * step + 0.19 * p.jump),
                0.124 + 0.182 * lift + 0.145 * p.jump,
                0.122 + 0.206 * step + 0.144 * lift - 0.125 * p.quiet,
            ),
            Quat::from_rotation_y(s * (0.21 + 0.35 * step))
                * Quat::from_rotation_x(0.91 * p.jump - 0.73 * lift),
        );
        shoes[k] = shoe.at;
        foot(b, shoe, hero);
    }
    let body = base.joint(
        vec3(
            p.weight,
            0.57 + 0.062 * p.bob - 0.061 * p.land - 0.068 * p.bow,
            0.055 * p.clap,
        ),
        Quat::from_rotation_z(p.lean) * Quat::from_rotation_x(0.37 * p.bow),
    );
    torso(b, body, hero, p.quiet, p.land);
    // Three overlapping tail feathers lift as the bird leans into a turn.
    if hero && p.yaw.cos() < 0.60 {
        for side in [-1.0_f32, 0.0, 1.0] {
            body.skin(b, 8, 5, true, |u, v| {
                let (x, y) = (TAU * u).sin_cos();
                let r = arch(v) * (1.1 - 0.43 * v);
                let at = vec3(
                    0.14 * r * x + side * (0.054 + 0.108 * v),
                    -0.221 - 0.124 * v - 0.078 * v * v + 0.067 * r * y + 0.04 * p.jump,
                    -0.327 - v * (0.36 - 0.073 * side.abs()),
                );
                (at, plumage(0x172e54, 0x304c83, v))
            });
        }
    }
    let wings = [-1.0_f32, 1.0].map(|s| flipper(b, body, p, s, hero));
    let neck = body.joint(vec3(0.0, 0.259, 0.0), Quat::from_rotation_z(-0.09 * p.step));
    scarf(b, neck, p, tint, hero);
    let head = body.joint(
        vec3(0.0, 0.774 - 0.04 * p.land, 0.016),
        Quat::from_rotation_y(p.glance)
            * Quat::from_rotation_z(0.39 * p.lean)
            * Quat::from_rotation_x(-0.086 + 0.37 * p.bow - 0.108 * p.flap + p.pitch),
    );
    face(b, head, p, hero, tint);
    Contacts {
        shoes,
        wings,
        chest: body.point(vec3(0., 0.069, 0.747)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_chick_surfaces_close_at_the_back_and_poles() {
        for head in [false, true] {
            for ring in 0..=32 {
                let lat = PI * (ring as f32 / 32. - 0.5);
                let seam = profile(head, -PI, lat);
                assert!(seam.distance(profile(head, PI, lat)) < 1e-5);
                for column in 0..=32 {
                    let lon = PI * column as f32 / 32.;
                    let point = profile(head, lon, lat);
                    assert!(point.is_finite() && point.length() < 1.);
                    assert!(point.distance(profile(head, -lon, lat) * vec3(-1., 1., 1.)) < 1e-5);
                    if ring == 0 || ring == 32 {
                        assert!(point.distance(seam) < 1e-5);
                    } else if column == 16 {
                        assert!(point.x > 0.);
                    }
                }
            }
        }
        let width = |head| profile(head, PI * 0.5, 0.).x;
        assert!(width(true) > width(false));
    }
}
