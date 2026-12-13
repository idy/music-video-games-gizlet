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
    pub weight: f32,
    pub windup: f32,
    pub wink: f32,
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
        let hush = passage(cue.lyrics, 94.56, FREEZE, 100.20, 100.64);
        let hold = passage(cue.lyrics, 94.72, FREEZE, SWAY, SWAY + 0.35);
        let pose_held = hold
            * if self.freeze == Freeze::Broken {
                0.2
            } else {
                1.0
            };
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
        let step = gesture(right, 0.11, 0.41) - gesture(left, 0.11, 0.41);
        let mut prep = [0.0_f32; 4];
        let mut crouch = 0.0_f32;
        // Plant the non-stepping foot in advance. Only the input produces
        // the weight transfer, light burst and follow-through.
        for (id, n) in f.song.notes.iter().enumerate().skip(self.head) {
            if n.t > t + 0.26 {
                break;
            }
            if self.done[id] || n.t <= t {
                continue;
            }
            let amount = (PI * (n.t - t) / 0.26).sin().max(0.);
            if n.flags & 2 != 0 {
                crouch = crouch.max(amount);
            } else {
                let k = n.lane as usize;
                prep[k] = prep[k].max(amount);
            }
        }
        // Rock onto the supporting skate, then throw the weight onto
        // the new foot on contact. The free heel stays off the ice briefly.
        let balance = prep[3] - prep[0];
        let mut lift = [prep[0], prep[3]];
        let free_foot = usize::from(dancer == 1);
        lift[free_foot] = lift[free_foot].max(0.89 * pose_held);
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
        // A missed edge takes a single partner off balance. A new
        // successful move catches the skater even before the slide ends.
        let missed = self.missed.into_iter().fold(NEVER, f32::max);
        let recovered = self.hit.into_iter().any(|h| h > missed);
        let culprit = 1 + (run.misses as usize % 2);
        let stumble = if !recovered && (dancer == 0 || dancer == culprit) {
            passage(t - missed, 0.0, 0.097, 0.159, 0.49)
        } else {
            0.
        };
        let slip = stumble.max(run.hurt * run.hurt * 0.54);
        let slip_side = if run.misses.is_multiple_of(2) {
            1.0
        } else {
            -1.0
        };
        let slap = gesture(clap, 0.104, 0.229);
        let wing = gesture(flap, 0.109, 0.361);
        let hop = passage(flap, 0.0, 0.109, 0.127, 0.333);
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
        let stomp = fade(left, 0.183).max(fade(right, 0.183));
        let land = stomp
            .max(fade(age - 0.345, 0.197))
            .max(crouch * 0.83)
            .max(fade(flap - 0.325, 0.133) * 0.57)
            .max(0.45 * slap);
        let blink = (beat + 0.61 * dancer as f32).rem_euclid(8.0);
        let eyelid = passage(blink, 0.0, 0.16, 0.27, 0.49);
        let joy = jump.max(duet).max(swell * 0.54).max(0.68 * slap);
        let looking_up = passage(cue.lyrics, 94.60, FREEZE, 100.05, 100.79);
        let profile = 0.42 * (beat * PI * 0.125).sin() + 0.25 * step - 0.29 * duet;
        let partner = match dancer {
            1 => 1.0,
            2 => -1.0,
            _ => 0.0,
        };
        let focus = passage(cue.lyrics, 93.50, 94.84, 95.43, 96.62);
        let part = passage(cue.lyrics, SWAY, 98.71, 99.60, 100.81);
        let turnout = if dancer == 0 { 2.82 } else { partner * 2.39 };
        let reach = 0.88 * part + (0.69 + 0.11 * partner) * pose_held;
        let anticipation = 0.81 * prep[2] - 0.38 * prep[1] + 0.59 * crouch;
        let happy = ((self.accent - t).abs() < 0.29
            || self.hits.is_multiple_of(self.routine.recruit_every))
            && self.hits > 0;
        let wink = if happy { step * (1.0 - hush) } else { 0.0 };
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
            glance: (-0.22 * profile + 0.19 * step + 0.31 * focus - 0.19 * balance)
                * (1.0 - pose_held)
                + 0.12 * partner
                - 0.32 * part
                + 0.16 * partner * finale,
            look: (0.55 * step + 0.7 * focus - profile + 0.31 * balance).clamp(-1.0, 1.0),
            pitch: -0.37 * looking_up - 0.16 * focus * (1.0 - pose_held) + bob * 0.078
                - 0.13 * swell
                + 0.088 * slap
                - 0.08 * jump
                + 0.129 * embrace,
            lean: (swing - step * 0.25 + balance * 0.18) * (1.0 - hush) * (1.0 - finale)
                + slip * 0.43 * slip_side
                + 0.08 * part
                + 0.086 * partner * finale
                + if dancer == 1 {
                    0.14 * pose_held
                } else {
                    -0.14 * pose_held
                },
            jump: jump * 0.31 + duet * 0.112 + swell * 0.167 + 0.117 * hop * (1.0 - duet),
            step,
            weight: 0.116 * step - 0.076 * balance - 0.14 * slip_side * stumble,
            windup: anticipation,
            wink,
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
            wind: 0.15 * quiet + 0.116 * step + 0.14 * jump + 0.17 * swell + 0.105 * wing,
            glide: dip,
        }
    }

    pub(super) fn perform(&self, f: &Frame, b: &mut Batch, run: &Run) {
        let cue = self.routine.cues(f.t);
        let hero = self.pose(f, run, 0);
        cast_shadow(b, Vec3::X * hero.weight, 1.0, hero.jump, hero.quiet);
        let contacts = penguin(b, Vec3::ZERO, 1.0, &hero, 0xff3543, true);
        self.bursts(b, f.t, contacts);
        for i in 0..2 {
            if self.joined[i] == NEVER {
                continue;
            }
            let side = if i == 0 { -1.0 } else { 1.0 };
            let joined = f.t - self.joined[i];
            let arrive = smooth(joined / 0.66);
            let away = solo(cue.lyrics);
            let end = smooth((cue.bow - GRAND) / 1.85);
            let point = vec3(
                side * (1.368 + 1.08 * (1.0 - arrive) + 4.16 * away - 0.509 * end),
                0.0,
                -0.76 - 1.06 * away + 0.79 * end - 0.91 * (1. - arrive),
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
            let cheer = passage(joined, 0.32, 0.57, 0.71, 1.11);
            p.jump += 0.39 * (PI * arrive).sin();
            p.yaw -= side * (0.14 + 1.62 * (1.0 - arrive));
            p.lean += side * (0.20 * smooth((cue.bow - 134.08) / 0.75) + 0.22 * cheer);
            p.bow += 0.62 * (1. - arrive);
            p.flap = p.flap.max(0.94 * cheer);
            p.blink = p.blink.max(cheer);
            p.vocal = p.vocal.max(0.86 * cheer);
            let flash = self
                .hit
                .into_iter()
                .map(|at| fade(f.t - at - 0.048 * (i + 1) as f32, 0.34))
                .fold(0., f32::max);
            let tint = [0x14e2cb, 0xffab26][i];
            if flash > 0.01 || cheer > 0.01 {
                let strength = flash.max(cheer);
                b.ring(
                    point + Vec3::Y * 0.019,
                    Vec3::Y,
                    0.66 - 0.34 * strength,
                    0.043 * strength,
                    tint,
                );
                b.glow(point + Vec3::Y * 0.035, 0.79, tint, 0.37 * strength);
            }
            cast_shadow(b, point, 0.63, p.jump, p.quiet);
            penguin(b, point, 0.63, &p, tint, false);
        }
        for i in 2..FRIENDS {
            if self.joined[i] == NEVER {
                break;
            }
            let side = if i % 2 == 0 { -1.0 } else { 1.0 };
            let phase = hero.beat * PI - 0.47 * i as f32;
            let delay = 0.018 * (i - 2) as f32;
            let behind = f.t - delay;
            let step = gesture(behind - self.hit[3], 0.06, 0.35)
                - gesture(behind - self.hit[0], 0.06, 0.35);
            let flap = gesture(behind - self.hit[1], 0.09, 0.32);
            let clap = gesture(behind - self.hit[2], 0.069, 0.224);
            let leap = passage(behind - self.jump, 0.0, 0.13, 0.18, 0.35);
            let salute = passage(
                cue.bow - 0.055 * (i / 2) as f32,
                133.98,
                134.38,
                134.62,
                135.28,
            );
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
            let arrive = smooth((f.t - self.joined[i]) / 0.36);
            let bounce = (PI * arrive).sin();
            let bow = passage(cue.bow - delay, 132.92, 133.56, 134.02, 134.78);
            let at = vec3(
                side * (1.299 - 0.236 * (i / 2) as f32) + phase.sin() * 0.012 + 0.028 * step,
                0.139
                    + 0.041 * phase.cos().abs()
                    + 0.052 * flap
                    + 0.044 * bow
                    + 0.117 * leap
                    + 0.079 * salute
                    + 0.143 * bounce,
                1.68 - 0.17 * bow - 0.22 * bounce,
            );
            let movement = Chick {
                phase,
                step,
                flap: flap.max(leap).max(salute),
                clap,
                bow,
                happy: hero.embrace.max(bow).max(salute).max(leap),
            };
            chick(b, at, &movement, COLORS[i % 4], (1.0 - wave) * arrive);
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
struct Chick {
    phase: f32,
    step: f32,
    flap: f32,
    clap: f32,
    bow: f32,
    happy: f32,
}

fn chick(b: &mut Batch, at: Vec3, m: &Chick, color: u32, k: f32) {
    if k < 0.06 {
        return;
    }
    let at = at - Vec3::Y * (1.0 - k) * 0.121;
    let q = Quat::from_rotation_z(-m.step * 0.39 + 0.098 * m.phase.sin())
        * Quat::from_rotation_x(m.bow * 0.65);
    let pos = |x, y, z| at + q * vec3(x, y, z) * k;
    b.dot(at, 0.133 * k, 0x212d61);
    b.ball(pos(0.0, 0.004, 0.063), vec3(0.101, 0.098, 0.083) * k, SNOW);
    b.dot(pos(0.0, 0.029, 0.151), 0.029 * k, GOLD);
    b.dot(pos(0.0, 0.124, 0.021), 0.041 * k, color);
    for s in [-1.0_f32, 1.0] {
        let eye = pos(s * 0.043, 0.054, 0.132);
        if m.happy > 0.55 {
            let half = Vec3::X * (0.025 * k);
            b.tri(eye - half, eye + half, eye + Vec3::Y * (0.021 * k), INK);
        } else {
            b.dot(eye, 0.021 * k, INK);
        }
        let kick = (s * m.step).max(0.);
        b.dot(
            pos(s * 0.054, -0.091 + 0.039 * kick, 0.071 + 0.045 * kick),
            0.035 * k,
            SOLE,
        );
        b.rod(
            pos(s * 0.087, 0.0, 0.02),
            pos(
                s * (0.112 - 0.091 * m.clap),
                m.phase.sin() * 0.053 * s * (1. - m.clap) + 0.101 * m.flap,
                0.064 + 0.095 * m.clap,
            ),
            0.024 * k,
            BLUE,
        );
    }
}

/// The guide uses the same foot, flipper and head rig as the dance floor.
pub fn preview(b: &mut Batch, center: Vec3, size: f32, time: f32, action: usize, power: f32) {
    let beat = time * 2.65;
    let k = power.clamp(0.0, 1.0);
    let step = match action {
        0 => -k,
        3 => k,
        _ => 0.0,
    };
    let flap = if action == 1 { k } else { 0.0 };
    let clap = if action == 2 { (k * 1.9).min(1.0) } else { 0.0 };
    let pose = Pose {
        beat,
        step,
        weight: 0.089 * step,
        wink: step,
        flap,
        clap,
        lean: 0.073 * (beat * PI * 0.5).sin() - step * 0.22,
        yaw: step * 0.34 + 0.14 * (beat * PI * 0.25).sin(),
        glance: step * 0.13,
        look: step,
        lift: [(-step).max(0.), step.max(0.)],
        pitch: 0.06,
        vocal: 0.21 + 0.69 * k,
        bob: 0.5 - 0.5 * (beat * TAU).cos(),
        wind: 0.11 + 0.13 * k,
        jump: flap * 0.13,
        blink: smooth((clap - 0.56) * 2.4),
        ..Default::default()
    };
    let contacts = penguin(b, center - Vec3::Y * size, size, &pose, 0xff3543, true);
    if k > 0.01 {
        let c = COLORS[action];
        match action {
            0 | 3 => {
                let at = contacts.shoes[action / 3];
                b.glow(at + Vec3::Z * 0.19 * size, 0.55 * size, c, 0.68 * k);
                b.ring(
                    at - Vec3::Y * 0.05 * size,
                    Vec3::Y,
                    (0.61 - 0.28 * k) * size,
                    0.05 * k * size,
                    c,
                );
            }
            1 => {
                for wing in contacts.wings {
                    b.glow(wing, 0.51 * size, c, 0.72 * k);
                }
            }
            _ => b.glow(contacts.chest, 0.49 * size, c, 0.77 * k),
        }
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
    fn practice_inputs_have_distinct_physical_reactions() {
        let song = Track::Penguin.load();
        let [left, wing, clap, right] = PADS.map(|key| {
            let mut game = Game::new(&song);
            let mut run = Run::default();
            game.update(
                &song.frame(0.5, 0.016, false, false),
                &Pad::press(&[key]),
                &mut run,
            );
            let p = game.pose(&song.frame(0.58, 0.016, false, false), &run, 0);
            assert_eq!(run.score, 0);
            p
        });
        assert!(left.weight < -0.1 && right.weight > 0.1);
        assert!(wing.flap > 0.95 && wing.jump > 0.065 && wing.clap == 0.);
        assert!(clap.clap > 0.95 && clap.flap == 0. && clap.jump == 0.);
    }

    #[test]
    fn freeze_holds_a_one_foot_pose_until_the_sway() {
        let song = Track::Penguin.load();
        let game = Game::new(&song);
        let pose = |time| game.pose(&song.frame(time, 0.016, false, false), &Run::default(), 0);
        let held = pose(FREEZE + 0.06);
        let last = pose(SWAY - 0.03);
        assert!(held.lift[0] > 0.85 && held.reach > 0.6);
        assert_eq!(
            (held.yaw, held.lean, held.lift),
            (last.yaw, last.lean, last.lift)
        );
        assert!(pose(SWAY + 0.47).lift[0] < 0.05);
    }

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
