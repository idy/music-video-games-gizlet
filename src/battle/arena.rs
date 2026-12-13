use super::*;
pub(super) struct Lens {
    eye: Vec3,
    forward: Vec3,
    right: Vec3,
    up: Vec3,
    focal: f32,
    fov: f32,
}
impl Lens {
    pub(super) fn new(f: &Frame, g: &Game) -> Self {
        let punch = g.player.power(f.t);
        let hit = g.player.hurt(f.t);
        let eye = vec3(
            0.518 * (f.t * 0.548).sin() + hit * 0.092 * (f.t * 68.).sin(),
            2.22 + 0.128 * (f.t * 0.92).sin(),
            10.34 - punch * 0.31,
        );
        let forward = (-eye).normalize();
        let right = forward.cross(Vec3::Y).normalize();
        let up = right.cross(forward);
        let fov = 47.9 - punch * 0.44;
        Self {
            eye,
            forward,
            right,
            up,
            fov,
            focal: 240. / (fov * PI / 360.).tan(),
        }
    }
    // Pin the rhythm deck to the logical viewport while the stage sways.
    pub(super) fn at(&self, x: f32, y: f32, depth: f32) -> Vec3 {
        self.eye
            + (self.forward + (self.right * (x - 320.) + self.up * (240. - y)) / self.focal) * depth
    }
}

struct Lighting {
    zenith: u32,
    edge: u32,
    moon: u32,
    lights: u32,
}

impl Lighting {
    fn new(seed: u32) -> Self {
        let (zenith, edge, moon, lights) = match seed % 7 {
            0 => (0x090f36, 0x3c79ce, 0x2553a1, 0xb080ff),
            1 => (0x1a0b38, 0xfc8158, 0xa83873, 0xffb260),
            2 => (0x0b1032, 0x167983, 0x1d697b, 0x57e9de),
            3 => (0x0b0730, 0x8e3fc1, 0x7047b3, 0xe9adff),
            4 => (0x180e34, 0xb14360, 0x983a68, 0xf797ac),
            5 => (0x0b0e36, 0x3374ac, 0x646bb6, 0x99e0ff),
            _ => (0x141531, 0x9758ae, 0x6852a7, 0xffcb78),
        };
        Self {
            zenith,
            edge,
            moon,
            lights,
        }
    }

    fn stars(&self, b: &mut Batch, f: &Frame, seed: u32) {
        b.sky(self.zenith, self.edge);
        for i in 0..136 {
            let n = noise(seed ^ i);
            let x = (n % 3901) as f32 * 0.01 - 19.5;
            let y = ((n / 4096) % 1081) as f32 * 0.01 - 1.47;
            let life = (f.t * 1.19 + i as f32 * 2.375).sin();
            let star = vec3(x + 0.294 * (f.t * 0.12).sin(), y, -13. - (n % 15) as f32);
            let s = 0.024 + 0.012 * life + (n % 5) as f32 * 0.008;
            let u = Vec3::X * s;
            let v = Vec3::Y * s;
            let color = mix(self.lights, WHITE, 0.62 + 0.34 * life);
            b.quad(star - u, star + v, star + u, star - v, color);
            if n.is_multiple_of(7) {
                b.quad(
                    star - u * 0.71,
                    star + v * 2.96,
                    star + u * 0.71,
                    star - v * 2.96,
                    WHITE,
                );
                b.glow(star, 0.297, color, 0.647);
            }
        }
        let s = if seed & 8 == 0 { -1. } else { 1. };
        let offset = ((seed >> 8) & 0xff) as f32 / 255.;
        let moon = vec3(
            s * (9.12 + offset * 1.77),
            5.46 + 0.64 * (f.t * 0.148).sin(),
            -18.,
        );
        let r = 5.3 + 1.07 * offset;
        self.globe::<36>(b, moon, r);
        let axis = Quat::from_rotation_z((0.151 + offset * 0.244) * s)
            * Quat::from_rotation_x(0.458)
            * Vec3::Y;
        b.ring(
            moon,
            axis,
            r * 1.41,
            0.307,
            mix(self.lights, self.zenith, 0.399),
        );
        b.ring(moon, axis, r * 1.51, 0.087, self.lights);
        self.globe::<16>(b, vec3(-s * 6.74, 4.22, -12.31), 1.109);
    }

    fn globe<const N: usize>(&self, b: &mut Batch, center: Vec3, r: f32) {
        // The terminator and cloud bands are shaded per vertex to keep the
        // planets soft behind the active instruments.
        let front = (vec3(0., 2.22, 10.) - center).normalize();
        let x = Vec3::Y.cross(front).normalize();
        let y = front.cross(x);
        let arc: [(f32, f32); N] = std::array::from_fn(|j| (j as f32 * TAU / N as f32).sin_cos());
        let vertices = (0..=9).flat_map(|i| {
            let (v, z) = (i as f32 * PI / 18.).sin_cos();
            let row = arc.map(|(u, w)| {
                let n = (x * u + y * w) * v + front * z;
                let tint =
                    sat(n.x * (-center.x.signum()) * 0.617 + n.y * 0.521 + n.z * 0.296 + 0.21);
                let col = mix(self.zenith, self.moon, 0.149 + tint * 0.779);
                let band = ((w * 0.95 + u * 0.308) * v * 15.43).sin();
                let glow = (1. - z).powi(3) * 0.764 * tint + 0.038 * (band + 1.) * tint;
                (center + n * r, Vec3::ZERO, mix(col, self.lights, glow))
            });
            row.into_iter().chain([row[0]])
        });
        b.grid(N + 1, 10, vertices);
        b.glow(center, r * 1.49, self.lights, 0.225);
    }

    fn rigging(&self, b: &mut Batch, f: &Frame) {
        for s in [-1., 1.] {
            let side = if s < 0. { MINT } else { PINK };
            for i in 0..4 {
                let k = i as f32;
                let base = vec3(s * (5.41 + 2.31 * k), -1.25, -6.35);
                let far = base + vec3(3.61 * (f.t * 0.715 + k).sin(), 8., -2.);
                let a = Vec3::X * 0.107;
                let d = Vec3::X * 0.476;
                let tint = mix(self.edge, side, 0.159 + f.pulse * 0.131);
                let top = mix(self.zenith, side, 0.056);
                b.gradient(
                    [base - a, base + a, far + d],
                    [Vec3::ZERO; 3],
                    [tint, tint, top],
                );
                b.gradient(
                    [base - a, far + d, far - d],
                    [Vec3::ZERO; 3],
                    [tint, top, top],
                );
            }
            // Radial equalizer rising behind the pilots.
            for i in 0..25 {
                let k = i as f32;
                let x = 0.217 + k * 0.435;
                let d = vec3(s * x, -1.4, -4.46 + 0.035 * x * x);
                let amp = 0.57
                    + 0.27 * (f.beat * PI * 0.72 + k * 0.71).sin()
                    + 0.16 * (k * 8.31 + f.t * 2.).sin();
                let p = d + Vec3::Y * (1.12 + amp * (1.15 + 1.061 * f.pulse));
                let w = Vec3::X * 0.139;
                let c = mix(self.lights, side, 0.591);
                b.gradient(
                    [d - w, d + w, p + w],
                    [Vec3::ZERO; 3],
                    [INK, INK, mix(INK, c, 0.592)],
                );
                b.gradient(
                    [d - w, p + w, p - w],
                    [Vec3::ZERO; 3],
                    [INK, mix(INK, c, 0.592), mix(INK, c, 0.592)],
                );
                b.quad(
                    p - w,
                    p + w,
                    p + w + Vec3::Y * 0.063,
                    p - w + Vec3::Y * 0.063,
                    c,
                );
            }
        }
        // The turntable extends to the sides on wider displays.
        let at = |x, y, z| vec3(x, y, z);
        let [a, c, d, e] = [
            at(-36., -2.729, -15.),
            at(36., -2.729, -15.),
            at(36., -2.729, 7.),
            at(-36., -2.729, 7.),
        ];
        let far = mix(INK, self.edge, 0.397);
        b.gradient([a, c, d], [Vec3::ZERO; 3], [far, far, 0x100f27]);
        b.gradient([a, d, e], [Vec3::ZERO; 3], [far, 0x100f27, 0x100f27]);
        for i in 0..6 {
            let r = 5.813 + i as f32 * 0.546;
            b.ring(
                Vec3::Y * (-2.714),
                Vec3::Y,
                r,
                if i % 2 == 0 { 0.047 } else { 0.132 },
                mix(0x13132e, self.lights, 0.243),
            );
        }
        for s in [-1., 1.] {
            let c = if s < 0. { MINT } else { PINK };
            for i in 0..11 {
                let angle = i as f32 * 0.255 + 0.22;
                let (x, z) = angle.sin_cos();
                let p = vec3(s * x * 7.57, -2.411, 2.76 * z - 1.27);
                let w = Vec3::X * 0.077;
                let head = p + Vec3::Y * 0.552;
                b.quad(p - w, p + w, head + w, head - w, INK);
                let x = Vec3::X * 0.122;
                let y = Vec3::Y * 0.122;
                b.quad(head - x, head + y, head + x, head - y, c);
                b.glow(p + Vec3::Y * 0.586, 0.446, c, 0.51);
            }
        }
        for i in 0..3 {
            let y = -0.626 - i as f32 * 0.224;
            b.ring(
                Vec3::Y * y,
                Vec3::Y,
                7.74 + i as f32 * 0.46,
                0.043,
                self.lights,
            );
        }
    }
}

fn stage(b: &mut Batch, player: bool, pulse: f32, combo: u32, surge: f32) {
    let s = if player { -1. } else { 1. };
    let c = if player { MINT } else { PINK };
    let base = vec3(s * 3.758, 0., 0.);
    for (from, to, r, u, paint) in [
        (-1.189, -0.442, 0.897, 1.593, 0x2f3864),
        (-0.442, -0.31, 1.593, 1.679, c),
        (-0.31, -0.109, 1.679, 1.713, INK),
        (-0.109, -0.039, 1.713, 1.691, 0xacb3dc),
        (-0.039, 0., 1.691, 1.68, 0x252453),
    ] {
        b.cone(base + Vec3::Y * from, base + Vec3::Y * to, r, u, paint);
    }
    let p = base + Vec3::Y * 0.021;
    for i in 0..22 {
        let dot = |j: i32| {
            let (x, z) = (j as f32 * TAU / 22.).sin_cos();
            p + vec3(x * 1.023, 0., z * 0.849)
        };
        b.gradient(
            [p, dot(i), dot(i + 1)],
            [Vec3::ZERO; 3],
            [0x060929, 0x2c3057, 0x2c3057],
        );
    }
    b.ring(
        base + Vec3::Y * 0.011,
        Vec3::Y,
        1.498,
        0.043 + 0.026 * pulse,
        c,
    );
    b.ring(base + Vec3::Y * 0.014, Vec3::Y, 1.159, 0.021, c);
    b.glow(base + vec3(0., 0.05, 1.57), 0.581, c, 0.29 + 0.417 * pulse);
    // Eight LED cells fill toward the crystal. A completed row discharges
    // through the edge of the platform and into both drivers of the suit.
    if surge > 0. {
        let r = 1.519 + (1. - surge) * 0.857;
        b.ring(base + Vec3::Y * 0.039, Vec3::Y, r, 0.104 * surge, GOLD);
        for j in 0..18 {
            let (x, z) = (j as f32 * TAU / 18.).sin_cos();
            let dir = vec3(x, 0., z);
            let rim = vec3(z, 0., -x) * 0.079 * surge;
            let p = base + dir * (r - 0.041) + Vec3::Y * 0.061;
            let tip = base + dir * (r + 0.331) + Vec3::Y * (0.244 + 0.526 * (1. - surge));
            b.gradient([p - rim, p + rim, tip], [Vec3::ZERO; 3], [WHITE, GOLD, c]);
        }
    }
    for i in 0..8 {
        let x = -s * (i as f32 * 0.329 - 1.151);
        let filled = combo % 8 > i;
        let paint = mix(if filled { c } else { 0x485579 }, GOLD, surge);
        let p = base + vec3(x.sin() * 1.719, -0.195, x.cos() * 1.719);
        b.cube(
            p,
            vec3(0.311, 0.081, 0.031),
            Quat::from_rotation_y(x),
            paint,
        );
    }
}

fn speaker(b: &mut Batch, player: bool, beat: f32) {
    let sign = if player { -1. } else { 1. };
    let c = if player { MINT } else { PINK };
    let center = vec3(sign * 4.093, -1.611, 1.519);
    let q = Quat::from_rotation_y(-sign * 0.201) * Quat::from_rotation_x(-0.166);
    let normal = q * Vec3::Z;
    let p = |x, y, z| center + q * vec3(x, y, z);
    b.cube(p(0., 0., -0.288), vec3(1.91, 2.21, 0.756), q, 0x1e2249);
    b.cube(p(0., 0., 0.02), vec3(1.796, 2.084, 0.175), q, 0x343359);
    for s in [-1., 1.] {
        for y in [-0.893, 0.896] {
            b.dot(p(s * 0.791, y, 0.119), 0.054, 0xabb3d6);
        }
        b.cube(
            p(s * 0.934, 0., -0.192),
            vec3(0.055, 1.898, 0.339),
            q,
            0x606688,
        );
        b.cube(
            p(s * 0.945, -0.546, -0.164),
            vec3(0.069, 0.446, 0.406),
            q,
            c,
        );
    }
    for (z, r, w, color) in [
        (0.14, 0.816, 0.154, 0x0f132d),
        (0.161, 0.697, 0.046, c),
        (0.198, 0.593, 0.153, 0x151530),
        (0.207, 0.465, 0.114, 0x4c4c73),
        (0.24, 0.379, 0.106, 0x191937),
        (0.277, 0.252, 0.047, c),
    ] {
        b.ring(p(0., 0., z), normal, r + 0.029 * beat, w, color);
    }
    b.cone(
        p(0., 0., 0.11),
        p(0., 0., 0.311 + beat * 0.118),
        0.282,
        0.189,
        0x555779,
    );
    b.orb(
        p(0., 0., 0.363 + beat * 0.084),
        vec3(0.201, 0.201, 0.108),
        q,
        0x1e224a,
    );
    b.glow(p(0., 0., 0.587), 0.59, c, 0.228 + 0.347 * beat);
    for i in 0..8 {
        let x = i as f32 * 0.199 - 0.694;
        let lit = (i as f32) < 3. + beat * 5.;
        b.cube(
            p(x, -0.937, 0.117),
            vec3(0.137, 0.062, 0.035),
            q,
            if lit { c } else { 0x16182d },
        );
    }
}

fn crystal(b: &mut Batch, g: &Game, f: &Frame, run: &Run) -> Vec3 {
    let finish = g.finale(f);
    let player = g.player.power(f.t - 0.088);
    let rival = g.rival.power(f.t - 0.088);
    let boost = player.max(rival);
    let x = 0.516 * (g.shown_ratio - 0.5) - finish * if g.won(run) { 1.224 } else { -1.224 };
    let center = vec3(x, 1.807 + 0.074 * (f.t * 3.37).sin(), 0.226);
    let color = if finish > 0.47 {
        GOLD
    } else if boost < 0.1 {
        0x9a9aff
    } else if player >= rival {
        MINT
    } else {
        PINK
    };
    let clash = player.min(rival);
    let size = 0.688 + 0.081 * boost + 0.043 * f.pulse + 0.067 * clash;
    let aura = (1. - ease((f.t - g.lead_time) / 0.36)) * boost;
    if aura > 0. {
        b.glow(center + Vec3::Z * 0.731, 1.434, GOLD, aura * 0.44);
    }
    let tip = center + Vec3::Y * size;
    let foot = center - Vec3::Y * size;
    let equator = |i: i32| {
        let (x, z) = (i as f32 * TAU / 7. + f.t * 1.6).sin_cos();
        center + vec3(x, 0.119, z) * size * 0.627
    };
    for i in 0..7 {
        let (a, d) = (equator(i), equator(i + 1));
        let hue = mix(
            color,
            if (a + d).x < 2. * center.x {
                MINT
            } else {
                PINK
            },
            clash,
        );
        let tint = if i % 2 == 0 {
            hue
        } else {
            mix(hue, 0x5958de, 0.419)
        };
        b.gradient(
            [a, d, tip],
            [Vec3::ZERO; 3],
            [tint, mix(tint, WHITE, 0.61), WHITE],
        );
        b.gradient(
            [a, d, foot],
            [Vec3::ZERO; 3],
            [mix(tint, INK, 0.419), tint, mix(tint, WHITE, 0.42)],
        );
    }
    // A rotating gold cage frames the focus of the duel.
    for j in 0..3 {
        let a = j as f32 * TAU / 3. + f.t * 0.372;
        let point = |v: f32, r: f32| center + vec3((a + v).cos(), (a + v).sin(), -0.153) * size * r;
        for i in 0..9 {
            let v = i as f32 * 0.146;
            b.quad(
                point(v, 1.441),
                point(v, 1.463),
                point(v + 0.147, 1.463),
                point(v + 0.147, 1.441),
                GOLD,
            );
        }
        b.dot(point(0., 1.452), 0.061, GOLD);
    }
    b.ring(
        center,
        Vec3::Z,
        size * 1.28,
        0.026,
        mix(color, WHITE, 0.457),
    );
    for i in 0..12 {
        let a = i as f32 * TAU / 12. + 0.235 * f.t;
        let (x, y) = a.sin_cos();
        let p = center + vec3(x, y, 0.) * (size * 1.352);
        b.tri(
            p + vec3(y, -x, 0.) * 0.051,
            p - vec3(y, -x, 0.) * 0.051,
            p + vec3(x, y, 0.) * 0.088,
            GOLD,
        );
    }
    b.glow(
        center + Vec3::Z * 0.523,
        size * 1.901,
        color,
        0.382 + boost * 0.28,
    );
    for (strike, hue) in [(g.player, MINT), (g.rival, PINK)] {
        let age = f.t - strike.time - 0.077;
        if strike.grade == Grade::Miss || !(0.0..0.367).contains(&age) {
            continue;
        }
        let u = age / 0.367;
        let ring = center + Vec3::Z * 0.086;
        b.ring(ring, Vec3::Z, 0.423 + u * 1.173, 0.063 * (1. - u), hue);
        for i in 0..17 {
            let k = i as f32;
            let a = k * 2.47 + age + if hue == PINK { 0.476 } else { 0. };
            let (x, y) = a.sin_cos();
            let v = vec3(x, y * 0.816, (k * 1.73).sin() * 0.691);
            let p = center + v * (0.621 + u * (1.33 + 0.47 * (k * 3.233).cos()))
                - Vec3::Y * u * u * 0.536;
            let w = vec3(y, -x, 0.) * (1. - u) * 0.043;
            b.tri(p - w, p + w, p + v * 0.385, hue);
            if i % 3 == 0 {
                b.dot(p, 0.056 * (1. - u), WHITE);
                b.glow(p, 0.243, hue, 0.91 * (1. - u));
            }
        }
    }
    center
}

pub(super) fn draw(b: &mut Batch, g: &Game, f: &Frame, run: &Run, lens: &Lens) {
    b.camera(lens.eye, Vec3::ZERO, lens.fov);
    let lighting = Lighting::new(g.seed);
    lighting.stars(b, f, g.seed);
    lighting.rigging(b, f);
    let target = crystal(b, g, f, run);
    let finish = g.finale(f);
    if finish > 0. {
        for j in 0..53 {
            let n = noise(g.seed.wrapping_add(j));
            let x = (n % 1200) as f32 * 0.01 - 6.;
            let u = (f.t * 0.526 + (n % 99) as f32 * 0.01).fract();
            let p = vec3(
                x + 0.37 * (f.t * 4.59 + j as f32).sin(),
                3.679 - 4.6 * u,
                (n % 15) as f32 * 0.071,
            );
            let q = Quat::from_rotation_y(f.t * 9.7 + j as f32)
                * Quat::from_rotation_z(f.t * 7.71 + j as f32);
            let h = q * Vec3::Y * 0.077 * finish;
            let w = q * Vec3::X * 0.042 * finish;
            b.quad(
                p - h - w,
                p + h - w,
                p + h + w,
                p - h + w,
                [GOLD, MINT, WHITE, PINK][j as usize % 4],
            );
        }
    }
    for player in [true, false] {
        let performance = g.gestures[usize::from(!player)];
        let champion = if player { run.combo } else { g.streak };
        let surge = performance.bloom(f.t);
        stage(b, player, f.pulse, champion, surge);
        speaker(b, player, f.pulse.max(surge));
        pilot::draw(b, player, g, f, run, target);
    }
}
