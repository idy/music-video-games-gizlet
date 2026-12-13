//! Beat-spaced hull sections, rolling light rails and the interactive course.
use super::*;

const SPACING: f32 = 6.15;
const DEPTH: f32 = 8.0 * SPACING;
const NIGHT: u32 = 0x151442;

pub(super) struct Field {
    roll: f32,
    band: usize,
    open: f32,
    speed: f32,
    night: f32,
    end: f32,
    phase: f32,
    cue: f32,
}

impl Field {
    pub fn new(game: &Game, f: &Frame, run: &Run) -> Self {
        let cue = f.cue(SCORE_DURATION);
        let section = |begin, finish| smooth((cue - begin) * 1.6) * smooth((finish - cue) * 1.6);
        let chorus = section(41.81, 64.93) + section(98.41, 123.89) + section(140.84, 149.34);
        let night = smooth((cue - 122.68) / 1.21) * smooth((141.0 - cue) / 1.25);
        let end = smooth((cue - 145.36) / 3.15);
        let open = 0.43 * smooth((12.59 - cue) / 3.0) + section(64.5, 68.6);
        Self {
            roll: game.camera,
            cue,
            band: band(cue),
            open,
            night,
            speed: (0.48 * chorus + 0.52 * game.boost) * (1.0 - 0.7 * run.hurt),
            end,
            phase: f.beat * 0.082,
        }
    }

    // Keep the front section straight for predictable steering. Increasing
    // curvature in the distance makes the horizon lead the approaching bend.
    fn axis(&self, d: f32) -> Vec3 {
        let h = d.max(0.0);
        let u = h * h / (h + 19.0);
        let angle = self.phase + h * 0.041;
        vec3(
            0.13 * u * angle.sin(),
            0.073 * u * (angle * 0.74).cos(),
            PLANE - d,
        )
    }

    pub fn draw(&self, b: &mut Batch, game: &Game, f: &Frame, run: &Run) {
        let shake = run.hurt * run.hurt;
        let eye = vec3(
            0.060 * (f.t * 61.0).sin() * shake,
            -0.38 + 0.053 * (f.t * 83.0).cos() * shake,
            0.0,
        );
        let target = vec3(0.25 * game.lean, -1.14 + 0.43 * self.end, -18.0);
        b.camera(
            eye,
            target,
            65.0 + 2.2 * self.speed - 1.6 * run.impact - 0.7 * f.pulse + 3.0 * self.end,
        );
        b.sky(
            mix(0x130934, 0x432581, self.open),
            mix(0x2363b5, 0xe559a0, self.open),
        );
        orbit::draw(b, self.cue, self.night, self.end);
        self.space(b, f);
        self.hull(b, f, run);

        for (i, &note) in f.song.notes.iter().enumerate().skip(game.next) {
            let ahead = note.t - f.t;
            if ahead > 3.05 {
                break;
            }
            let first = i == game.next;
            let d = ahead * (SPACING / 0.47);
            let lane = note.lane as f32 - self.roll;
            let gate = note.flags & GATE != 0;
            let tint = if gate { MINT } else { hue(f, note.t, i) };
            if gate {
                self.gate(b, lane, d, f.pulse, None);
            }
            // The last part of a catch arcs up to the pilot's collectors.
            // Even a dead-centre pickup stays visible above the helmet.
            let lift = smooth(1.0 - d / 6.8);
            let radius = ORBIT + 0.22 - 1.51 * lift;
            let p = self.axis(d) + radial(lane) * radius;
            if first {
                self.aim(b, lane, p, game, tint, gate);
            }
            let half = if note.flags & HALF != 0 { 0.78 } else { 1.0 };
            let size = half
                * (if first { 0.408 } else { 0.344 })
                * (1.0 + 0.090 * f.pulse)
                * smooth((3.05 - ahead) / 0.45);
            crystal(b, p, size, tint, f.t + i as f32, first);
        }
        for c in game.contacts.iter().flatten() {
            let age = f.t - c.when;
            if !(0.0..0.42).contains(&age) {
                continue;
            }
            if c.gate && age < 0.25 {
                self.gate(
                    b,
                    c.gate_lane - self.roll,
                    -age * 13.0,
                    f.pulse,
                    Some(c.missed),
                );
            }
            self.burst(b, c, age);
        }
    }

    fn space(&self, b: &mut Batch, f: &Frame) {
        let light = 1.0 - self.end.max(self.night);
        if light > 0.02 {
            let core = self.axis(DEPTH + 2.0) + Vec3::Y * (0.75);
            let radius = (0.98 + 0.09 * f.pulse + 0.23 * self.open) * light;
            b.glow(self.axis(24.0), 9.5, 0x1c5eff, 0.27 * light);
            b.glow(core, 10.0 + 4.0 * self.open, 0x3972ff, 0.54 * light);
            b.glow(core, radius * 3.8, 0xff5ddd, 0.67 * light);
            b.ball(core, Vec3::splat(radius), 0xffba66);
            b.ring(core, vec3(-0.26, 1.0, 0.29), radius * 1.86, 0.26, 0xffdf9e);
            b.ring(core, vec3(-0.26, 1.0, 0.29), radius * 2.21, 0.095, ICE);
            for i in 0..50 {
                let u = i as f32;
                let p = core + radial(u * 6.11 + 0.09 * f.t) * (2.3 + (u * 0.773).fract() * 4.7);
                sparkle(b, p, 0.075 + 0.105 * (u * 1.54).fract(), ICE, 0.28);
            }
        }
        // Parallax flecks live behind the track. A closer set streaks past
        // the cockpit on strong beats and when the combo heats up the jets.
        for i in 0..146 {
            if self.end > 0.65 && i < 110 {
                continue;
            }
            let a = i as f32;
            let lane = a * 6.11146 - self.roll;
            let d = (a * 17.83 - f.beat * SPACING).rem_euclid(DEPTH) - 4.3;
            let r = if i < 60 {
                3.35 + (a * 1.41).fract() * 0.45
            } else {
                5.3 + (a * 19.77).fract() * 9.2
            };
            let normal = radial(lane);
            let p = self.axis(d) + normal * r;
            let tangent = vec3(-normal.y, normal.x, 0.0);
            let w = 0.013 + 0.021 * (a * 0.71).fract();
            let length = (1. - 0.82 * self.end)
                * (0.42 + 0.38 * f.pulse + 1.29 * self.speed)
                * (1.0 + 0.6 * (a * 0.888).fract());
            let hue = if i % 3 == 0 { 0xffacd8 } else { 0x8fcfff };
            let color = mix(
                NIGHT,
                hue,
                (if i < 60 { 0.67 } else { 0.94 }) * (1. - 0.55 * self.night),
            );
            b.tri(
                p - tangent * w,
                p + tangent * w,
                p - Vec3::Z * length,
                color,
            );
            if i >= 60 && i % 4 == 1 {
                sparkle(b, p, 0.085 + w, WHITE, 0.1);
            }
            if d < 16.0 && i % 3 == 0 {
                b.glow(p, 0.14 + 0.05 * f.pulse, hue, 0.46);
            }
        }
    }

    fn hull(&self, b: &mut Batch, f: &Frame, run: &Run) {
        let spin = self.roll + 0.5;
        let dirs: [Vec3; 16] = std::array::from_fn(|j| radial(j as f32 - spin));
        // Every arch shares the same angular samples. Only the wave
        // amplitude and the longitudinal position depend on the section.
        let spokes: [Vec3; 49] =
            std::array::from_fn(|i| radial(i as f32 / 48.0 * 16.0 - self.roll));
        let sky = mix(0x26245f, 0x251644, self.open);
        let offset = f.beat.floor() as i32;
        for k in (offset - 1)..=(offset + 7) {
            let d = (k as f32 - f.beat) * SPACING;
            if d < -SPACING - 3.5 {
                continue;
            }
            let near = self.axis(d);
            let far = self.axis(d + SPACING);
            let focus = 1.0 - smooth((d + 1.0) / DEPTH);
            let hue_index = ((k / 4).rem_euclid(7)) as usize;
            let energy = 0.28 + 0.62 * focus + 0.09 * f.pulse;
            let rush = smooth(1.0 - d.abs() / 8.0) * (run.impact + 0.30 * f.pulse);
            let vanish = smooth((self.cue + d / 13.1 - 147.54) / 1.65);
            if vanish >= 1.0 {
                continue;
            }
            let peel = vanish * vanish * 8.0;
            let rim = (4.27 + 0.63 * self.open) * (1.0 + peel);
            let gap = 0.038 + 0.23 * self.open + 0.34 * vanish;
            for j in 0..16 {
                let a = dirs[j];
                let h = dirs[(j + 1) % 16];
                let point = |u: f32, depth: f32, r: f32| near.lerp(far, depth) + a.lerp(h, u) * r;
                if self.night > 0.0 {
                    let w = 0.009 * self.night;
                    let tint = mix(0x20356a, 0x619cdb, 0.34 * focus);
                    b.quad(
                        point(0.5 - w, 0., rim),
                        point(0.5 + w, 0., rim),
                        point(0.5 + w, 1., rim),
                        point(0.5 - w, 1., rim),
                        tint,
                    );
                    if self.night > 0.994 {
                        continue;
                    }
                }
                let gap = gap + (0.49 - gap) * self.night;
                let width = 1. - self.night;
                let tint = if self.band == 3 {
                    SPECTRUM[(j + hue_index) % 7]
                } else if j % 4 < 2 {
                    BANDS[self.band]
                } else {
                    [0x51dafa, 0xa161ff][(j / 4) % 2]
                };
                let shade = if (j + k.rem_euclid(2) as usize).is_multiple_of(2) {
                    0x141949
                } else {
                    0x232561
                };
                let shade = mix(shade, tint, 0.046 + 0.125 * rush);
                let panel = mix(sky, shade, 0.25 + 0.75 * focus);
                let edge = mix(panel, tint, 0.24 + 0.08 * self.speed);
                let lamp = mix(panel, tint, energy * (0.69 + rush * 0.25));
                // Recessed plates, separate from the inset light rails. The
                // bridge slides them apart to expose the surrounding stars.
                b.quad(
                    point(gap, 0.014, rim),
                    point(1.0 - gap, 0.014, rim),
                    point(1.0 - gap, 0.977, rim),
                    point(gap, 0.977, rim),
                    panel,
                );
                b.quad(
                    point(gap, 0.014, rim),
                    point(gap, 0.977, rim),
                    point(gap + 0.056 * width, 0.942, rim - 0.093),
                    point(gap + 0.056 * width, 0.051, rim - 0.093),
                    edge,
                );
                b.quad(
                    point(gap + 0.056 * width, 0.051, rim - 0.093),
                    point(gap + 0.056 * width, 0.942, rim - 0.093),
                    point(gap + 0.087 * width, 0.902, rim - 0.094),
                    point(gap + 0.087 * width, 0.101, rim - 0.094),
                    lamp,
                );

                if d < 21.0 && self.night < 0.47 && vanish < 0.69 {
                    let wide = (0.38 - gap) * 0.74;
                    for sign in [-1.0, 1.0] {
                        b.quad(
                            point(0.50, 0.70, rim - 0.035),
                            point(0.5 + wide * sign, 0.626, rim - 0.035),
                            point(0.5 + wide * sign, 0.555, rim - 0.035),
                            point(0.50, 0.624, rim - 0.035),
                            if j % 4 == 0 { lamp } else { edge },
                        );
                    }
                    if j % 2 == 0 {
                        let p = point(0.5, 0.11, rim - 0.052);
                        b.quad(
                            point(0.422, 0.104, rim - 0.023),
                            point(0.578, 0.104, rim - 0.023),
                            point(0.578, 0.140, rim - 0.023),
                            point(0.422, 0.140, rim - 0.023),
                            lamp,
                        );
                        b.glow(p, 0.68, tint, 0.31 + 0.27 * f.pulse);
                    }
                }
            }
            if d < -3.8 {
                continue;
            }
            // Frequency rises along the spectrum, shortening the distance
            // between crests on an arch with a constant circumference.
            let count = 3.0 + self.band as f32;
            let bright = if k.rem_euclid(4) == 2 { 1.0 } else { 0.64 };
            let point = |i: i32| {
                let u = i as f32 / 48.0;
                let wave = (u * TAU * count + k as f32 * 0.53 - self.phase * 3.0).sin();
                let n = spokes[i as usize];
                (
                    n,
                    near + n
                        * (3.865 + 0.38 * self.open + 3.8 * peel + wave * (0.13 + 0.090 * f.pulse)),
                )
            };
            let mut a = point(0);
            for i in 1..=48 {
                let e = point(i);
                let tint = if self.band == 3 {
                    SPECTRUM[((i - 1) * 7 / 48) as usize]
                } else {
                    BANDS[self.band]
                };
                let color = mix(
                    mix(NIGHT, tint, (0.42 + 0.56 * focus + rush * 0.16) * bright),
                    0x425999,
                    self.night,
                );
                let width = (0.047 + bright * 0.029 + rush * 0.020) * (1. - 0.67 * self.night);
                b.quad(a.1, e.1, e.1 + e.0 * width, a.1 + a.0 * width, color);
                if k.rem_euclid(2) == 0 && self.night < 0.76 {
                    let t = Vec3::Z * (0.13 + 0.10 * bright);
                    b.quad(a.1, e.1, e.1 - t, a.1 - t, mix(color, NIGHT, 0.50));
                    if i % 6 == 0 && d < 24.0 {
                        let p = e.1 + t * 0.12;
                        b.glow(p, 0.68, tint, 0.33 * bright + 0.14 * rush);
                        sparkle(b, p, 0.087, mix(tint, WHITE, 0.66), i as f32 * 0.131);
                    }
                }
                a = e;
            }
        }
    }

    fn aim(&self, b: &mut Batch, lane: f32, p: Vec3, game: &Game, color: u32, gate: bool) {
        let n = radial(lane);
        let x = vec3(-n.y, n.x, 0.0);
        let mark = self.axis(0.0) + n * 2.89;
        let catch = delta(game.steering.lane - self.roll, lane).abs();
        if catch <= if gate { GAP - 0.2 } else { 0.55 } {
            return;
        }
        for i in 0..7 {
            let a = i as f32 / 7.0;
            let start = mark.lerp(p, a);
            let end = mark.lerp(p, a + 0.086);
            let w = x * 0.024;
            b.quad(
                start - w,
                end - w,
                end + w,
                start + w,
                mix(NIGHT, color, 0.69),
            );
        }
        if catch > 1.30 {
            sparkle(b, mark, 0.15, WHITE, lane * STEP);
            b.glow(mark, 0.39, color, 0.7);
        }
    }

    fn gate(&self, b: &mut Batch, lane: f32, d: f32, pulse: f32, passed: Option<bool>) {
        // The bridge has a gate every four beats. Fold the next barrier out
        // from the wall after the preceding one clears the catch plane.
        if d > 23.5 {
            return;
        }
        let near = self.axis(d);
        let open = if passed.is_some() {
            -d * 0.76
        } else {
            3.4 * smooth((d - 17.5) / 6.0)
        };
        let brightness = 1.0 - 0.53 * smooth(d / 30.0);
        let main = if passed == Some(false) { MINT } else { RED };
        let color = mix(NIGHT, main, brightness);
        let from = lane + GAP;
        let span = 16.0 - 2.0 * GAP;
        let at = |u: f32, r: f32, depth: f32| {
            near + radial(from + span * u) * (r + open) + Vec3::Z * depth
        };
        for i in 0..18 {
            let a = (i as f32 + 0.04) / 18.0;
            let c = (i as f32 + 0.96) / 18.0;
            let shade = mix(0x290e39, color, if i % 2 == 0 { 0.19 } else { 0.32 });
            b.quad(
                at(a, 1.77, -0.22),
                at(c, 1.77, -0.22),
                at(c, 1.77, 0.0),
                at(a, 1.77, 0.0),
                color,
            );
            b.quad(
                at(a, 1.77, 0.0),
                at(c, 1.77, 0.0),
                at(c, 4.37, 0.0),
                at(a, 4.37, 0.0),
                shade,
            );
            b.quad(
                at(a, 1.77, 0.01),
                at(c, 1.77, 0.01),
                at(c, 1.91, 0.01),
                at(a, 1.91, 0.01),
                color,
            );
            b.quad(
                at(a, 3.66, 0.01),
                at(c, 3.66, 0.01),
                at(c, 3.84, 0.01),
                at(a, 3.84, 0.01),
                color,
            );
            let (tail, tip) = if i < 9 { (c, a) } else { (a, c) };
            for r in [2.21, 3.19] {
                b.quad(
                    at(tip, 2.70, 0.04),
                    at(tail, r, 0.04),
                    at(tail, 0.64 * r + 0.36 * 2.70, 0.04),
                    at(0.62 * tip + 0.38 * tail, 2.70, 0.04),
                    mix(shade, color, 0.77 + 0.23 * pulse),
                );
            }
        }
        for (u, side) in [(0.0, 1.0), (1.0, -1.0)] {
            let a = at(u, 1.52, 0.08);
            let z = at(u, 4.11, 0.08);
            b.rod(a, z, 0.104, MINT);
            b.rod(a + Vec3::Z * 0.061, z + Vec3::Z * 0.061, 0.057, WHITE);
            b.tri(
                at(u, 2.27, 0.08),
                at(u - side * 0.023, 2.67, 0.08),
                at(u, 3.07, 0.08),
                MINT,
            );
            b.glow(a, 0.71, MINT, 0.78);
            b.glow(z, 0.81, MINT, 0.66);
        }
    }

    pub fn trails(&self, b: &mut Batch, game: &Game, f: &Frame, craft: pilot::Glider) {
        for (s, source) in [-1., 1.].into_iter().zip(craft.outlets()) {
            let ion = if s < 0. { 0x09a5ff } else { 0x9b50ff };
            let edge = |sample: Trace| {
                let t = ((f.t - sample.time) / 0.19).clamp(0., 1.);
                let turn = Quat::from_rotation_z((sample.lane - game.steering.lane) * STEP);
                // Exhaust leaves the moving nozzle along its bore before
                // bending into the slipstream captured by the chase camera.
                let direction = (craft.rot * Vec3::Z).lerp(Vec3::Z, t * 0.67);
                let at = turn * (source + direction * t * (2.4 + self.speed))
                    + vec3(s * 0.27, -0.70, 0.) * t * t;
                let radius = (0.091 + 0.034 * craft.thrust) * (1. - t).sqrt();
                (at, radius, t)
            };
            let mut a = edge(game.traces[0]);
            let mut dir = craft.rot * Vec3::X;
            for (i, &sample) in game.traces.iter().enumerate().skip(1) {
                let c = edge(sample);
                if c.2 <= a.2 {
                    continue;
                }
                let ray = a.0.cross(c.0).normalize_or_zero();
                let ray = if ray.dot(dir) < 0. { -ray } else { ray };
                let next = dir.lerp(ray, 0.67).normalize_or_zero();
                for side in [-1., 1.] {
                    let p = a.0 + dir * a.1 * side;
                    let q = c.0 + next * c.1 * side;
                    let bright = |t| mix(0xffffff, ion, 0.68 * t);
                    let dim = |t| mix(ion, 0x251771, 0.50 * t);
                    b.gradient(
                        [a.0, p, q],
                        [Vec3::ZERO; 3],
                        [bright(a.2), dim(a.2), dim(c.2)],
                    );
                    b.gradient(
                        [a.0, q, c.0],
                        [Vec3::ZERO; 3],
                        [bright(a.2), dim(c.2), bright(c.2)],
                    );
                }
                if i % 3 == 1 {
                    let eye = vec3(0., -0.38, 0.);
                    b.glow(
                        c.0 + (eye - c.0).normalize_or_zero() * 0.28,
                        c.1 * 3.9,
                        ion,
                        0.26,
                    );
                }
                a = c;
                dir = next;
                if c.2 >= 1. {
                    break;
                }
            }
        }
    }

    fn burst(&self, b: &mut Batch, c: &Contact, age: f32) {
        let u = age / 0.42;
        let force = if c.gate {
            1.4
        } else if c.perfect {
            1.0
        } else {
            0.7
        };
        // Keep the flash behind the engine deck, including on a turn.
        let pos = self.axis(0.54 - u * 0.29) + radial(c.lane - self.roll) * 2.06;
        let radius = (0.35 + 2.24 * (1.0 - (1.0 - u).powi(3))) * force;
        if u < 0.63 {
            let tint = if c.missed {
                RED
            } else {
                mix(c.color, WHITE, 0.60)
            };
            b.ring(pos, Vec3::Z, radius, 0.085 * (1.0 - u / 0.63), tint);
            if c.perfect {
                b.ring(
                    pos,
                    Vec3::Z,
                    radius * 0.77,
                    0.043 * (1.0 - u / 0.63),
                    c.color,
                );
            }
        }
        b.glow(pos, 1.88 * force, c.color, 0.72 * (1.0 - u).powi(3));
        let count = if c.gate {
            23
        } else if c.perfect {
            16
        } else {
            9
        };
        for i in 0..count {
            let angle = i as f32 * 2.39996 + c.when * 0.7;
            let (y, x) = angle.sin_cos();
            let v = vec3(x, y, 0.31 * x * y);
            let r = radius * (0.61 + (i as f32 * 0.61).fract() * 0.63);
            let p = pos + v * r - Vec3::Y * u * u * 0.45;
            let w = (1.0 - u) * 0.078 * force;
            let col = if i % 3 == 0 { WHITE } else { c.color };
            if i % 3 == 1 && !c.missed {
                sparkle(b, p, w * 2.1, col, angle - u);
            } else {
                let tang = vec3(-y, x, 0.0) * w;
                b.tri(p - tang, p + tang, p + v * w * 5.8, col);
            }
            if i % 2 == 0 {
                b.glow(p, 0.26, col, 0.70 * (1.0 - u));
            }
        }
    }
}

fn sparkle(b: &mut Batch, p: Vec3, size: f32, color: u32, angle: f32) {
    let (y, x) = angle.sin_cos();
    let a = vec3(x, y, 0.0) * size;
    let z = vec3(-y, x, 0.0) * size;
    b.quad(p - a, p + z * 0.22, p + a, p - z * 0.22, color);
    b.quad(p - z, p + a * 0.24, p + z, p - a * 0.24, color);
}

/// The gold four-point prism is the same shape as the pilot's crest. Its rim
/// picks up the current wave band. Half beats use a smaller copy.
fn crystal(b: &mut Batch, p: Vec3, size: f32, color: u32, t: f32, first: bool) {
    let z = Vec3::Z * size;
    let roll = 0.24 * (t * 5.1).sin();
    let point = |i: i32| {
        let a = roll + (PI / 4.0) * i as f32;
        let (x, y) = a.sin_cos();
        p + vec3(x, y, 0.0) * size * (if i % 2 == 0 { 1.04 } else { 0.43 })
    };
    b.glow(
        p - z * 0.12,
        size * 2.68,
        color,
        if first { 0.88 } else { 0.48 },
    );
    if first {
        b.ring(p - z * 0.14, Vec3::Z, size * 1.23, 0.25 * size, INK);
        b.ring(p - z * 0.12, Vec3::Z, size * 1.23, 0.11 * size, color);
    }
    for i in 0..8 {
        let (a, c) = (point(i), point(i + 1));
        let shade = if i % 2 == 0 { GOLD } else { 0xfffbae };
        b.tri(p + z * 0.32, a, c, shade);
        b.tri(p - z * 0.39, a, c, 0xff8034);
    }
    sparkle(b, p + z * 0.336, size * 0.51, 0xffffff, roll);
    b.glow(p + z * 0.38, size * 0.89, WHITE, 0.43);
}
