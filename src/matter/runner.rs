//! The same pair of signal headphones and rocket skates survive every change.
use super::*;

const GOLD: u32 = 0xffaf25;
const RUBBER: u32 = 0x23194c;
const MINT: u32 = 0xe3fffa;

struct Pose {
    center: Vec3,
    scale: Vec3,
    rotation: Quat,
}

impl Pose {
    fn p(&self, point: Vec3) -> Vec3 {
        self.center + self.rotation * (self.scale * point)
    }

    fn ellipsoid(&self, b: &mut Batch, p: Vec3, radii: Vec3, q: Quat, c: u32) {
        b.orb(self.p(p), self.scale * radii, self.rotation * q, c);
    }

    fn ball(&self, b: &mut Batch, p: Vec3, radii: Vec3, c: u32) {
        self.ellipsoid(b, p, radii, Quat::IDENTITY, c);
    }

    fn tube(&self, b: &mut Batch, p: Vec3, q: Vec3, r: f32, c: u32) {
        b.rod(self.p(p), self.p(q), r * self.scale.min_element(), c);
    }
}

// Each row is height, width and horizontal offset. The profile bends at
// the tip, so the shading normal includes the slope of the centerline.
const DROP: &[(f32, f32, f32)] = &[
    (-0.72, 0., 0.),
    (-0.68, 0.34, 0.),
    (-0.55, 0.57, 0.),
    (-0.33, 0.72, 0.),
    (-0.08, 0.78, 0.),
    (0.16, 0.76, 0.),
    (0.38, 0.67, 0.),
    (0.56, 0.52, 0.),
    (0.69, 0.36, 0.01),
    (0.81, 0.22, 0.051),
    (0.94, 0.12, 0.142),
    (1.02, 0.061, 0.246),
    (1.086, 0., 0.319),
];
const BLOCK: &[(f32, f32, f32)] = &[
    (-0.711, 0., 0.),
    (-0.709, 0.54, 0.),
    (-0.685, 0.637, 0.),
    (-0.63, 0.714, 0.),
    (-0.545, 0.765, 0.),
    (-0.38, 0.78, 0.),
    (0.41, 0.78, 0.),
    (0.574, 0.765, 0.),
    (0.659, 0.714, 0.),
    (0.715, 0.637, 0.),
    (0.74, 0.54, 0.),
    (0.741, 0., 0.),
];

fn body(b: &mut Batch, pose: &Pose, form: usize) {
    const N: usize = 20;
    let icy = form == ICE;
    let rows = if icy { BLOCK } else { DROP };
    let (bottom, middle, top) = match form {
        ICE => (0x2557df, 0x64d6ff, 0xd4fcff),
        WATER => (0x0953c2, 0x04efc7, 0xb4fff0),
        VAPOR => (0xf07f16, 0xffdd73, 0xfffde6),
        _ => (0x6d21ea, 0xf768ff, 0xffe1ff),
    };
    let mut sides = [(0., 0.); N];
    for (j, p) in sides.iter_mut().enumerate() {
        let (x, z) = (TAU * j as f32 / N as f32).sin_cos();
        let arc = |s: f32| if icy { s.abs().sqrt().copysign(s) } else { s };
        *p = (arc(x), arc(z));
    }
    let mut prev = [(Vec3::ZERO, Vec3::Y, bottom); N];
    for (i, &(y, r, x)) in rows.iter().enumerate() {
        let (y0, r0, x0) = rows[i.saturating_sub(1)];
        let (y1, r1, x1) = rows[(i + 1).min(rows.len() - 1)];
        let mut row = prev;
        let tint = if y < 0. {
            mix(middle, bottom, sat(-y * 1.43))
        } else {
            mix(middle, top, sat(y * 1.14))
        };
        for (j, &(a, d)) in sides.iter().enumerate() {
            let p = vec3(x + a * r, y, d * r * 0.91);
            let nx = if icy { a * a * a } else { a };
            let nz = if icy { d * d * d } else { d };
            let n = vec3(
                nx * (y1 - y0),
                r0 - r1 + nx * (x0 - x1),
                nz * (y1 - y0) / 0.91,
            );
            let normal = pose.rotation * (n / pose.scale).normalize();
            let rim = 1. - sat(normal.z + 0.28 * normal.y);
            let color = mix(tint, bottom, rim * rim * 0.62);
            row[j] = (pose.p(p), normal, color);
        }
        if i > 0 {
            for j in 0..N {
                let k = (j + 1) % N;
                let (p, n, c0) = prev[j];
                let (q, m, c1) = prev[k];
                let (u, a, c2) = row[j];
                let (v, d, c3) = row[k];
                if i > 1 {
                    b.gradient([p, q, v], [n, m, d], [c0, c1, c3]);
                }
                if r > 0. {
                    b.gradient([v, u, p], [d, a, n], [c3, c2, c0]);
                }
            }
        }
        prev = row;
    }
}

fn face(b: &mut Batch, pose: &Pose, form: usize, time: f32, hurt: f32) {
    let ice = form == ICE;
    let z = if ice { 0.704 } else { 0.656 };
    let blink = smooth((time.rem_euclid(3.73) - 1.42).abs() / 0.091);
    for s in [-1., 1.] {
        let eye = vec3(0.274 * s, 0.064, z);
        let tilt = Quat::from_rotation_y(if ice { 0.015 * s } else { 0.315 * s });
        let local = |x, y, z| eye + tilt * vec3(x, y, z);
        if hurt > 0.05 {
            let tip = local(-0.072 * s, 0., 0.026);
            for y in [-0.09, 0.09] {
                pose.tube(b, local(0.064 * s, y, 0.021), tip, 0.032, INK);
            }
        } else {
            let sy = 0.14 + 0.86 * blink;
            pose.ellipsoid(b, eye, vec3(0.131, 0.203 * sy, 0.066), tilt, 0x130e3d);
            if blink > 0.3 {
                pose.ellipsoid(
                    b,
                    local(0., -0.106 * sy, 0.047),
                    vec3(0.073, 0.047 * sy, 0.019),
                    tilt,
                    0x365cc7,
                );
                b.dot(
                    pose.p(local(-0.037, 0.072 * sy, 0.07)),
                    0.053 * pose.scale.y,
                    WHITE,
                );
                b.dot(
                    pose.p(local(0.046, 0.026, 0.072)),
                    0.021 * pose.scale.y,
                    WHITE,
                );
            }
        }
        let blush = vec3(0.461 * s, -0.123, if ice { 0.685 } else { 0.568 });
        pose.ellipsoid(
            b,
            blush,
            vec3(0.107, 0.055, 0.03),
            Quat::from_rotation_y(if ice { 0.12 * s } else { 0.597 * s }),
            0xff679a,
        );
    }
    // Open smile bowed around the curved surface, with a pink lower lip.
    let lip = |x: f32, y: f32, lift: f32| {
        let z = if ice {
            0.713
        } else {
            0.724 - 0.53 * x * x + 0.117 * (y + 0.11)
        };
        pose.p(vec3(x, y, z + lift))
    };
    let edge = |i: i32, lower: bool| {
        let x = i as f32 / 6.;
        let y = if lower {
            -0.081 - 0.145 * (1. - x * x).sqrt()
        } else {
            -0.081 - 0.028 * (1. - x * x)
        };
        lip(0.135 * x, y, 0.)
    };
    for i in -6..6 {
        b.quad(
            edge(i, false),
            edge(i + 1, false),
            edge(i + 1, true),
            edge(i, true),
            0x361238,
        );
    }
    for i in -4..4 {
        let curve = |j: i32| {
            let x = j as f32 / 4.;
            lip(0.09 * x, -0.158 - 0.029 * x * x, 0.005)
        };
        b.quad(
            curve(i),
            curve(i + 1),
            edge(i + 1, true) + Vec3::Z * 0.004,
            edge(i, true) + Vec3::Z * 0.004,
            0xff638d,
        );
    }

    let q =
        Quat::from_rotation_y(-0.5) * Quat::from_rotation_x(-0.63) * Quat::from_rotation_z(-0.61);
    let spec = if ice {
        vec3(-0.46, 0.496, 0.672)
    } else {
        vec3(-0.365, 0.461, 0.458)
    };
    pose.ellipsoid(b, spec, vec3(0.062, 0.116, 0.042), q, WHITE);
    let tiny = if ice {
        vec3(-0.56, 0.325, 0.653)
    } else {
        vec3(-0.478, 0.296, 0.472)
    };
    b.dot(pose.p(tiny), 0.042 * pose.scale.y, WHITE);
}

fn skate(s: f32, stride: f32, action: f32) -> Vec3 {
    vec3(
        s * (0.338 + action * 0.135),
        -0.887 + (-stride).max(0.) * 0.171,
        -0.331 * stride + 0.173,
    )
}

fn accessories(b: &mut Batch, p: &Pose, s: f32, stride: f32, form: usize, action: f32, hurt: f32) {
    let ear = vec3(0.766 * s, 0.019, 0.086);
    let axis = vec3(s * 0.81, 0.028, 0.59);
    for (from, to, r, c) in [
        (-0.134, 0.045, 0.248, RUBBER),
        (0.045, 0.114, 0.226, GOLD),
        (0.114, 0.135, 0.157, 0xff7533),
        (0.135, 0.148, 0.113, 0xffe378),
    ] {
        p.tube(b, ear + axis * from, ear + axis * to, r, c);
    }
    for a in [-0.79, 0.79] {
        let dir = vec3(-s * 0.59, 0., 0.81) * (a * 0.065) + Vec3::Y * 0.074;
        let m = ear + axis * 0.155;
        p.tube(b, m - dir, m + dir, 0.014, INK);
    }
    let punch = if form == ICE && s < 0. { action } else { 0. };
    let lift = if form == VAPOR {
        0.18 + 0.32 * action
    } else {
        0.
    };
    let wrist = vec3(
        s * (0.876 + 0.23 * lift),
        -0.40 + stride * 0.074 + lift + punch * 0.28 + hurt * 0.49,
        0.073 + 0.41 * stride + punch * 0.88,
    );
    let hand = wrist + vec3(0.087 * s, -0.039, 0.102);
    p.tube(b, vec3(0.51 * s, -0.24, 0.06), wrist, 0.084, INK);
    p.tube(b, wrist, hand, 0.137, GOLD);
    p.ball(
        b,
        hand,
        vec3(0.167, 0.15, 0.168) * (1. + 0.79 * punch),
        MINT,
    );

    let thumb = hand + vec3(-0.101 * s, 0.091, 0.069) * (1. + punch * 0.8);
    b.dot(p.p(thumb), p.scale.x * 0.086 * (1. + punch * 0.8), MINT);
    let leg = skate(s, stride, action);
    p.tube(b, vec3(s * 0.24, -0.506, -0.029), leg, 0.10, RUBBER);
    let roll = Quat::from_rotation_y(s * 0.246) * Quat::from_rotation_x(0.34 * stride);
    for (dy, r, c) in [
        (-0.072, vec3(0.235, 0.115, 0.306), MINT),
        (0., vec3(0.244, 0.169, 0.307), 0xff5d31),
    ] {
        p.ellipsoid(b, leg + roll * vec3(0., dy, 0.048), r, roll, c);
    }
    let front = leg + roll * vec3(0., 0.035, 0.331);
    p.tube(
        b,
        front - roll * Vec3::X * 0.089,
        front + roll * Vec3::X * 0.089,
        0.024,
        GOLD,
    );
}

fn accent(b: &mut Batch, p: &Pose, form: usize, t: f32, action: f32) {
    match form {
        ICE => {
            for (x, y, z, r) in [
                (0.43, 0.451, 0.688, 0.077),
                (0.53, 0.551, 0.628, 0.037),
                (-0.416, -0.363, 0.697, 0.054),
            ] {
                let point =
                    |u: f32, v: f32| p.p(vec3(x + r * u, y + r * v, z - 0.019 * u * x.signum()));
                b.tri(point(-1., 0.), point(0., 1.46), point(0., -1.46), WHITE);
                b.tri(point(1., 0.), point(0., 1.46), point(0., -1.46), 0xa4edff);
            }
            for (x, h) in [(-0.231, 0.17), (0., 0.32), (0.229, 0.206)] {
                let m = vec3(x, 0.715, -0.115);
                b.cone(
                    p.p(m),
                    p.p(m + vec3(x * 0.34, h, 0.)),
                    0.138 * p.scale.x,
                    0.,
                    0xb4fcff,
                );
            }
        }
        WATER => {
            let bubble = p.p(vec3(0.413 + 0.055 * (t * 4.).sin(), 1.157, 0.));
            b.dot(bubble, 0.078 * p.scale.y, 0x80fffa);
            for (x, y, z, r) in [
                (0.314, 0.43, 0.486, 0.062),
                (0.425, 0.36, 0.464, 0.032),
                (-0.41, -0.326, 0.535, 0.039),
            ] {
                let dot = p.p(vec3(x, y, z));
                b.dot(dot, p.scale.y * r, 0x35dfea);
                b.dot(dot + Vec3::Z * r * 0.84, p.scale.y * r * 0.44, WHITE);
            }
        }
        VAPOR => {
            for (x, y, r) in [
                (-0.53, 0.352, 0.344),
                (-0.308, 0.67, 0.329),
                (0.119, 0.725, 0.423),
                (0.51, 0.422, 0.332),
            ] {
                let dy = (t * 6. + x * 4.).sin() * 0.039;
                p.ball(
                    b,
                    vec3(x, y + dy, -0.003),
                    vec3(r, r * 0.96, r * 0.94),
                    0xffedab,
                );
            }
        }
        _ => {
            for s in [-1., 1.] {
                let m = vec3(0.484 * s, 0.487, -0.061);
                b.cone(
                    p.p(m),
                    p.p(m + vec3(0.219 * s, 0.36 + s * 0.12, 0.)),
                    p.scale.x * 0.216,
                    0.,
                    0xfe95fd,
                );
            }
            let tilt =
                Quat::from_rotation_z((t * 3.).sin() * 0.27 + 0.53) * Quat::from_rotation_x(0.22);
            let r = p.scale.x * (1.18 + 0.178 * action);
            b.ring(p.center, p.rotation * (tilt * Vec3::Y), r, 0.031, 0xffd3ff);
            for s in [-1., 1.] {
                let (a, c) = (t * 4.8 + action * 3.).sin_cos();
                let electron = p.center + p.rotation * (tilt * vec3(a, 0., c)) * r * s;
                b.dot(electron, 0.095 * p.scale.x, GOLD);
                b.glow(electron, 0.25, 0xff77ff, 0.49);
            }
        }
    }
}

fn model(b: &mut Batch, p: &Pose, form: usize, time: f32, stride: f32, action: f32, hurt: f32) {
    body(b, p, form);
    accent(b, p, form, time, action);
    for s in [-1., 1.] {
        accessories(b, p, s, stride * s, form, action, hurt);
    }
    face(b, p, form, time, hurt);
}

pub fn mascot(b: &mut Batch, center: Vec3, size: f32, time: f32) {
    let pose = Pose {
        center,
        scale: Vec3::splat(size * 0.922),
        rotation: Quat::from_rotation_y(-0.164 + (time * 1.7).sin() * 0.088)
            * Quat::from_rotation_z((time * 3.).sin() * 0.076),
    };
    model(b, &pose, WATER, time, (time * 5.).sin(), 0., 0.);
}

pub(super) fn draw(b: &mut Batch, g: &Game, f: &Frame, run: &Run) {
    let t = f.t;
    let weight = g.action.weight(t);
    let form = if g.armed || weight > 0. {
        g.action.form
    } else {
        g.form
    };
    let lane = |i| if i == form { weight } else { 0. };
    let shift = sat((t - g.changed) / 0.365);
    let morph = (shift * TAU).sin() * (1. - shift);
    let stride = (f.beat * TAU).sin();
    let wobble = ((t - g.rejected) * 47.).sin() * (1. - sat((t - g.rejected) / 0.27));
    let hue = mix(COLORS[form], 0xff3359, run.hurt);
    let squash = 0.485 * lane(WATER) + 0.055 * f.pulse + 0.14 * morph + run.hurt * 0.258;
    let jump = 1.826 * lane(VAPOR);
    let y_scale = 1.052 * (1. - squash);
    let x_scale = 1.052 * (1. + squash * 0.63 + lane(ICE) * 0.09);
    let x = 0.124 * stride + 0.109 * wobble;
    let pos = vec3(
        x,
        y_scale * 1.065 + 0.077 + stride.abs() * 0.092 + jump,
        -0.357 * lane(ICE),
    );
    let q = Quat::from_rotation_x(-0.264 - 0.078 * lane(WATER) + 0.25 * lane(VAPOR))
        * Quat::from_rotation_y(0.14 * stride + 0.233 * wobble + lane(ICE) * 0.32)
        * Quat::from_rotation_z(-0.081 * stride + run.hurt * 0.32 + lane(PLASMA) * 0.193);
    let pose = Pose {
        center: pos,
        scale: vec3(x_scale, y_scale, 1.05 + 0.48 * lane(WATER)),
        rotation: q,
    };

    // Ground contact, two tapered jets and a ring which contracts on beat.
    let center = vec3(x, 0.029, 0.1);
    let point = |i: i32, r: f32| {
        let (x, z) = (i as f32 * TAU / 24.).sin_cos();
        center + vec3(x * (1.17 - 0.17 * jump), 0., z * 0.86) * r
    };
    for i in 0..24 {
        let [a, b1, c, d] = [
            point(i, 0.62),
            point(i + 1, 0.62),
            point(i + 1, 1.),
            point(i, 1.),
        ];
        let core = 0x121130;
        b.tri(center, a, b1, core);
        b.gradient([a, b1, c], [Vec3::ZERO; 3], [core, core, 0x394b91]);
        b.gradient([a, c, d], [Vec3::ZERO; 3], [core, 0x394b91, 0x394b91]);
    }
    b.ring(vec3(0., 0.048, 0.), Vec3::Y, 1.315, 0.048, hue);
    b.ring(vec3(0., 0.049, 0.), Vec3::Y, 1.225, 0.018, WHITE);
    if let Some(n) = f.song.notes.get(g.next) {
        let k = sat((n.t - f.t) / 0.75);
        if k < 1. {
            b.ring(
                vec3(0., 0.052, 0.),
                Vec3::Y,
                1.32 + 1.46 * k,
                0.058,
                COLORS[n.lane as usize],
            );
        }
    }
    for s in [-1., 1.] {
        let foot = pose.p(skate(s, stride * s, weight) - Vec3::Y * 0.118);
        let end = vec3(0.7 * s, 0.108, 2.0 + g.pace * 1.56 + run.impact);
        let w = Vec3::X * (0.108 + 0.071 * run.impact);
        let tint = mix(hue, 0xffffff, 0.45);
        let hot = foot.lerp(end, 0.16);
        b.gradient(
            [foot - w, end, foot + w],
            [Vec3::ZERO; 3],
            [tint, hue, tint],
        );
        b.glow(hot + Vec3::Y * 0.076, 0.426, hue, 0.42);
        b.tri(foot - w * 0.5, end + Vec3::Y * 0.013, foot + w * 0.5, WHITE);

        for i in 0..5 {
            let a = (t * 2.76 + i as f32 * 0.213 + 0.253 * s).rem_euclid(1.);
            let p = foot.lerp(end, a)
                + vec3(
                    s * a * 0.52,
                    0.072 + (i as f32 + s + t).sin().abs() * 0.138,
                    0.,
                );
            b.dot(p, 0.072 * (1. - a), hue);
        }
    }
    if shift < 1. {
        b.ring(
            pos,
            vec3(0.12, 0.98, 0.1).normalize(),
            0.92 + shift * 1.31,
            0.104 * (1. - shift),
            hue,
        );
        for i in 0..12 {
            let (sx, sy) = (i as f32 * TAU / 12. + shift * 0.7).sin_cos();
            let p = pos + vec3(sx, sy * 0.56, sy * 0.61) * (0.79 + shift * 1.09);
            b.dot(p, 0.099 * (1. - shift), hue);
        }
    }
    model(b, &pose, form, t, stride, weight, run.hurt);
}
