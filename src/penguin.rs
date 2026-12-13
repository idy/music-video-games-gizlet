use crate::prelude::*;

mod cast;
mod cues;
mod routine;
mod sculpt;
mod stage;

pub use routine::arrange;
use routine::{Cues, Routine};

const PADS: [Key; 4] = [Key::L1, Key::Left, Key::A, Key::R1];
const COLORS: [u32; 4] = [0x40dcff, 0xff76ba, 0xffca46, 0x6dfa9e];
const WINDOW: f32 = 0.180;
const PERFECT: f32 = 0.078;
const NEVER: f32 = -10.0;
const FRIENDS: usize = 12;

// Vocal landmarks in Penguin Steps. The instrumental break has no chart notes.
const FREEZE: f32 = 95.080;
const SWAY: f32 = 97.303;
const REST: f32 = 98.044;
const FEVER: f32 = 100.430;
const LAST_CHORUS: f32 = 106.800;
const GRAND: f32 = 132.500;

// Unlit vertex gradients keep the distant ice and sky soft while the live
// key light picks out the silhouettes on the dance floor.
fn wash(b: &mut Batch, p: [Vec3; 4], shades: [u32; 4]) {
    for ids in [[0, 1, 2], [0, 2, 3]] {
        b.gradient(ids.map(|i| p[i]), [Vec3::ZERO; 3], ids.map(|i| shades[i]));
    }
}

fn chorus(t: f32) -> bool {
    (32.08..50.85).contains(&t) || (69.62..86.53).contains(&t) || (LAST_CHORUS..122.94).contains(&t)
}

fn fade(age: f32, length: f32) -> f32 {
    if age < 0.0 {
        0.0
    } else {
        (1.0 - age / length).max(0.0)
    }
}

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

// The night section and the last bow are shared by light, camera and cast.
fn passage(t: f32, a: f32, b: f32, c: f32, d: f32) -> f32 {
    smooth((t - a) / (b - a)) * (1.0 - smooth((t - c) / (d - c)))
}

fn night(t: f32) -> f32 {
    passage(t, 94.48, 96.32, 104.9, LAST_CHORUS)
}

fn solo(t: f32) -> f32 {
    passage(t, 95.24, 98.28, 105.18, LAST_CHORUS)
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Freeze {
    #[default]
    Waiting,
    Held,
    Broken,
}

pub struct Game {
    routine: Routine,
    accent: f32,
    // The head is the first unjudged note. A later note (e.g. the right
    // half of a chord) may be resolved first without consuming its partner.
    head: usize,
    done: Vec<bool>,
    pressed: [f32; 4],
    hit: [f32; 4],
    perfect: [bool; 4],
    missed: [f32; 4],
    jump: f32,
    duet: f32,
    hits: usize,
    joined: [f32; FRIENDS],
    freeze: Freeze,
    frenzy: u32,
    spin: f32,
}

impl Game {
    pub fn new(song: &Song) -> Self {
        Self {
            routine: Routine::new(song),
            accent: NEVER,
            head: 0,
            done: vec![false; song.notes.len()],
            pressed: [NEVER; 4],
            hit: [NEVER; 4],
            perfect: [false; 4],
            missed: [NEVER; 4],
            jump: NEVER,
            duet: NEVER,
            hits: 0,
            joined: [NEVER; FRIENDS],
            freeze: Freeze::Waiting,
            frenzy: 0,
            spin: 0.0,
        }
    }

    fn award(&mut self, song: &Song, idx: usize, now: f32, run: &mut Run) {
        let note = song.notes[idx];
        let lane = note.lane as usize;
        let perfect = (now - note.t).abs() <= PERFECT;
        self.done[idx] = true;
        self.pressed[lane] = now;
        self.hit[lane] = now;
        self.perfect[lane] = perfect;
        self.hits += 1;
        if note.flags & 1 != 0 {
            self.accent = now;
        }
        let interval = self.routine.recruit_every;
        if self.hits.is_multiple_of(interval) && self.hits / interval <= FRIENDS {
            self.joined[self.hits / interval - 1] = now;
        }

        // A sung "hey" launches the jumper only after *both* feet land.
        // The two inner pads make the "crew" pose instead.
        if note.flags & 2 != 0 {
            let partner = 3 - lane;
            if (self.hit[partner] - note.t).abs() <= WINDOW {
                if lane == 0 || lane == 3 {
                    self.jump = now;
                } else {
                    self.duet = now;
                }
            }
        }
        let points = if note.flags & 1 != 0 { 450 } else { 300 };
        if perfect {
            run.judge(Grade::Perfect, points, 0.022, lane as u8);
        } else {
            run.judge(Grade::Good, points / 2, 0.014, lane as u8);
        }
    }

    fn stumble(&mut self, now: f32, lane: usize, cost: f32, run: &mut Run) {
        self.missed[lane] = now;
        run.energy = (run.energy - cost).max(0.0);
        run.hurt = 1.0;
        run.combo = 0;
        run.cue(lane as u8);
    }

    fn rapid_tap(&mut self, now: f32, lane: usize, run: &mut Run) {
        self.frenzy += 1;
        self.pressed[lane] = now;
        self.hit[lane] = now;
        self.perfect[lane] = true;
        run.score += 50;
        run.impact = 1.0;
        run.cue(lane as u8);
    }

    fn advance(&mut self) {
        while self.head < self.done.len() && self.done[self.head] {
            self.head += 1;
        }
    }

    pub fn update(&mut self, f: &Frame, pad: &Pad, run: &mut Run) {
        let t = f.t;
        let notes = &f.song.notes;
        let lyrics = self.routine.cues(t).lyrics;
        if self.freeze == Freeze::Waiting && lyrics >= SWAY {
            self.freeze = Freeze::Held;
            run.score += 1000;
            run.impact = 1.0;
            run.cue(2);
        }

        if f.auto {
            // Judge crossed notes at their musical times even after a long frame.
            while self.head < notes.len() && notes[self.head].t <= t {
                self.award(f.song, self.head, notes[self.head].t, run);
                self.advance();
            }
            if (FEVER..LAST_CHORUS).contains(&lyrics) {
                let target = ((t - FEVER) * 7.0) as u32 + 1;
                while self.frenzy < target {
                    let lane = [0, 2, 3, 1][self.frenzy as usize % 4];
                    self.rapid_tap(FEVER + self.frenzy as f32 / 7.0, lane, run);
                }
            }
        } else {
            while self.head < notes.len() && notes[self.head].t < t - WINDOW {
                let note = notes[self.head];
                self.done[self.head] = true;
                self.missed[note.lane as usize] = t;
                let cost = if t < 20.0 { 0.028 } else { 0.052 };
                run.judge(Grade::Miss, 0, -cost, note.lane as u8);
                self.advance();
            }
            // Test all four presses against the same window. In particular a
            // wrong pad after the correct one must not escape the penalty.
            let due = self.head < notes.len() && notes[self.head].t <= t + WINDOW;
            let mut wrong = None;
            for (lane, key) in PADS.into_iter().enumerate() {
                if !pad.hit(key) {
                    continue;
                }
                self.pressed[lane] = t;
                if (FREEZE..SWAY).contains(&lyrics) {
                    if self.freeze == Freeze::Waiting {
                        self.freeze = Freeze::Broken;
                        self.stumble(t, lane, 0.12, run);
                    }
                    continue;
                }

                // The first note of the last chorus lies on the very end of
                // the break. Keep its early hit window open for the player.
                let mut found = None;
                for (i, n) in notes.iter().enumerate().skip(self.head) {
                    if n.t > t + WINDOW {
                        break;
                    }
                    if !self.done[i] && n.lane as usize == lane {
                        found = Some(i);
                        break;
                    }
                }
                if let Some(i) = found {
                    self.award(f.song, i, t, run);
                } else if (FEVER..LAST_CHORUS).contains(&lyrics) {
                    self.rapid_tap(t, lane, run);
                } else if due {
                    wrong = Some(lane);
                } else {
                    // Free dancing between notes, including the warm-up.
                    run.cue(lane as u8);
                }
            }
            if let Some(lane) = wrong {
                self.stumble(t, lane, 0.035, run);
            }
            self.advance();
        }
        if self.routine.catalog {
            return;
        }
        // Two taps per quarter turn. Ease the last spin back to the front.
        let target = if t < LAST_CHORUS {
            self.frenzy as f32 * PI * 0.25
        } else {
            (self.frenzy as f32 / 8.0).round() * TAU
        };
        self.spin += (target - self.spin) * (1.0 - (-12.0 * f.dt).exp());
    }

    pub fn draw(&self, f: &Frame, b: &mut Batch, run: &Run) {
        self.stage(f, b, run);
        self.perform(f, b, run);
    }

    pub fn hud(&self, f: &Frame, ui: &Ui, _run: &Run) {
        self.guides(f, ui);
    }
}

pub use cast::{mascot, preview};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Track;

    fn play(g: &mut Game, s: &Song, r: &mut Run, t: f32, keys: &[Key]) {
        g.update(&s.frame(t, 0.016, false, false), &Pad::press(keys), r);
    }

    #[test]
    fn a_chord_can_be_played_right_to_left() {
        let mut s = Track::Penguin.load();
        s.notes.retain(|n| n.lane % 3 == 0 && n.flags & 2 != 0);
        let t = s.notes[0].t;
        let mut game = Game::new(&s);
        let mut run = Run::default();
        play(&mut game, &s, &mut run, t - 0.14, &[Key::R1]);
        assert_eq!(game.jump, NEVER);
        assert_eq!(run.good, 1);
        play(&mut game, &s, &mut run, t, &[Key::L1]);
        assert_eq!(game.jump, t);
        assert_eq!((game.head, run.perfect, run.combo), (2, 1, 2));
        assert_eq!(run.score, 675);
    }

    #[test]
    fn wrong_pads_cost_energy_without_consuming_the_note() {
        let s = Track::Penguin.load();
        let t = s.notes[0].t;
        let mut game = Game::new(&s);
        let mut run = Run::default();
        play(&mut game, &s, &mut run, t - 0.13, &[Key::A]);
        assert!(run.energy < 1.0);
        assert_eq!(game.head, 0);
        play(&mut game, &s, &mut run, t, &[Key::L1]);
        play(&mut game, &s, &mut run, s.notes[1].t + 0.2, &[]);
        assert_eq!((run.perfect, run.misses, run.combo), (1, 1, 0));
        assert_eq!(game.head, 2);
    }

    #[test]
    fn a_broken_freeze_costs_once_and_fever_does_not_count_as_notes() {
        let mut s = Track::Penguin.load();
        s.notes.retain(|n| n.t > FEVER);
        let mut game = Game::new(&s);
        let mut run = Run::default();
        play(&mut game, &s, &mut run, FREEZE, &PADS);
        let energy = run.energy;
        play(&mut game, &s, &mut run, SWAY - 0.2, &PADS);
        play(&mut game, &s, &mut run, SWAY, &[]);
        assert!(energy < 1.0 && run.energy == energy);
        assert_eq!(run.score, 0);
        play(&mut game, &s, &mut run, FEVER, &PADS);
        assert_eq!((run.score, game.frenzy, run.perfect), (200, 4, 0));
        let first = s.notes[0];
        play(
            &mut game,
            &s,
            &mut run,
            first.t - 0.06,
            &[PADS[first.lane as usize]],
        );
        assert_eq!((run.perfect, game.frenzy), (1, 4));
    }

    #[test]
    fn a_full_manual_replay_can_recruit_everyone() {
        let s = Track::Penguin.load();
        let mut game = Game::new(&s);
        let mut run = Run::default();
        for chord in s.notes.chunk_by(|a, b| a.t == b.t) {
            let pads = chord
                .iter()
                .map(|n| PADS[n.lane as usize])
                .collect::<Vec<_>>();
            play(&mut game, &s, &mut run, chord[0].t, &pads);
        }
        assert!(game.joined.iter().all(|&at| at != NEVER));
        assert!(game.freeze == Freeze::Held);
        assert_eq!(run.perfect as usize, s.notes.len());
        assert_eq!(run.combo, run.perfect);
        assert_eq!(run.energy, 1.0);
    }
}
