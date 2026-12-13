use super::{sculpt::penguin, *};

const INK: u32 = 0x101b42;
const BLUE: u32 = 0x183462;
const SNOW: u32 = 0xfff9ec;
const SOLE: u32 = 0xf99b25;
const GOLD: u32 = 0xffbe25;

#[derive(Default)]
pub(super) struct Pose {
    pub beat: f32,
    pub bob: f32,
    pub yaw: f32,
    pub lean: f32,
    pub jump: f32,
    pub step: f32,
    pub lift: [f32; 2],
    pub flap: f32,
    pub clap: f32,
    pub land: f32,
    pub bow: f32,
    pub vocal: f32,
    pub slip: f32,
    pub blink: f32,
    pub sad: f32,
    pub glance: f32,
    pub look: f32,
    pub pitch: f32,
    pub reach: f32,
    pub quiet: f32,
    pub wind: f32,
    pub glide: f32,
    pub embrace: f32,
}

fn gesture(age: f32, hold: f32, end: f32) -> f32 {
    if age < 0.0 {
        return 0.0;
    }
    smooth(0.45 + age * 12.0) * (1.0 - smooth((age - hold) / (end - hold)))
}

impl Game {
    fn pose(&self, f: &Frame, run: &Run, dancer: usize) -> Pose {
        let delay = dancer as f32 * 0.048;
        let t = f.t - delay;
        let cue = self.routine.cues(t);
        let beat = f.beat - delay * self.routine.beats_per_second;
        let quiet = night(self.routine.cues(f.t).lyrics);
        let hush = passage(cue.lyrics, 94.83, 95.55, 100.20, 100.64);
        let swell = passage(cue.lyrics, 106.38, 106.90, 107.13, 107.47);
        let finale = smooth((cue.bow - GRAND) / 0.45);
        let fever = !self.routine.catalog && (FEVER..LAST_CHORUS).contains(&f.t);
        let times = if dancer == 0 { self.pressed } else { self.hit };
        let mut ages = times.map(|at| t - at);
        // A call and response in the unscored intro teaches clap and step.
        if cue.intro < 7.5 {
            for (i, at) in [5.05_f32, 2.72, 3.49, 5.76].into_iter().enumerate() {
                if cue.intro >= at {
                    ages[i] = ages[i].min(cue.intro - at);
                }
            }
        }
        let [left, flap, clap, right] = ages;
        let step = gesture(right, 0.075, 0.34) - gesture(left, 0.075, 0.34);
        let mut lift = [0.0_f32; 2];
        // Plant the non-stepping foot in advance. Only the input produces
        // the weight transfer, light burst and follow-through.
        for (id, n) in f.song.notes.iter().enumerate().skip(self.head) {
            if n.t > t + 0.26 {
                break;
            }
            if self.done[id] || n.t <= t || n.flags & 2 != 0 {
                continue;
            }
            if n.lane == 0 || n.lane == 3 {
                let k = (n.lane / 3) as usize;
                lift[k] = (PI * (n.t - t) / 0.26).sin();
            }
        }
        let age = t - self.jump;
        let jump = if (0.0..0.35).contains(&age) {
            let u = age / 0.35;
            4.0 * u * (1.0 - u)
        } else {
            0.0
        };
        let duet = gesture(t - self.duet, 0.16, 0.42);
        let bow = passage(cue.bow, 132.80, 133.49, 134.06, 134.99);
        let bob = (0.5 - 0.5 * (beat * TAU).cos()) * (1.0 - hush) * (1.0 - finale);
        let energetic = if self.routine.catalog {
            fade(t - self.accent, 1.3) > 0.0
        } else {
            chorus(t)
        };
        let swing = (beat * PI * 0.5).sin() * if energetic { 0.122 } else { 0.079 };
        let slip = run.hurt * run.hurt;
        let slap = gesture(clap, 0.10, 0.265);
        let wing = gesture(flap, 0.085, 0.345);
        // Show the dark back on "back", turning forward in time for
        // "bright belly". The swim lines tip a successful flap forward.
        let turn = if self.routine.catalog {
            // A paired wing-and-clap cue earns a pirouette.
            TAU * smooth((t - self.duet) / 0.61)
        } else {
            TAU * smooth((t - 19.69) / 0.72)
        };
        let swimming = (self.routine.catalog && energetic)
            || (51.57..59.85).contains(&cue.lyrics)
            || (92.13..94.55).contains(&cue.lyrics);
        let dip = if swimming { 0.57 * wing } else { 0.0 };
        let vocal = f
            .song
            .line(t)
            .and_then(|line| line.iter().find(|w| w.s <= t && t < w.e))
            .map_or(0.0, |word| {
                let span = (word.e - word.s).clamp(0.06, 0.32);
                (PI * ((t - word.s) / span).min(1.0)).sin().max(0.0)
            });
        let mut land = fade(left, 0.165).max(fade(right, 0.165));
        land = land.max(fade(age - 0.345, 0.19));
        let blink = (beat + 0.61 * dancer as f32).rem_euclid(8.0);
        let eyelid = passage(blink, 0.0, 0.16, 0.27, 0.49);
        let joy = jump.max(duet).max(swell * 0.54).max(0.68 * slap);
        let looking_up = passage(cue.lyrics, 94.86, 96.30, 100.05, 100.79);
        let profile = 0.42 * (beat * PI * 0.125).sin() + 0.25 * step - 0.29 * duet;
        let partner = match dancer {
            1 => 1.0,
            2 => -1.0,
            _ => 0.0,
        };
        let focus = passage(cue.lyrics, 93.50, 94.84, 95.43, 96.62);
        let part = passage(cue.lyrics, 97.28, 98.71, 99.60, 100.81);
        let turnout = if dancer == 0 { 2.82 } else { partner * 2.39 };
        let reach = 0.79 * part;
        let embrace = smooth((cue.bow - 134.20) / 0.94);
        let turn_in = smooth((cue.bow - 132.52) / 0.75) * partner * 0.55;
        Pose {
            beat,
            bob,
            yaw: turn
                + self.spin
                + profile * (1.0 - hush) * (1.0 - finale)
                + turnout * looking_up
                + turn_in,
            glance: -0.22 * profile + 0.19 * step + 0.31 * focus + 0.12 * partner - 0.32 * part,
            look: (0.45 * step + 0.7 * focus - profile).clamp(-1.0, 1.0),
            pitch: -0.37 * looking_up - 0.16 * focus + bob * 0.068 - 0.13 * swell,
            lean: (swing - step * 0.21) * (1.0 - hush) * (1.0 - finale)
                + slip * 0.35
                + 0.08 * part
                + 0.086 * partner * finale,
            jump: jump * 0.232 + duet * 0.096 + swell * 0.138,
            step,
            lift,
            flap: wing
                .max(jump)
                .max(duet)
                .max(swell)
                .max(if fever { 0.53 } else { 0.0 }),
            clap: slap * (1.0 - duet) * (1.0 - swell),
            land,
            bow: bow + dip + if dancer > 0 { 0.42 * focus } else { 0.0 },
            vocal: vocal * (1.0 - hush),
            slip,
            blink: eyelid
                .max(smooth(joy * 1.35))
                .max(bow)
                .max(slip)
                .max(embrace),
            embrace: if dancer == 0 && self.joined[1] != NEVER {
                embrace
            } else {
                0.0
            },
            sad: (hush + bow + slip).min(1.0),
            reach,
            quiet,
            wind: 0.15 * quiet + 0.08 * step + 0.092 * jump + 0.17 * swell,
            glide: dip,
        }
    }

    pub(super) fn perform(&self, f: &Frame, b: &mut Batch, run: &Run) {
        let cue = self.routine.cues(f.t);
        let hero = self.pose(f, run, 0);
        cast_shadow(b, Vec3::ZERO, 1.0, hero.jump, hero.quiet);
        penguin(b, Vec3::ZERO, 1.0, &hero, 0xff3543, true);
        for i in 0..2 {
            if self.joined[i] == NEVER {
                continue;
            }
            let side = if i == 0 { -1.0 } else { 1.0 };
            let arrive = smooth((f.t - self.joined[i]) / 0.57);
            let away = solo(cue.lyrics);
            let end = smooth((cue.bow - GRAND) / 1.85);
            let point = vec3(
                side * (1.373 + 1.2 * (1.0 - arrive) + 4.16 * away - 0.497 * end),
                0.0,
                -0.76 - 1.06 * away + 0.71 * end,
            );
            if away > 0.97 {
                continue;
            }
            // The two halves of the rink drift apart as the music softens.
            if away > 0.01 || arrive < 1.0 {
                let base = point - Vec3::Y * 0.022;
                b.cone(
                    base - Vec3::Y * 0.33,
                    base,
                    0.34,
                    0.568,
                    mix(0x8de5ff, 0x2f6593, hero.quiet),
                );
                b.ring(
                    base + Vec3::Y * 0.003,
                    Vec3::Y,
                    0.528,
                    0.032,
                    mix(0xdcefff, 0x76b1cf, hero.quiet),
                );
            }
            let mut p = self.pose(f, run, i + 1);
            p.jump += 0.42 * (PI * arrive).sin();
            p.yaw -= side * (0.14 + TAU * (1.0 - arrive));
            p.lean += side * 0.27 * smooth((cue.bow - 134.08) / 0.75);
            cast_shadow(b, point, 0.63, p.jump, p.quiet);
            penguin(b, point, 0.63, &p, [0x14e2cb, 0xffab26][i], false);
        }
        for i in 2..FRIENDS {
            if self.joined[i] == NEVER {
                break;
            }
            let side = if i % 2 == 0 { -1.0 } else { 1.0 };
            let phase = hero.beat * PI - 0.47 * i as f32;
            let wave = passage(
                cue.lyrics - (i - 2) as f32 * 0.062,
                94.71,
                95.43,
                105.72,
                106.37,
            );
            if wave > 0.97 {
                continue;
            }
            let arrive = smooth((f.t - self.joined[i]) / 0.31);
            let at = vec3(
                side * (1.326 - 0.242 * (i / 2) as f32) + phase.sin() * 0.015,
                0.139 + 0.044 * phase.cos().abs() + 0.052 * hero.flap + 0.046 * hero.bow,
                1.72 - 0.17 * hero.bow,
            );
            chick(b, at, phase, COLORS[i % 4], (1.0 - wave) * arrive);
        }
    }
}

fn cast_shadow(b: &mut Batch, p: Vec3, size: f32, jump: f32, quiet: f32) {
    let r = size * (1.0 - jump * 0.68);
    for (height, spread, color) in [(0.005, 0.66, 0x78acdf), (0.01, 0.48, 0x5075be)] {
        let center = p + vec3(0.0, height, 0.062);
        let edge = |a: f32| center + vec3(a.cos(), 0.0, 0.57 * a.sin()) * (r * spread);
        let mut prev = edge(0.0);
        for i in 1..=22 {
            let next = edge(i as f32 * TAU / 22.0);
            b.tri(center, prev, next, mix(color, 0x0f1936, quiet));
            prev = next;
        }
    }
}

// The smallest recruits make a chorus line along the lip of the rink.
fn chick(b: &mut Batch, at: Vec3, phase: f32, color: u32, k: f32) {
    if k < 0.06 {
        return;
    }
    let at = at - Vec3::Y * (1.0 - k) * 0.121;
    let pos = |x, y, z| at + vec3(x, y, z) * k;
    b.dot(at, 0.133 * k, 0x212d61);
    b.ball(pos(0.0, 0.004, 0.063), vec3(0.101, 0.098, 0.083) * k, SNOW);
    b.dot(pos(0.0, 0.029, 0.151), 0.029 * k, GOLD);
    b.dot(pos(0.0, 0.124, 0.021), 0.041 * k, color);
    for s in [-1.0_f32, 1.0] {
        b.dot(pos(s * 0.043, 0.054, 0.132), 0.021 * k, INK);
        b.dot(pos(s * 0.054, -0.091, 0.071), 0.035 * k, SOLE);
        b.rod(
            pos(s * 0.087, 0.0, 0.02),
            pos(s * 0.122, phase.sin() * 0.067 * s, 0.064),
            0.024 * k,
            BLUE,
        );
    }
}

pub fn mascot(b: &mut Batch, center: Vec3, size: f32, time: f32) {
    let beat = time * 2.65;
    let pose = Pose {
        beat,
        lean: -0.115 + 0.052 * (beat * PI * 0.5).sin(),
        yaw: -0.45 + 0.25 * (beat * PI * 0.25).sin(),
        pitch: 0.086,
        vocal: 0.56,
        bob: 0.53,
        wind: 0.12,
        flap: 0.83 + 0.15 * (beat * PI).sin(),
        lift: [0.88, 0.0],
        ..Default::default()
    };
    penguin(b, center - Vec3::Y * size, size, &pose, 0xff3543, true);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Track;

    #[test]
    fn the_solo_and_the_bow_leave_room_for_the_notes() {
        let song = Track::Penguin.load();
        assert!(song
            .notes
            .iter()
            .all(|n| n.t + WINDOW < FREEZE - 0.38 || n.t >= LAST_CHORUS - 0.01));
        assert!(song.notes.last().unwrap().t + WINDOW < GRAND - 0.13);
        let mut game = Game::new(&song);
        let mut run = Run::default();
        for step in 0..=8100 {
            let f = song.frame(step as f32 / 60.0, 1.0 / 60.0, false, true);
            game.update(&f, &Pad::default(), &mut run);
            let p = game.pose(&f, &run, 0);
            if step == 5960 {
                assert!(p.yaw.cos() < -0.8 && p.pitch < -0.25 && solo(f.t) > 0.99);
            } else if step == 6422 {
                assert!(p.flap > 0.9 && solo(f.t) < 0.01 && p.yaw.cos() > 0.6);
            } else if step == 8040 {
                assert!(p.bow > 0.9 && p.blink > 0.9);
            }
        }
    }
}
