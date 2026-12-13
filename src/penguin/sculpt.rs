//! Parametric skins for the skating troupe. The scarf, flight feathers and
//! eyelids bend with the dance, so they are sampled in their posed shape.
use super::{cast::Pose, *};

const BLUE: u32 = 0x193465;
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

// The belly is broad at the base, with the throat tapering into the scarf.
fn torso(b: &mut Batch, rig: Rig, hero: bool, quiet: f32, squash: f32) {
    let foam = mix(0xfff8e8, 0x738caf, quiet);
    rig.skin(b, if hero { 24 } else { 16 }, 10, true, |u, v| {
        let (x, z) = (TAU * (u - 0.5)).sin_cos();
        let (h, r) = (PI * (v - 0.5)).sin_cos();
        let width = r.max(0.001) * (1.0 - 0.21 * h) * (1.0 + 0.075 * squash);
        let point = vec3(
            0.51 * x * width,
            0.575 * h * (1.0 - 0.123 * squash),
            0.45 * z * width - 0.027 * h,
        );
        let tummy = smooth((z - (0.47 + h * 0.16)) * 10.0);
        let feather = plumage(INK, BLUE, v);
        (
            point,
            mix(feather, mix(0xa8c2db, foam, smooth(v * 3.1)), tummy),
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
    let (x, z) = lon.sin_cos();
    let (h, r) = lat.sin_cos();
    let radius = r.max(0.001).powf(0.86) * (1.0 - 0.105 * h);
    vec3(0.602 * x * radius, 0.507 * h, 0.536 * z * radius)
}

fn face(b: &mut Batch, head: Rig, p: &Pose, hero: bool) {
    head.skin(
        b,
        if hero { 28 } else { 18 },
        if hero { 12 } else { 9 },
        true,
        |u, v| {
            let lon = (u - 0.5) * TAU;
            let at = skull(lon, PI * (v - 0.5));
            let base = plumage(0x08122c, 0x25497c, v);
            let glint = smooth((v - 0.68) * 3.2) * 0.26;
            let blue = mix(base, 0x508ad0, glint);
            let spot = ((lon.abs() - 1.35).powi(2) * 10.0 + (v - 0.44).powi(2) * 49.0).min(1.0);
            (at, mix(blue, 0xffb133, (1.0 - spot).powi(2)))
        },
    );
    let pale = mix(0xfff9ee, 0x91a2c8, p.quiet);
    head.skin(
        b,
        if hero { 22 } else { 16 },
        if hero { 9 } else { 7 },
        false,
        |u, v| {
            let x = 2.0 * u - 1.0;
            let edge = arch(u);
            let brow = -0.174 + 0.92 * edge - 0.418 * (1.0 - smooth(x.abs() / 0.315));
            let chin = -0.174 - 1.145 * edge;
            let at = skull(x * 1.212, chin + v * (brow - chin)) * if hero { 1.028 } else { 1.049 };
            let blush =
                ((at.x.abs() - 0.336).powi(2) * 63.0 + (at.y + 0.112).powi(2) * 139.0).min(1.0);
            (at, mix(pale, 0xff8792, (1.0 - blush) * 0.85))
        },
    );
    for s in [-1.0_f32, 1.0] {
        let eye = head.joint(
            skull(s * 0.36, 0.015) * 1.049,
            Quat::from_rotation_y(0.34 * s),
        );
        expression(b, eye, p, s, hero);
    }
    let mouth = head.joint(vec3(0.0, -0.077, 0.522), Quat::IDENTITY);
    bill(b, mouth, p, hero);
    for (i, (dx, dy, lean)) in [
        (-0.062, 0.183, -0.16),
        (0.0, 0.254, -0.098),
        (0.074, 0.148, 0.04),
    ]
    .into_iter()
    .enumerate()
    {
        if !hero && i != 1 {
            continue;
        }
        let bend = lean + 0.035 * p.bob - 0.023 * p.step;
        head.skin(b, if hero { 7 } else { 5 }, 5, true, |u, v| {
            let (x, z) = (TAU * u).sin_cos();
            let r = arch(v) * (1.1 - 0.52 * v);
            let at = vec3(
                dx + x * r * 0.092 + bend * v * v,
                0.435 + v * dy,
                0.052 + z * r * 0.095 - v * v * 0.133,
            );
            (at, plumage(0x19345d, 0x4277ac, v))
        });
    }
}

// A shaped upper lid closes on a curved line, leaving the same stroke as
// a resting eye, an anxious squint or a broad smile.
fn expression(b: &mut Batch, eye: Rig, p: &Pose, side: f32, hero: bool) {
    let blink = p.blink.max((p.wink * side).max(0.0));
    let openness = 1.0 - blink;
    let scale = if hero { 1.0 } else { 1.08 };
    let count = if hero { 14 } else { 10 };
    let shift = p.look * 0.021;
    for i in 0..count {
        let at = |j: usize, top: f32| {
            let u = j as f32 / count as f32;
            let x = (u - 0.5) * 0.185 * scale;
            let curve = (1.0 - (2.0 * u - 1.0).powi(2)).max(0.0);
            let y = (0.053 * curve - 0.022) * blink * (1.0 - 2.0 * p.sad)
                + arch(u) * (0.013 + 0.102 * openness) * top;
            vec3(x + shift, y, 0.017 - 1.2 * x * x - y * y)
        };
        let pos = [at(i, -1.0), at(i + 1, -1.0), at(i, 0.02), at(i + 1, 0.02)];
        let tint = mix(0x3168a3, 0x0b1233, blink);
        let ink = 0x0a1231;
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
            (-0.025, 0.043, 0.035, 0xffffff),
            (0.028, -0.038, 0.014, 0xa8eeff),
        ] {
            let center = eye.point(vec3(x + shift, y * openness, 0.018));
            b.dot(center, r * openness * eye.size, c);
        }
    }
    let arch_rig = eye.joint(
        vec3(0.001, 0.158 + p.vocal * 0.02 - p.sad * 0.028, -0.014),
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
            let depth = if jaw > 0.0 { 0.186 } else { 0.151 };
            let shape = vec3(
                0.131 * r * x * (0.88 + 0.12 * jaw),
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
        let r = 0.473 + 0.059 * arch(v) - 0.019 * (1.0 - (2.0 * v - 1.0).abs()).powi(7);
        vec3(
            x * r,
            0.196 * v - 0.08 + 0.046 * x - 0.012 * z,
            z * r + 0.023,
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
            let x = -0.399 - length * v * (0.71 - 0.09 * p.flap + 0.40 * p.quiet) - 0.04 * wave;
            let y = 0.016 - (0.16 + 0.36 * drift) * v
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
            0.63 + 0.064 * p.bob - 0.061 * p.land - 0.068 * p.bow,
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
    let neck = body.joint(vec3(0.0, 0.277, 0.0), Quat::from_rotation_z(-0.09 * p.step));
    scarf(b, neck, p, tint, hero);
    let head = body.joint(
        vec3(0.0, 0.729 - 0.04 * p.land, 0.016),
        Quat::from_rotation_y(p.glance)
            * Quat::from_rotation_z(0.39 * p.lean)
            * Quat::from_rotation_x(-0.086 + 0.37 * p.bow - 0.108 * p.flap + p.pitch),
    );
    face(b, head, p, hero);
    Contacts {
        shoes,
        wings,
        chest: body.point(vec3(0., 0.069, 0.747)),
    }
}
