use super::*;

struct Light {
    cues: Cues,
    t: f32,
    beat: f32,
    pulse: f32,
    energy: f32,
    night: f32,
    solo: f32,
    sunlight: f32,
    spark: f32,
    final_bow: f32,
}

impl Light {
    fn new(f: &Frame, game: &Game) -> Self {
        let t = f.t;
        let cues = game.routine.cues(t);
        let night = night(cues.lyrics);
        let solo = solo(cues.lyrics);
        let spark = passage(cues.dawn, 106.70, 106.91, 107.22, 109.86);
        let final_bow = smooth((cues.bow - 131.88) / 1.12);
        let sunlight = smooth((cues.dawn - 105.56) / 1.28);
        let energy = if game.routine.catalog {
            0.34 + 0.66 * fade(t - game.accent, 1.63) * smooth((t - game.accent) / 0.09)
        } else if chorus(t) || (FEVER..LAST_CHORUS).contains(&t) {
            1.0
        } else {
            0.34
        };
        Self {
            cues,
            t,
            beat: f.beat,
            pulse: f.pulse * (1.0 - night) * (1.0 - final_bow),
            energy,
            night,
            solo,
            sunlight,
            spark,
            final_bow,
        }
    }

    fn tint(&self, normal: u32, moon: u32, sunrise: u32) -> u32 {
        mix(mix(normal, moon, self.night), sunrise, self.sunlight)
    }
}

impl Game {
    pub(super) fn stage(&self, f: &Frame, b: &mut Batch, run: &Run) {
        let light = Light::new(f, self);
        let t = f.t;
        let dark = light.night;
        let finale = light.final_bow;
        let opening = 1.0 - smooth((light.cues.intro - 1.9) / 4.3);
        let swing = (f.beat * PI / 8.0).sin();
        let push = 0.075 * run.impact - 0.092 * run.hurt;
        let jump = passage(f.t - self.jump, 0.0, 0.123, 0.214, 0.37);
        let eye = vec3(
            0.34 * swing * light.energy * (1.0 - dark) * (1.0 - finale)
                + 0.49 * opening
                + 0.52 * dark
                + 0.36 * light.solo,
            1.86 - 0.76 * dark - 0.19 * finale + 0.052 * light.energy * swing,
            5.76 - push - 0.035 * light.pulse - 0.36 * opening + 0.65 * dark + 0.28 * light.solo
                - 0.28 * light.spark
                - 0.37 * finale
                + 0.135 * jump,
        );
        b.camera(
            eye,
            vec3(
                0.11 * dark,
                0.934 + 0.395 * dark + 0.056 * finale + 0.093 * jump,
                0.0,
            ),
            43.0,
        );
        let sky = light.tint(0x131352, 0x050d2b, 0x4b74ce);
        let far = light.tint(0x677cdc, 0x123762, 0xffb078);
        b.sky(sky, far);
        horizon(b, &light);
        theater(b, &light);
        let hottest = self
            .hit
            .into_iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap();
        ice(b, &light, COLORS[hottest.0], fade(t - hottest.1, 0.43));
        if !self.routine.catalog {
            shooting_star(b, &light);
            self.wishes(b, t);
        }
        celebration(b, &light);
    }

    // Each tap in the instrumental break lights one more star. The stars
    // spiral up and fly apart as the chorus brings the troupe back.
    fn wishes(&self, b: &mut Batch, t: f32) {
        if !(FEVER..LAST_CHORUS + 0.93).contains(&t) {
            return;
        }
        let burst = smooth((t - LAST_CHORUS) / 0.93);
        let lift = smooth((t - FEVER) / (LAST_CHORUS - FEVER));
        for i in 0..self.frenzy.min(40) {
            let k = i as f32;
            let a = 2.40 * k + 1.75 * (t - FEVER);
            let r = 0.84 + 0.12 * (k * 3.56).cos() + 0.72 * (1.0 - lift) + 2.41 * burst;
            let h = 0.26
                + (k * 0.493).fract() * (0.83 + 1.33 * lift)
                + 0.14 * (a * 2.0).sin()
                + 0.78 * burst;
            let at = vec3(a.cos() * r, h, a.sin() * r);
            let tint = if i % 3 == 0 { 0x9be4ff } else { 0xffd491 };
            let light = (0.7 + 0.3 * (k * 0.64 + t * 3.25).cos()) * (1.0 - burst);
            glint(b, at, 0.071 * light, tint);
            b.glow(at, 0.266, tint, 0.42 * light);
        }
    }

    pub(super) fn bursts(&self, b: &mut Batch, t: f32, contacts: sculpt::Contacts) {
        for (i, at) in self.hit.iter().copied().enumerate() {
            let u = (t - at) / 0.38;
            if !(0.0..1.0).contains(&u) {
                continue;
            }
            let color = COLORS[i];

            let r = 1.0 - (1.0 - u).powi(2);
            let perfect = self.perfect[i];
            let power = if perfect { 1.0 } else { 0.72 };
            if i == 0 || i == 3 {
                let center = contacts.shoes[i / 3].with_y(0.035);
                b.ring(
                    center,
                    Vec3::Y,
                    0.17 + 0.82 * power * r,
                    0.076 * (1.0 - u),
                    color,
                );
                b.glow(center, 0.72, color, 0.62 * (1.0 - u));
                // Ice crystals jump out in a shallow, six-pointed fan.
                for m in 0..6 {
                    let a = TAU * m as f32 / 6.0;
                    let d = vec3(a.cos(), 0., a.sin());
                    let w = d.cross(Vec3::Y) * 0.055 * (1.0 - u);
                    let stem = center + d * (0.16 + 0.38 * r);
                    let tip = center + d * (0.41 + 0.72 * r) + Vec3::Y * 0.15 * power * (1. - u);
                    b.tri(stem - w, stem + w, tip, mix(color, 0xefffff, 0.39));
                }
                for k in 0..8 {
                    let a = k as f32 * TAU / 8.0;
                    let p = center
                        + vec3(
                            a.cos() * r,
                            r * (1.0 - r) * (1.0 + a.cos().abs()),
                            a.sin() * r,
                        ) * power;
                    glint(
                        b,
                        p,
                        0.083 * (1.0 - u),
                        if k % 2 == 0 { 0xffffff } else { color },
                    );
                }
            } else if i == 1 {
                // Each wing pulls its own pair of tapered streamers.
                for (wing, side) in contacts.wings.into_iter().zip([-1., 1.]) {
                    b.glow(wing, 0.49, color, 0.75 * (1.0 - u));
                    for j in 0..2 {
                        let edge = |k: usize| {
                            let v = k as f32 / 10.;
                            let turn = 2.36 * v;
                            let ext = 0.24 + j as f32 * 0.17;
                            let tip = wing
                                + vec3(
                                    side * (0.04 + ext * turn.sin() + 0.19 * u),
                                    -0.038 - (0.41 + 0.21 * r) * v * v - 0.22 * v,
                                    -1.36 * v,
                                );
                            let w = Vec3::X * (0.043 * power * (1. - u) * (PI * v).sin());
                            (tip - w, tip + w)
                        };
                        let mut prev = edge(0);
                        for k in 1..=10 {
                            let end = edge(k);
                            b.quad(
                                prev.0,
                                prev.1,
                                end.1,
                                end.0,
                                if j == 0 { 0xffe0fb } else { color },
                            );
                            prev = end;
                        }
                    }
                    glint(
                        b,
                        wing + vec3(0.11 * side, 0.085 + r * 0.16, 0.04),
                        0.154 * (1. - u),
                        0xffe7f6,
                    );
                }
            } else if (t - self.duet).abs() > 0.36 {
                let origin = contacts.chest;
                let pulse = passage(u, 0.0, 0.107, 0.201, 0.86);
                b.glow(origin, 0.353 * power, color, 0.69 * pulse);
                glint(b, origin + Vec3::Z * 0.042, 0.181 * pulse, 0xfff9be);
                for j in 0..8 {
                    let a = (j as f32 + 0.5) * TAU / 8.0;
                    let dir = vec3(a.cos(), a.sin() * 0.83, 0.);
                    let root = origin + dir * (0.075 + 0.40 * r);
                    let tip = root + dir * (0.184 * power * pulse);
                    let w = dir.cross(Vec3::Z) * (0.031 * pulse);
                    let c = if j % 2 == 0 { 0xffe077 } else { 0xffaa46 };
                    b.tri(root - w, root + w, tip, c);
                    if perfect && j % 2 == 0 {
                        glint(b, tip, 0.076 * pulse, 0xfffcdb);
                    }
                }
            }
        }

        let curtain = self.routine.curtain;
        let launch = self
            .jump
            .max(self.duet)
            .max(if t >= curtain { curtain } else { NEVER });
        let u = (t - launch) / 0.75;
        if (0.0..1.0).contains(&u) {
            b.ring(
                vec3(0.0, 0.044, 0.0),
                Vec3::Y,
                0.46 + 1.9 * u,
                0.081 * (1.0 - u),
                0xfff6a1,
            );
            for i in 0..38 {
                let a = TAU * i as f32 / 38.0;
                let p = vec3(1.45 * a.cos(), 1.23 + 0.74 * a.sin(), -0.82)
                    + vec3(a.cos() * 0.71, 0.36 + 0.74 * (i % 3) as f32 - u * 2.2, 0.66) * u;
                b.cube(
                    p,
                    vec3(0.08, 0.17, 0.015) * (1.0 - u),
                    Quat::from_rotation_z(9.0 * u + a) * Quat::from_rotation_y(11.0 * u + 5.0 * a),
                    COLORS[i % 4],
                );
            }
        }
    }
}

// Four-point specular sparkles. Drawing two diamonds keeps the cost low
// enough to use the same shape for distant stars and for the hit spray.
fn glint(b: &mut Batch, at: Vec3, r: f32, c: u32) {
    let x = Vec3::X * r;
    let y = Vec3::Y * r * 1.26;
    b.quad(at + x, at + y * 0.17, at - x, at - y * 0.17, c);
    b.quad(at + y, at + x * 0.23, at - y, at - x * 0.23, c);
}

fn horizon(b: &mut Batch, l: &Light) {
    let sky = l.tint(0x1a105b, 0x030a27, 0x4377cb);
    let low = l.tint(0xf396d7, 0x227c9b, 0xffbf79);
    let glow = l.tint(0x8063d7, 0x123059, 0xffedc0);
    for (y1, y2, c1, c2) in [
        (-1.5, 0.68, low, glow),
        (0.68, 4.1, glow, sky),
        (4.1, 16.0, sky, sky),
    ] {
        wash(
            b,
            [
                vec3(-26.0, y1, -12.5),
                vec3(26.0, y1, -12.5),
                vec3(26.0, y2, -12.5),
                vec3(-26.0, y2, -12.5),
            ],
            [c1, c1, c2, c2],
        );
    }
    // All four points of a vertical ribbon share the same wave and hue.
    let column = |x: f32| {
        let wave = (0.69 * x - 0.18 * l.t).sin();
        let y = 1.96 + wave * 0.55 + (x * 0.31 + l.t * 0.29).cos() * 0.51;
        let a = (x * 0.719 + 0.51 * l.t).cos() * 0.5 + 0.5;
        let tint = l.tint(
            mix(0x765ef6, 0x83faef, a),
            mix(0x344b90, 0x3fb7b1, a),
            0xfff3cc,
        );
        let seam = mix(tint, sky, 0.11 + 0.15 * (l.t + x * 2.153).sin());
        [(0., 0.), (0.087, 0.84), (0.35, 0.42), (1., 0.)].map(|(h, w)| {
            let shift = 1.35 * h + h * h * 0.4;
            let point = vec3(x + shift, y + h * (1.64 + 0.65 * wave), -10.3);
            let sky_at = mix(glow, sky, (point.y - 0.52) / 3.08);
            (point, mix(sky_at, seam, w))
        })
    };
    for i in -28..28 {
        let x = i as f32 * 0.52;
        let left = column(x);
        let right = column(x + 0.52);
        for k in 1..4 {
            let corners = [left[k - 1], right[k - 1], right[k], left[k]];
            wash(b, corners.map(|v| v.0), corners.map(|v| v.1));
        }
    }
    for i in 0..93 {
        let seed = i as f32;
        let x = (0.801 * seed + 13.0).sin() * 8.4;
        let y = (seed * 1.317).rem_euclid(6.5) + 0.22;
        let p = vec3(x, y, -9.85);
        let flicker = (seed * 5.22 + l.t * 1.57).sin().abs();
        let r = (0.021 + 0.049 * flicker) * (1.0 - 0.4 * l.sunlight);
        let c = mix(0x7798dd, 0xfffae8, flicker);
        if i % 3 == 0 {
            glint(b, p, r * 1.8, c);
        } else {
            b.quad(
                p + Vec3::Y * r,
                p + Vec3::X * r,
                p - Vec3::Y * r,
                p - Vec3::X * r,
                c,
            );
        }
    }
    if l.sunlight > 0.0 {
        let center = vec3(-2.99, 0.39 + 1.92 * l.sunlight, -9.2);
        let start = 0.86 * l.sunlight;
        let ray = |a: f32, r: f32| center + vec3(a.cos(), a.sin(), 0.0) * r;
        for i in 0..48 {
            let a = i as f32 * TAU / 48.0;
            let z = a + TAU / 48.0;
            b.tri(center, ray(a, start), ray(z, start), 0xfffbe1);
        }
        b.glow(
            center + Vec3::Z * 0.05,
            2.64,
            0xffb65c,
            0.74 + 0.26 * l.spark,
        );
    }
    // A chain of faceted, snow-dusted peaks and their shaded foothills.
    for row in 0..2 {
        let near = row == 1;
        let tip = l.tint(
            if near { 0x72b8fa } else { 0xabb8fc },
            if near { 0x15516b } else { 0x387997 },
            if near { 0xee999e } else { 0xffbc91 },
        );
        let side = l.tint(0x453b9d, 0x102447, 0x9364a4);
        let snow = l.tint(0xe9f9ff, 0x4e97ac, 0xffebc3);
        for i in -9..=9 {
            let x = i as f32 * 1.48 + row as f32 * 0.43;
            let z = if near { -6.35 } else { -8.44 };
            let a = vec3(x - 1.32, -0.76, z);
            let end = vec3(x + 1.57, -0.76, z);
            let ridge = vec3(x + 0.17, -0.75, z + 0.53);
            let peak = vec3(
                x + 0.32 * (x * 7.06).cos(),
                (if near { 0.09 } else { 0.48 }) + 1.09 * (x * 1.377).sin().abs(),
                z + 0.26,
            );
            let left = peak.lerp(a, 0.38);
            let edge = peak.lerp(ridge, 0.18);
            let right = peak.lerp(end, 0.32);
            wash(b, [a, left, edge, ridge], [side, tip, tip, side]);
            b.tri(peak, left, edge, snow);
            b.tri(peak, edge, right, mix(tip, snow, 0.43));
            wash(
                b,
                [ridge, edge, right, end],
                [side, mix(side, tip, 0.24), side, side],
            );
        }
    }
    let sea = l.tint(0x392e78, 0x07152f, 0x955984);
    let back = l.tint(0x7499e8, 0x204d70, 0xe7ab9e);
    wash(
        b,
        [
            vec3(-20.0, -0.74, -7.6),
            vec3(20.0, -0.74, -7.6),
            vec3(20.0, -0.74, 4.0),
            vec3(-20.0, -0.74, 4.0),
        ],
        [back, back, sea, sea],
    );
}

fn theater(b: &mut Batch, l: &Light) {
    let moon = l.night;
    let shade = passage(l.cues.lyrics, 94.45, 96.88, 105.67, 106.90)
        .max(smooth((l.cues.bow - 126.68) / 2.37));
    let center = vec3(0.0, 0.34 - 3.41 * shade, -2.93);
    let color = l.tint(0x80f4ff, 0x29476e, 0xfffbda);
    if shade < 0.99 {
        b.ring(
            center,
            Vec3::Z,
            2.20,
            0.147,
            l.tint(0x34388d, 0x112345, 0xcc6785),
        );
        for i in [-1.0_f32, 1.0] {
            b.ring(
                center + Vec3::Z * 0.018,
                Vec3::Z,
                2.20 + i * 0.087,
                0.029,
                color,
            );
        }
        for i in 0..33 {
            let angle = i as f32 * PI / 32.0;
            let p = center + vec3(angle.cos() * 2.2, angle.sin() * 2.2, 0.026);
            let k = 0.5 + 0.5 * (angle * 16.0 - l.beat * 1.57).sin();
            let c = mix(0x87c8ff, 0xffe4a3, k);
            glint(b, p, 0.036 + 0.033 * k, c);
            if k > 0.54 {
                b.glow(p, 0.24, c, (0.42 + 0.4 * l.pulse) * k * (1.0 - shade));
            }
        }
    }
    for s in [-1.0_f32, 1.0] {
        for (i, (x, z, h, r)) in [
            (2.01, -2.48, 0.96, 0.32),
            (2.38, -2.73, 1.51, 0.44),
            (2.81, -2.56, 2.13, 0.37),
            (3.29, -2.21, 1.59, 0.53),
            (3.95, -1.83, 2.29, 0.53),
            (4.89, -2.35, 1.73, 0.61),
            (5.3, -2.46, 2.12, 0.56),
        ]
        .into_iter()
        .enumerate()
        {
            let base = vec3(s * x, -0.74, z);
            let cap = base + vec3(s * 0.22, h * (1.0 - 0.69 * moon) + 0.39, 0.0);
            let top = cap + vec3(s * 0.25, 0.58, 0.0);
            let tip = l.tint(
                if i % 2 == 0 { 0x7cd0ff } else { 0x97b6fe },
                0x235774,
                if i % 2 == 0 { 0xffc487 } else { 0xffb2ad },
            );
            let root = l.tint(0x423388, 0x0a1838, 0xa66195);
            let c = l.tint(0xefffff, 0x438eae, 0xffffdc);
            let dir = |j: usize| {
                let a = j as f32 * TAU / 6.0;
                vec3(a.cos(), 0.0, a.sin()) * r
            };
            for j in 0..4 {
                let p = dir(j);
                let q = dir(j + 1);
                let edge = mix(tip, c, [0.26, 0.04, 0.71, 0.2][j]);
                let foot = mix(root, tip, [0.05, 0.41, 0.13, 0.24][j]);
                wash(
                    b,
                    [base + p, base + q, cap + q, cap + p],
                    [foot, root, tip, edge],
                );
                b.gradient([cap + p, cap + q, top], [Vec3::ZERO; 3], [edge, tip, c]);
                if j == 1 {
                    let z = cap + p + Vec3::Z * 0.012;
                    b.gradient(
                        [
                            z,
                            z + (q - p) * 0.14,
                            z.lerp(base + p + Vec3::Z * 0.012, 0.72),
                        ],
                        [Vec3::ZERO; 3],
                        [c, c, foot],
                    );
                }
            }
            b.glow(
                top + Vec3::Z * 0.04,
                0.55,
                c,
                0.18 + l.pulse * l.energy * 0.51,
            );
        }
        for i in 0..9 {
            let x = (i as f32 + 0.5) * 0.218;
            let y = 0.28 + 0.49 * (x * 3.4 + l.beat * 1.43).sin().abs() + 0.32 * l.pulse * l.energy;
            let p = vec3(x * s, -1.11 * moon, -2.31);
            let c = l.tint(0xab88f5, 0x1a375f, 0xec8a9c);
            let edge = Vec3::X * 0.084;
            let top = p + Vec3::Y * y;
            wash(
                b,
                [p - edge, p + edge, top + edge, top - edge],
                [c, c, color, color],
            );
        }
    }
}

fn ice(b: &mut Batch, l: &Light, accent_color: u32, heat: f32) {
    let origin = vec3(0.0, -0.012, -0.51);
    let p = |a: f32, r: f32, y: f32| origin + vec3(a.cos() * r, y, a.sin() * r);
    let frost = l.tint(0xa7dcfb, 0x36618c, 0xffd4b2);
    let rim = l.tint(0xb2fafc, 0x5dbcd9, 0xfff8cc);
    let side = l.tint(0x35285f, 0x0a1b3a, 0xb46592);
    for i in 0..48 {
        let a = i as f32 * TAU / 48.0;
        let z = a + TAU / 48.0;
        let accent = COLORS[(i + (l.beat / 2.0).floor() as usize) % 4];
        let lit = mix(
            side,
            accent,
            (0.65 + 0.27 * l.pulse) * (1.0 - l.night) * (1.0 - 0.5 * l.final_bow),
        );
        let pool = mix(frost, side, 0.09 + 0.16 * a.sin().abs());
        let bright = mix(rim, lit, 0.53 + 0.23 * l.night);
        // A radial mosaic picks up the lane color under a heel and
        // sends the pulse out towards the rim of the ice.
        let ridge = |j: usize| {
            if j.is_multiple_of(4) {
                1.64
            } else if j % 4 == 2 {
                0.74
            } else {
                1.11
            }
        };
        let u = p(a, ridge(i), 0.);
        let v = p(z, ridge(i + 1), 0.);
        let influence = heat * (0.35 + 0.16 * l.energy) * (1. - l.night);
        let seam = if i % 4 < 2 {
            mix(pool, rim, 0.42)
        } else {
            mix(pool, side, 0.16)
        };
        let tone = mix(seam, accent_color, influence);
        b.gradient([origin, u, v], [Vec3::ZERO; 3], [frost, tone, tone]);
        wash(
            b,
            [u, p(a, 1.91, 0.), p(z, 1.91, 0.), v],
            [tone, pool, pool, mix(tone, rim, 0.26)],
        );
        wash(
            b,
            [
                p(a, 1.91, 0.0),
                p(z, 1.91, 0.0),
                p(z, 2.38, 0.0),
                p(a, 2.38, 0.0),
            ],
            [pool, pool, bright, bright],
        );
        b.quad(
            p(a, 2.38, 0.0),
            p(z, 2.38, 0.0),
            p(z, 2.38, -0.75),
            p(a, 2.38, -0.75),
            side,
        );
        b.quad(
            p(a + 0.011, 2.386, -0.11),
            p(z - 0.011, 2.386, -0.11),
            p(z - 0.011, 2.386, -0.21),
            p(a + 0.011, 2.386, -0.21),
            lit,
        );
    }
    for (r, w) in [(2.351, 0.039), (1.907, 0.026), (1.21, 0.036)] {
        b.ring(
            origin + Vec3::Y * 0.008,
            Vec3::Y,
            r,
            w,
            mix(rim, side, 0.31 * l.night),
        );
    }
}

fn wish(b: &mut Batch, at: Vec3, r: f32) {
    let ray = |i: usize| {
        let a = i as f32 * TAU / 8.0;
        let spread = if i.is_multiple_of(2) { 1.0 } else { 0.31 };
        at + vec3(a.cos() * 0.83, a.sin(), 0.0) * (r * spread)
    };
    for i in 0..8 {
        b.gradient(
            [at, ray(i), ray(i + 1)],
            [Vec3::ZERO; 3],
            [0xffffff, 0xffdd7a, 0xfff7c4],
        );
    }
    b.glow(at + Vec3::Z * 0.03, r * 3.68, 0xffb461, 0.42);
    b.glow(at + Vec3::Z * 0.04, r * 1.37, 0xffef99, 0.89);
}

fn shooting_star(b: &mut Batch, l: &Light) {
    if !(94.64..100.87).contains(&l.t) {
        return;
    }
    let fade = passage(l.t, 94.64, 95.66, 100.26, 100.87);
    let t = l.t;
    let path = |t: f32| {
        let k = ((t - 94.61) / 6.07).clamp(0.0, 1.0);
        let end = smooth((t - 99.42) / 1.26);
        vec3(
            2.96 - 1.61 * k - 1.45 * end,
            3.56 - 1.33 * k - 1.34 * end + 0.21 * (PI * k).sin(),
            -1.87 + 1.212 * end,
        )
    };
    let head = path(t);
    for i in 0..16 {
        let u = i as f32 / 16.0;
        let p = path(t - u * 3.26);
        let q = path(t - (u + 0.0625) * 3.26);
        let w = vec3(-0.022, 0.025, 0.0) * (1.0 - u);
        let c = mix(0xffd596, 0x22476c, u);
        wash(b, [p + w, p - w, q - w * 0.88, q + w * 0.88], [c, c, c, c]);
        let a = (i as f32 * 15.32).sin();
        glint(
            b,
            p + vec3(0.2 * a, -u * 0.277, 0.015),
            0.058 * fade * a.abs(),
            0xffe6b0,
        );
    }
    wish(b, head, 0.219 * fade * (0.94 + 0.06 * (t * 4.0).sin()));
    b.glow(head, 2.17, 0xffbf66, 0.135 * fade);
}

fn celebration(b: &mut Batch, l: &Light) {
    let dawn = passage(l.cues.dawn, 106.74, 106.96, 107.63, 111.35);
    let last = passage(l.cues.bow, 132.38, 132.83, 134.39, 135.75);
    let t = if dawn > 0.0 { l.cues.dawn } else { l.cues.bow };
    let peak = dawn.max(last);
    if peak > 0.0 {
        let start = if dawn > 0.0 { 106.80 } else { 132.50 };
        let age = (t - start).max(0.0);
        for (k, o) in [
            vec3(-1.32, 1.7, -1.74),
            vec3(1.26, 1.82, -1.55),
            vec3(0.0, 1.97, -2.0),
        ]
        .into_iter()
        .enumerate()
        {
            let u = (age - 0.134 * k as f32).max(0.0);
            let r = 1.0 - (-2.41 * u).exp();
            b.glow(o, 1.93, 0xff9e4a, 0.45 * peak * (1.0 - r));
            for j in 0..25 {
                let a = TAU * j as f32 / 25.0;
                let d = vec3(a.cos(), a.sin(), 0.38) * (1.15 + 0.33 * (a * 11.41).sin());
                let fall = 0.17 * u * u;
                let p = o + d * r - Vec3::Y * fall;
                let c = [0xfff9da, 0xffe96f, 0xfca69a][j % 3];
                glint(
                    b,
                    p,
                    0.087 * peak * (0.38 + 0.62 * (a * 15.76 + t * 5.6).sin().abs()),
                    c,
                );
                if u < 0.82 {
                    let w = vec3(d.y, -d.x, 0.0) * 0.021 * (1.0 - r);
                    b.tri(p + w, p - w, p - d * (1.0 - r) * 0.8, c);
                }
            }
        }
    }
    let afterglow = smooth((t - 133.06) / 1.08);
    if afterglow > 0.0 {
        // A little embroidered star remains above their heads after
        // the lights fade. Keep the shape distinct against the morning sky.
        let p = vec3(0.09, 2.18 + 0.13 * afterglow, -0.29);
        glint(b, p, 0.206 * afterglow, 0xff9936);
        glint(b, p + Vec3::Z * 0.01, 0.153 * afterglow, 0xfff8be);
        b.glow(p + Vec3::Z * 0.02, 0.47, 0xffda81, 0.23 * afterglow);
    }
}
