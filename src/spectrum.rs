//! Steer a photon around the wall of a circular accelerator. The camera follows
//! the rider's roll, so increasing the lane always turns the craft to the right.
use crate::prelude::*;

mod arrangement;
mod orbit;
mod pilot;
mod tunnel;

pub use arrangement::arrange;

const SCORE_DURATION: f32 = 155.3981;
const LAST_PICKUP: f32 = 148.62;
const STEP: f32 = TAU / 16.0;
const PLANE: f32 = -6.20;
const ORBIT: f32 = 2.55;
const GATE: u32 = 1;
const HALF: u32 = 2;
const GAP: f32 = 2.40;
// Include the full 190 ms exhaust curve at the 120 Hz replay rate.
const TAIL: usize = 25;
const INK: u32 = 0x101337;
const ICE: u32 = 0x71fbff;
const GOLD: u32 = 0xffd14a;
const RED: u32 = 0xff3158;
const MINT: u32 = 0x7dffbc;
const WHITE: u32 = 0xfffce3;
const BANDS: [u32; 7] = [
    0xff568e, 0xff9b36, 0xff493f, 0xffea78, 0xb286ff, 0x55e4ff, 0x79ff99,
];
const SPECTRUM: [u32; 7] = [
    0xff4d64, 0xff9238, 0xffe452, 0x5df78f, 0x48e7ff, 0x629bff, 0xc378ff,
];

/// Signed distance via the shorter arc. Keep the unwrapped position for the
/// chase camera and exhaust history, even when crossing the 15 -> 0 seam.
fn delta(from: f32, to: f32) -> f32 {
    (to - from + 8.0).rem_euclid(16.0) - 8.0
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn radial(lane: f32) -> Vec3 {
    let (x, y) = (lane * STEP).sin_cos();
    vec3(x, -y, 0.0)
}

// Timing follows the sung names, including the two call-and-response runs.
// Between names, sweep from long to short waves on the indicated lyric.
fn band(t: f32) -> usize {
    let sweep = |start: f32, len: f32| ((t - start) * 7.0 / len).min(6.0) as usize;
    let call = |s: f32| [0.47, 3.5, 4.75, 6.64, 7.6, 8.06].partition_point(|&v| v <= s);
    match t {
        ..11.8 => 3,
        ..15.43 => 0,
        ..19.41 => 1,
        ..23.19 => 2,
        ..38.29 => 3,
        ..41.81 => sweep(38.29, 3.52),
        ..47.90 => sweep(41.81, 6.09),
        ..57.81 => call(t - 47.90),
        ..61.65 => sweep(57.81, 3.84),
        ..64.93 => sweep(61.65, 3.28),
        ..68.69 => 3,
        ..72.29 => 4,
        ..76.24 => 5,
        ..79.37 => 6,
        ..82.81 => 3,
        ..86.58 => 0,
        ..88.33 => 6,
        ..93.64 => 3,
        ..98.41 => sweep(93.64, 4.77),
        ..104.05 => sweep(98.41, 5.64),
        ..114.01 => call(t - 104.05),
        ..119.09 => sweep(114.01, 5.08),
        ..123.89 => sweep(119.09, 4.8),
        ..140.85 => 3,
        ..141.76 => sweep(140.85, 0.91),
        ..144.96 => 6,
        _ => 3,
    }
}

// The two engines split visible light into warm and cool edges. In the
// other bands both engines take their color from the passing wave.
fn jets(cue: f32) -> [u32; 2] {
    let k = band(cue);
    let base = if k == 3 {
        [0x24dfff, 0xff73d1]
    } else {
        [mix(BANDS[k], 0x6eeaff, 0.21), mix(BANDS[k], 0xff87f0, 0.24)]
    };
    let sun = smooth((cue - 148.65) / 3.);
    [mix(base[0], 0x6bdfff, sun), mix(base[1], 0xff963a, sun)]
}

fn hue(f: &Frame, time: f32, index: usize) -> u32 {
    let t = Frame { t: time, ..*f }.cue(SCORE_DURATION);
    // Match the sung sequence of visible colors, then scatter the rainbow.
    match t {
        27.50..28.62 => SPECTRUM[0],
        28.62..29.32 => SPECTRUM[1],
        29.32..30.24 => SPECTRUM[2],
        30.24..31.36 => SPECTRUM[3],
        31.36..32.315 => SPECTRUM[5],
        32.315..35.17 => SPECTRUM[6],
        _ if band(t) == 3 => SPECTRUM[index % 7],
        _ => BANDS[band(t)],
    }
}

#[derive(Default)]
struct Steering {
    lane: f32,
    goal: f32,
    held: i8,
    elapsed: f32,
}

impl Steering {
    fn input(&mut self, digital: i8, stick: f32, dt: f32) {
        // A short press moves exactly one lane. After that the same press
        // becomes a continuous carve, fast enough for a four-lane reversal.
        if digital != 0 {
            if self.held != digital {
                self.goal = self.lane.round() + digital as f32;
                self.elapsed = 0.0;
            }
            let before = (self.elapsed - 0.12).max(0.0);
            self.elapsed += dt;
            let after = (self.elapsed - 0.12).max(0.0);
            self.goal += digital as f32 * 13.0 * (after - before);
        } else if stick.abs() > 0.10 {
            self.goal += stick * dt * 14.0;
        } else {
            self.goal = self.goal.round();
        }
        self.held = digital;
        self.lane += (self.goal - self.lane).clamp(-17.0 * dt, 17.0 * dt);
    }

    fn demo(&mut self, notes: &[Note], t: f32) {
        let i = notes.partition_point(|n| n.t <= t);
        let Some(first) = notes.first() else { return };
        let a = notes[i.saturating_sub(1)];
        let b = notes.get(i).copied().unwrap_or(a);
        let u = smooth((t - a.t) / (b.t - a.t).max(0.001));
        let target = if i == 0 {
            first.lane as f32
        } else {
            a.lane as f32 + delta(a.lane as f32, b.lane as f32) * u
        };
        self.lane += delta(self.lane, target);
        self.goal = self.lane;
    }
}

#[derive(Clone, Copy)]
struct Contact {
    when: f32,
    lane: f32,
    gate_lane: f32,
    color: u32,
    perfect: bool,
    missed: bool,
    gate: bool,
}

#[derive(Clone, Copy, Default)]
struct Trace {
    time: f32,
    lane: f32,
}

/// Closest approach during the part of this frame inside the timing window.
/// Sampling just at frame end would lose fast sweeps on a busy device.
fn error(note: Note, window: f32, a: Trace, b: Trace) -> f32 {
    let at = |t: f32| {
        let fraction = ((t - a.time) / (b.time - a.time).max(0.0001)).clamp(0.0, 1.0);
        a.lane + fraction * (b.lane - a.lane)
    };
    let from = at(note.t - window);
    let to = at(note.t + window);
    let edge = delta(from, note.lane as f32);
    (edge - edge.clamp((to - from).min(0.0), (to - from).max(0.0))).abs()
}

pub struct Game {
    steering: Steering,
    camera: f32,
    lean: f32,
    next: usize,
    closest: f32,
    traces: [Trace; TAIL],
    contacts: [Option<Contact>; 3],
    first_gate: f32,
    boost: f32,
}

impl Game {
    pub fn new(song: &Song) -> Self {
        Self {
            steering: Steering::default(),
            camera: 0.0,
            lean: 0.0,
            next: 0,
            closest: f32::INFINITY,
            traces: [Trace::default(); TAIL],
            contacts: [None; 3],
            first_gate: song
                .notes
                .iter()
                .find(|n| n.flags & GATE != 0)
                .map_or(f32::INFINITY, |n| n.t),
            boost: 0.0,
        }
    }

    pub fn update(&mut self, f: &Frame, pad: &Pad, run: &mut Run) {
        let prior = self.traces[0];
        if f.auto {
            self.steering.demo(&f.song.notes, f.t);
        } else {
            let pressed = |k| (pad.down(k) || pad.hit(k)) as i8;
            self.steering
                .input(pressed(Key::Right) - pressed(Key::Left), pad.stick, f.dt);
        }
        let lane = self.steering.lane;
        self.camera += (lane - self.camera) * (1.0 - (-18.0 * f.dt).exp());
        let turn = ((lane - prior.lane) / (f.dt.max(0.001) * 12.0)).clamp(-1.0, 1.0);
        self.lean += (turn - self.lean) * (1.0 - (-12.0 * f.dt).exp());
        self.traces.rotate_right(1);
        self.traces[0] = Trace { time: f.t, lane };
        self.boost +=
            ((run.combo as f32 / 20.0).min(1.0) - self.boost) * (1.0 - (-4.5 * f.dt).exp());

        while let Some(&note) = f.song.notes.get(self.next) {
            let gate = note.flags & GATE != 0;
            let intro = note.t < 12.585;
            let window = if gate {
                0.0
            } else if intro {
                0.10
            } else {
                0.078
            };
            if f.t < note.t - window {
                break;
            }
            self.closest = self.closest.min(error(note, window, prior, self.traces[0]));
            let perfect = self.closest <= if gate { GAP - 0.2 } else { 0.51 };
            if f.t < note.t || (!perfect && f.t < note.t + window) {
                break;
            }
            let missed = !perfect && (gate || self.closest > if intro { 1.40 } else { 1.10 });
            let (grade, points, change) = if missed {
                (
                    Grade::Miss,
                    0,
                    if gate {
                        -0.11
                    } else if intro {
                        -0.035
                    } else {
                        -0.055
                    },
                )
            } else if gate {
                (Grade::Perfect, 500, 0.04)
            } else if perfect {
                (Grade::Perfect, 300, 0.020)
            } else {
                (Grade::Good, 120, 0.011)
            };
            let tone = if gate { 3 } else { (note.lane / 2) as u8 % 4 };
            run.judge(grade, points, change, tone);
            self.contacts.rotate_right(1);
            self.contacts[0] = Some(Contact {
                when: f.t,
                lane: if gate { lane } else { note.lane as f32 },
                gate_lane: note.lane as f32,
                color: if missed {
                    RED
                } else if gate {
                    MINT
                } else {
                    hue(f, note.t, self.next)
                },
                perfect,
                missed,
                gate,
            });
            self.next += 1;
            self.closest = f32::INFINITY;
        }
    }

    pub fn draw(&self, f: &Frame, b: &mut Batch, run: &Run) {
        let field = tunnel::Field::new(self, f, run);
        field.draw(b, self, f, run);

        // Chase the glider through its bank. The tail drifts outward first,
        // then the nose lines up with the new lane as the camera catches up.
        let cue = f.cue(SCORE_DURATION);
        let rise = smooth((cue - LAST_PICKUP) / 2.70);
        let spread = smooth((cue - 148.86) / 2.15);
        let drift = (cue - 149.) * 1.05;
        let lane = self.steering.lane - self.camera;
        let turn = self.lean * (1. - rise) + rise * 0.39 * drift.sin();
        let bank = 0.33 * lane * STEP - 0.74 * turn + run.hurt * (f.t * 49.).sin() * 0.25;
        let thrust = (0.22 + 0.49 * self.boost + 0.21 * f.pulse + 0.31 * run.impact).min(1.);
        let orbit = ORBIT - 0.055 * f.pulse - 0.09 * run.impact - 0.42 * rise;
        let center =
            vec3(0.51 * drift.cos() * rise, 0.038 * (f.t * 4.).sin(), PLANE) + radial(lane) * orbit;
        let pitch = 0.35 - 0.085 * run.impact + 0.045 * turn.abs() + 0.06 * drift.sin() * rise;
        let craft = pilot::Glider {
            center,
            size: 0.874 - 0.092 * rise + 0.025 * run.impact,
            time: f.t,
            turn,
            thrust,
            jets: jets(cue),
            flash: run.impact,
            spread,
            hurt: run.hurt,
            rot: Quat::from_rotation_z(bank)
                * Quat::from_rotation_y(-0.36 * turn)
                * Quat::from_rotation_x(pitch),
        };
        field.trails(b, self, f, craft);
        orbit::companion(b, cue, center);
        craft.draw(b);
    }

    pub fn hud(&self, f: &Frame, ui: &Ui, _run: &Run) {
        let cue = f.cue(SCORE_DURATION);
        if cue > 149.0 {
            return;
        }
        let band = band(cue);
        let color = BANDS[band];
        let name = if cue < 11.8 {
            if f.zh {
                "电磁波谱"
            } else {
                "SPECTRUM"
            }
        } else if f.zh {
            [
                "无线电波",
                "微波",
                "红外线",
                "可见光",
                "紫外线",
                "X 射线",
                "伽马射线",
            ][band]
        } else {
            [
                "RADIO",
                "MICROWAVE",
                "INFRARED",
                "VISIBLE",
                "UV",
                "X-RAY",
                "GAMMA",
            ][band]
        };
        // A compact oscilloscope. With the same time axis, more cycles
        // correspond to higher frequency. These are illustrative, not to scale.
        ui.rect(14.0, 67.0, 118.0, 54.0, 14.0, INK);
        ui.text(73.0, 72.0, 16.0, name, WHITE);
        let point = |i: usize| {
            let u = i as f32 / 56.0;
            let phase = TAU * ((1 + band) as f32 * u - f.beat * 0.5);
            vec2(24.0 + u * 98.0, 100.0 + phase.sin() * (5.0 + f.pulse * 2.0))
        };
        for i in 0..56 {
            let (a, b) = (point(i), point(i + 1));
            ui.line(
                a.x,
                a.y,
                b.x,
                b.y,
                2.2,
                if band == 3 { SPECTRUM[i / 8] } else { color },
            );
        }
        for (i, &c) in BANDS.iter().enumerate() {
            let active = i == band || cue < 11.8;
            ui.rect(
                26.0 + i as f32 * 14.0,
                112.0,
                10.0,
                3.5,
                1.5,
                if active { c } else { mix(INK, c, 0.32) },
            );
        }

        if (0.3..3.70).contains(&(self.first_gate - f.t)) {
            ui.rect(443.0, 72.0, 183.0, 32.0, 16.0, INK);
            ui.text(
                534.0,
                78.0,
                17.0,
                if f.zh {
                    "穿过闸门缺口"
                } else {
                    "AIM FOR THE GAP"
                },
                MINT,
            );
        }
        let Some(note) = f.song.notes.get(self.next) else {
            return;
        };
        let distance = delta(self.steering.lane, note.lane as f32);
        let gate = note.flags & GATE != 0;
        if distance.abs() <= if gate { GAP - 0.2 } else { 0.55 } {
            return;
        }
        // The number of chevrons indicates one, two, or three-plus lanes.
        // Stop asking the player to steer once they are clear of a gate.
        let side = distance.signum();
        let color = if gate { MINT } else { GOLD };
        let count = distance.abs().round().clamp(1.0, 3.0) as i32;
        for (width, c) in [(12.0, INK), (6.0, color)] {
            for i in 0..count {
                let x = 320.0 + side * (163.0 + 15.5 * i as f32 + 4.0 * f.pulse);
                ui.disc(x + side * 9.5, 344.0, width * 0.5, c);
                for y in [-11.0, 11.0] {
                    ui.line(x, 344.0 + y, x + side * 9.5, 344.0, width, c);
                    ui.disc(x, 344.0 + y, width * 0.5, c);
                }
            }
        }
    }
}

pub fn mascot(b: &mut Batch, center: Vec3, size: f32, time: f32) {
    let rot = Quat::from_rotation_z(0.215 + 0.11 * (time * 1.75).sin())
        * Quat::from_rotation_y(0.411 + 0.177 * (time * 1.07).sin())
        * Quat::from_rotation_x(0.91);
    pilot::Glider {
        center,
        size: size * 0.80,
        time,
        turn: 0.095,
        thrust: 0.74,
        jets: jets(0.),
        flash: 0.,
        spread: 0.,
        hurt: 0.,
        rot,
    }
    .draw(b);
}

/// Live steering sample on the guide. The fan is behind the craft and
/// curves out of the bank, opposite to the direction of the nose.
pub fn preview(b: &mut Batch, center: Vec3, size: f32, time: f32, turn: f32) {
    let turn = turn.clamp(-1., 1.);
    let rot = Quat::from_rotation_z(-0.56 * turn + 0.055 * (time * 1.72).sin())
        * Quat::from_rotation_y(-0.39 * turn + 0.08 * (time * 1.06).cos())
        * Quat::from_rotation_x(0.69 + 0.16 * turn.abs());
    let glider = pilot::Glider {
        center: center + vec3(turn * 0.116, 0.05 * (time * 2.13).sin(), 0.) * size,
        size: size * 0.70,
        time,
        turn,
        rot,
        thrust: 0.52 + 0.47 * turn.abs(),
        jets: jets(0.),
        flash: 0.,
        spread: 0.,
        hurt: 0.,
    };
    let rear = center - Vec3::Z * size * 0.51;
    for i in 0usize..15 {
        let d = i as f32 - 7.;
        let a = d * 0.125 - turn * 0.48;
        let hue = SPECTRUM[i.div_ceil(2).min(6)];
        let pulse = (0.5 + 0.5 * (time * 5. - d * 0.64).sin()).powi(2);
        let bright = (1.0 - (d / 9.).abs()) * (0.54 + 0.46 * pulse);
        let ray = |rad: f32, theta: f32| rear + radial(theta / STEP) * rad * size;
        let span = 1.26 + 0.12 * bright + 0.14 * turn.abs();
        let color = mix(hue, WHITE, 0.09 + 0.51 * bright);
        b.quad(
            ray(0.84, a - 0.021),
            ray(0.84, a + 0.021),
            ray(span, a + 0.039),
            ray(span, a - 0.039),
            color,
        );
        b.glow(ray(span, a), 0.16 * size, hue, 0.63 * bright);
    }
    glider.draw(b);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_short_route_and_detects_crossings_on_both_sides_of_the_seam() {
        assert_eq!(delta(15.0, 1.0), 2.0);
        assert_eq!(delta(1.0, 15.0), -2.0);
        let note = Note {
            t: 1.0,
            lane: 0,
            flags: 0,
        };
        let a = Trace {
            time: 0.95,
            lane: 15.0,
        };
        let b = Trace {
            time: 1.05,
            lane: 17.0,
        };
        assert!(error(note, 0.0, a, b) < 0.001);
        assert!(error(note, 0.08, a, b) < 0.001);
        let late = Trace {
            time: 1.20,
            lane: 17.0,
        };
        assert!(error(note, 0.0, a, late) > 0.55);
    }

    #[test]
    fn tap_and_hold_are_consistent_across_device_frame_rates() {
        for fps in [30, 60, 120] {
            let mut steering = Steering::default();
            let dt = 1.0 / fps as f32;
            steering.input(-1, -1.0, dt);
            for _ in 0..fps / 5 {
                steering.input(0, 0.0, dt);
            }
            assert_eq!(steering.lane, -1.0);
            for _ in 0..fps / 3 {
                steering.input(1, 1.0, dt);
            }
            for _ in 0..fps / 5 {
                steering.input(0, 0.0, dt);
            }
            assert_eq!(steering.lane, 3.0);
        }
    }

    fn fly(song: &Song, index: usize, hz: f32, reaction: f32, follow_gap: bool) {
        let mut game = Game::new(song);
        let mut run = Run::default();
        let mut wait_until = 0.0;
        for frame in 1..=(song.duration * hz) as usize {
            let Some(note) = song.notes.get(game.next) else {
                break;
            };
            let t = frame as f32 / hz;
            let dir = delta(game.steering.lane, note.lane as f32);
            // Follow the arrows with a delay after each pickup. A pilot
            // following the gap stops steering at its nearer edge.
            let stop = if follow_gap && note.flags & GATE != 0 {
                GAP - 0.2
            } else {
                0.50
            };
            let pad = if t < wait_until || dir.abs() <= stop {
                Pad::default()
            } else {
                Pad::press(&[if dir < 0.0 { Key::Left } else { Key::Right }])
            };
            let f = song.frame(t, 1.0 / hz, false, false);
            let cursor = game.next;
            run.tick(f.dt);
            game.update(&f, &pad, &mut run);
            if game.next != cursor {
                assert_eq!(
                    run.perfect as usize, game.next,
                    "song {index}, {hz} Hz at {note:?}"
                );
                wait_until = t + reaction;
            }
        }
        assert_eq!(
            run.perfect as usize,
            song.notes.len(),
            "song {index}, {hz} Hz"
        );
        assert_eq!(run.misses, 0);
    }

    #[test]
    fn every_star_and_gate_is_reachable_with_the_d_pad() {
        let song = crate::game::Track::Spectrum.load();
        for hz in [30., 60., 120.] {
            fly(&song, 1, hz, 0.060, false);
        }
    }

    #[test]
    fn album_flights_follow_the_recording_and_leave_a_clear_sunrise() {
        for index in 0..crate::library::catalog().tracks.len() {
            let mut song = crate::library::chart(index).unwrap();
            let beats = song.beats.clone();
            let duration = song.duration;
            arrange(&mut song, index);
            assert_eq!(song.beats, beats);
            assert_eq!(song.duration, duration);
            assert_eq!(song.notes[0].lane, 0);
            let finish = duration * LAST_PICKUP / SCORE_DURATION;
            let last = song.notes.last().unwrap().t;
            assert!(
                (finish - 2.0..=finish + 0.001).contains(&last),
                "song {index} ends at {last}, expected {finish}"
            );
            let mut gates = 0;
            let mut directions = 0;
            for pair in song.notes.windows(2) {
                let [a, b] = [pair[0], pair[1]];
                assert!((0..16).contains(&b.lane));
                assert!(b.t - a.t >= 0.299, "song {index}: {a:?} then {b:?}");
                let step = delta(a.lane as f32, b.lane as f32);
                assert!(step.abs() <= 4.);
                directions |= if step < 0. {
                    1
                } else if step > 0. {
                    2
                } else {
                    0
                };
                let k = beats.partition_point(|t| *t < b.t);
                let expected = if b.flags == HALF {
                    (beats[k - 1] + beats[k]) * 0.5
                } else {
                    beats[k]
                };
                assert_eq!(b.t, expected);
                if b.flags == GATE {
                    gates += 1;
                    assert!(
                        k.is_multiple_of(4) && step.abs() >= 3. && b.t - a.t >= 0.55,
                        "song {index}: {a:?} then {b:?}"
                    );
                }
            }
            assert!(gates >= 3 && directions == 3, "song {index}");
            fly(&song, index, 30., 0.15, true);
            fly(&song, index, 60., 0.15, false);
        }
    }

    #[test]
    fn band_sequence_follows_the_sung_names() {
        for times in [
            [12.1, 15.6, 19.7, 23.4, 69.0, 72.5, 76.5],
            [104.1, 104.7, 107.9, 109.0, 110.9, 111.8, 112.3],
        ] {
            assert_eq!(times.map(band), [0, 1, 2, 3, 4, 5, 6]);
        }
    }
}
