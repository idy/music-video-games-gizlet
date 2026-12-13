use super::*;

const ICE: u32 = 0xa3faff;
const LILAC: u32 = 0xb396ff;
const PINK: u32 = 0xff80d8;

impl Game {
    pub(super) fn stage(&self, f: &Frame, b: &mut Batch, run: &Run) {
        let frozen = (FREEZE..SWAY).contains(&f.t);
        let fever = (FEVER..LAST_CHORUS).contains(&f.t);
        let pulse = if frozen { 0.0 } else { f.pulse };
        let energy = if fever || f.t > GRAND {
            1.0
        } else if chorus(f.t) {
            0.75
        } else {
            0.28
        };
        // Stop the lighting at the exact vocal cue and resume on the same
        // phase, keeping the camera and curtains still with the dancers.
        let beat = if f.t < FREEZE {
            f.beat
        } else {
            let stop = f.song.frame(FREEZE, 0.0, false, false).beat;
            let resume = f.song.frame(SWAY, 0.0, false, false).beat;
            stop + (f.beat - resume).max(0.0)
        };
        let finale = smooth((f.t - GRAND) / 1.1);
        let sway = (beat * PI / 8.0).sin();
        let punch = run.impact * 0.065 - run.hurt * 0.095;
        let close_up = 1.0 - smooth((f.t - 1.9) / 4.3);
        let eye = vec3(
            0.24 * sway * energy + 0.42 * close_up,
            1.88 + energy * sway * 0.046,
            5.86 - 0.08 * energy - punch - 0.02 * pulse + 0.28 * finale - 0.37 * close_up,
        );
        b.camera(eye, vec3(0.0, 0.895 + 0.038 * energy, 0.0), 43.0);
        // "Ice lights dim" before the final bow.
        let dim = smooth((f.t - 126.68) / 0.78) * (1.0 - smooth((f.t - 131.82) / 0.68));
        b.sky(
            mix(mix(0x13115c, 0x501690, energy), 0x080835, dim),
            mix(mix(0x42d9fc, 0xdd8fcc, energy), 0x403677, dim),
        );
        northern_lights(b, beat, energy);
        stage_lights(b, beat, pulse, energy, dim);
        rink(b, beat, pulse, energy);
        self.bursts(b, f.t);
    }

    fn bursts(&self, b: &mut Batch, t: f32) {
        for (i, at) in self.hit.iter().copied().enumerate() {
            let u = (t - at) / 0.38;
            if !(0.0..1.0).contains(&u) {
                continue;
            }
            let color = COLORS[i];
            let side = if i == 0 { -1.0 } else { 1.0 };
            let r = 1.0 - (1.0 - u).powi(2);
            let perfect = self.perfect[i];
            let power = if perfect { 1.0 } else { 0.72 };
            if i == 0 || i == 3 {
                let center = vec3(side * 0.422, 0.035, 0.33);
                b.ring(
                    center,
                    Vec3::Y,
                    0.17 + 0.82 * power * r,
                    0.076 * (1.0 - u),
                    color,
                );
                b.glow(center, 0.53, color, 0.62 * (1.0 - u));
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
            } else {
                for s in [-1.0_f32, 1.0] {
                    let origin = if i == 2 {
                        vec3(0.0, 0.66, 0.84)
                    } else {
                        vec3(s * 0.84, 1.03, 0.32)
                    };
                    b.glow(origin, 0.35, color, 0.64 * (1.0 - u));
                    for k in 0..5 {
                        let a = k as f32 * 0.465 + if i == 2 { -0.90 } else { -0.37 };
                        let d = vec3(s * a.cos(), a.sin() + 0.16, -0.157);
                        let pos = origin + d * (0.18 + 0.66 * power * r);
                        let c = if k % 2 == 0 && perfect {
                            0xffffff
                        } else {
                            color
                        };
                        glint(b, pos, 0.097 * (1.0 - u), c);
                    }
                }
            }
        }

        let launch = self
            .jump
            .max(self.duet)
            .max(if t >= GRAND { GRAND } else { NEVER });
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

fn northern_lights(b: &mut Batch, beat: f32, energy: f32) {
    for i in 0..40 {
        let point = |s: f32, h: f32| {
            let x = (s - 20.0) * 0.65;
            let w = (x * 0.71 + beat * 0.13).sin();
            let y = 1.8 + w * 0.52 + (x * 1.16 + beat * 0.07).cos() * 0.113;
            vec3(x, y + h * (0.88 + 0.31 * w), -10.0)
        };
        let x = i as f32;
        let hue = (0.56 * x + 0.09 * beat).sin() * 0.5 + 0.5;
        let c = mix(0x52ffdc, mix(0x7aa4ff, PINK, energy), hue);
        for (low, high, fill) in [
            (0.0, 0.064, c),
            (0.064, 0.21, mix(0x5f49bc, c, 0.67)),
            (0.21, 0.47, mix(0x5444ac, c, 0.36)),
            (0.47, 1.0, mix(0x473597, c, 0.14)),
        ] {
            b.quad(
                point(x, low),
                point(x + 1.0, low),
                point(x + 1.0, high),
                point(x, high),
                fill,
            );
        }
    }

    for i in 0..43 {
        let seed = i as f32;
        let p = vec3(
            (1.733 * seed).sin() * 7.6,
            0.5 + (seed * 1.444).rem_euclid(3.2),
            -9.6,
        );
        glint(
            b,
            p,
            0.048 + 0.054 * (seed * 5.6 + beat * 0.53).sin().abs(),
            0xfff9dc,
        );
    }
    // Jagged layered glaciers, with a light and a shadow face on each peak.
    for i in -9..=9 {
        let x = i as f32 * 1.23;
        let a = vec3(x - 1.1, -0.76, -7.5);
        let z = vec3(x + 1.3, -0.76, -7.5);
        let peak = vec3(x + 0.34, 0.4 + (x * 1.333).sin().abs() * 1.12, -7.33);
        let ridge = vec3(x, -0.76, -7.13);
        let ledge = peak.lerp(a, 0.38);
        let snow = peak.lerp(ridge, 0.27);
        b.quad(a, ledge, snow, ridge, 0x86d7ff);
        b.tri(peak, z, ridge, 0x756ad5);
        b.tri(peak, ledge, snow, 0xe6fbff);
    }
    b.quad(
        vec3(-14.0, -0.743, -7.15),
        vec3(14.0, -0.743, -7.15),
        vec3(14.0, -0.743, 4.0),
        vec3(-14.0, -0.743, 4.0),
        0x6453b6,
    );
}

fn stage_lights(b: &mut Batch, beat: f32, pulse: f32, energy: f32, dim: f32) {
    // Backlit arch above the ice and a mirrored bank of ice organ pipes.
    let center = vec3(0.0, 0.386, -2.88);
    let color = mix(mix(0x4ceaff, 0xff91ea, energy), 0x57478d, dim);
    b.ring(center, Vec3::Z, 2.21, 0.21, 0x342c88);
    b.ring(center + Vec3::Z * 0.01, Vec3::Z, 2.28, 0.037, color);
    b.ring(center + Vec3::Z * 0.01, Vec3::Z, 2.14, 0.037, ICE);
    for i in 0..29 {
        let a = i as f32 * PI / 28.0;
        let pos = center + vec3(a.cos() * 2.21, a.sin() * 2.21, 0.031);
        let active = (i + beat.floor() as i32).rem_euclid(4) == 0;
        let light = mix(if active { 0xfff5b2 } else { 0xc7eeff }, 0x4e4483, dim);
        glint(b, pos, if active { 0.082 } else { 0.048 }, light);
        if active {
            b.glow(
                pos + Vec3::Z * 0.025,
                0.31,
                light,
                (0.55 + 0.4 * pulse) * (1.0 - dim),
            );
        }
    }
    for s in [-1.0_f32, 1.0] {
        for (i, (x, z, h, radius)) in [
            (1.91, -2.36, 1.01, 0.315),
            (2.34, -2.55, 1.91, 0.39),
            (2.87, -2.38, 2.38, 0.36),
            (3.31, -2.16, 1.54, 0.42),
            (3.98, -1.95, 1.91, 0.47),
            (4.95, -2.68, 2.26, 0.58),
        ]
        .into_iter()
        .enumerate()
        {
            let base = vec3(s * x, -0.745, z);
            let cap = base + vec3(s * 0.126, h + 0.53, 0.0);
            let top = cap + vec3(s * 0.097, 0.49, 0.01);
            let tint = mix(if i % 2 == 0 { ICE } else { LILAC }, 0x69588d, dim);
            let point = |k: usize| {
                let a = k as f32 * TAU / 6.0;
                vec3(a.cos(), 0.0, a.sin()) * radius
            };
            for j in 0..6 {
                let p = point(j);
                let q = point(j + 1);
                let c = mix(0x4743b6, tint, [0.45, 0.72, 0.98, 0.35, 0.64, 0.54][j]);
                b.quad(base + p, base + q, cap + q, cap + p, c);
                b.tri(cap + p, cap + q, top, mix(c, 0xffffff, 0.63));
                if j == 1 {
                    let a = cap + p + Vec3::Z * 0.012;
                    b.tri(
                        a,
                        a + (q - p) * 0.19,
                        a.lerp(base + p + Vec3::Z * 0.012, 0.58),
                        mix(c, 0xffffff, 0.76),
                    );
                }
            }
            let light = top + vec3(0.0, -0.06, 0.085);
            b.glow(
                light,
                0.55,
                tint,
                (0.17 + pulse * energy * 0.7) * (1.0 - dim),
            );
        }
        for i in 0..10 {
            let x = (i as f32 + 0.5) * 0.203;
            let phase = x * 2.6 + beat * 1.51;
            let y = 0.28 + 0.46 * phase.sin().abs() + energy * 0.44 * pulse;
            let color = mix(0x6adfff, PINK, 0.5 + phase.cos() * 0.5);
            let mid = vec3(x * s, 0.0, -2.31);
            let a = mid - Vec3::X * 0.074;
            let z = mid + Vec3::X * 0.074;
            let rise = Vec3::Y * y;
            let crown = rise + Vec3::Y * 0.045;
            b.quad(a, z, z + rise, a + rise, mix(color, 0x565683, dim));
            b.quad(
                a + rise,
                z + rise,
                z + crown,
                a + crown,
                mix(0xe3ffff, 0x9992bd, dim),
            );
        }
    }
}

fn rink(b: &mut Batch, beat: f32, pulse: f32, energy: f32) {
    let at = vec3(0.0, -0.01, -0.51);
    let p = |a: f32, r: f32, y: f32| at + vec3(a.cos() * r, y, a.sin() * r);
    // Carve the outer edge into alternating, luminous ice tiles.
    for i in 0..36 {
        let a = i as f32 * TAU / 36.0;
        let z = a + TAU / 36.0;
        let tint = COLORS[(i + (beat / 2.0).floor() as usize) % 4];
        let ice = if i % 2 == 0 { 0xbbe9ff } else { 0xa1ddfc };
        b.tri(at, p(a, 1.84, 0.0), p(z, 1.84, 0.0), ice);
        b.quad(
            p(a, 1.84, 0.0),
            p(z, 1.84, 0.0),
            p(z, 2.38, 0.0),
            p(a, 2.38, 0.0),
            mix(0x81c1ff, tint, 0.24 + pulse * energy * 0.5),
        );
        b.quad(
            p(a, 2.38, 0.0),
            p(z, 2.38, 0.0),
            p(z, 2.38, -0.68),
            p(a, 2.38, -0.68),
            0x363687,
        );
        b.quad(
            p(a + 0.011, 2.385, -0.13),
            p(z - 0.011, 2.385, -0.13),
            p(z - 0.011, 2.385, -0.37),
            p(a + 0.011, 2.385, -0.37),
            tint,
        );
    }
    for (r, w, c) in [
        (2.356, 0.06, 0xf9ffff),
        (1.84, 0.038, ICE),
        (1.29, 0.067, 0xe4fbff),
    ] {
        b.ring(at + Vec3::Y * 0.005, Vec3::Y, r, w, c);
    }
}
