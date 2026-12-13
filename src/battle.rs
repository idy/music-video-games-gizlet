//! Rhythm duel. Both musicians play the same chart and scoring table. The
//! opponent's complete performance is fixed before the first frame.
use crate::prelude::*;

mod arena;
mod pilot;
mod runway;

pub use pilot::preview;

const PERFECT: f32 = 0.085;
const WINDOW: f32 = 0.185;
const LEAD: f32 = 1.64;
const KEYS: [Key; 4] = [Key::L1, Key::Left, Key::A, Key::R1];
const NOTE: [u32; 4] = [0x31e9ff, 0xab92ff, 0xffce47, 0xff678b];
const MINT: u32 = 0x42ffe9;
const PINK: u32 = 0xff5b92;
const GOLD: u32 = 0xffcd4f;
const INK: u32 = 0x121530;
const WHITE: u32 = 0xfffdf0;

fn sat(x: f32) -> f32 {
    x.clamp(0., 1.)
}
fn ease(x: f32) -> f32 {
    let x = sat(x);
    x * x * (3. - 2. * x)
}

// A deterministic mixer shared by the performance and the scenery.
fn noise(mut n: u32) -> u32 {
    n = (n ^ (n >> 16)).wrapping_mul(0x7feb_352d);
    n = (n ^ (n >> 15)).wrapping_mul(0x846c_a68b);
    n ^ (n >> 16)
}

fn judgment(delta: f32) -> Grade {
    if delta.abs() <= PERFECT + 0.00001 {
        Grade::Perfect
    } else if delta.abs() <= WINDOW + 0.00001 {
        Grade::Good
    } else {
        Grade::Miss
    }
}
fn points(combo: u32, grade: Grade) -> u32 {
    let value = match grade {
        Grade::Perfect => 120,
        Grade::Good => 80,
        Grade::Miss => return 0,
    };
    value + combo.min(30)
}

#[derive(Clone, Copy)]
struct Strike {
    time: f32,
    keys: u8,
    grade: Grade,
}
impl Strike {
    const IDLE: Self = Self {
        time: -9.,
        keys: 0,
        grade: Grade::Miss,
    };
    fn power(self, t: f32) -> f32 {
        if self.grade == Grade::Miss || t < self.time {
            0.
        } else {
            let age = t - self.time;
            let base = if self.grade == Grade::Perfect {
                1.
            } else {
                0.73
            };
            base * (1. - ease((age - 0.079) / 0.235))
        }
    }
    fn hurt(self, t: f32) -> f32 {
        if self.grade == Grade::Miss {
            1. - ease((t - self.time) / 0.261)
        } else {
            0.
        }
    }
    fn record(&mut self, beat: Self) {
        // Both hands can reach the deck on the same frame.
        if (beat.time - self.time).abs() < 0.067 && beat.grade == self.grade {
            self.keys |= beat.keys;
            self.time = beat.time;
        } else {
            *self = beat;
        }
    }
}

// The display tracks hands independently. A slightly staggered chord
// can earn different grades without cutting the first stroke short.
#[derive(Clone, Copy)]
struct Gestures {
    hands: [Strike; 2],
    accent: f32,
}
impl Gestures {
    const REST: Self = Self {
        hands: [Strike::IDLE; 2],
        accent: -9.,
    };
    fn play(&mut self, strike: Strike, combo: u32) {
        if strike.grade == Grade::Miss {
            self.accent = -9.;
            return;
        }
        let hand = usize::from(strike.keys & 0b1100 != 0);
        self.hands[hand] = strike;
        if combo.is_multiple_of(8) {
            self.accent = strike.time;
        }
    }
    fn bloom(self, t: f32) -> f32 {
        1. - ease((t - self.accent) / 0.584)
    }
}

fn performance(song: &Song, index: usize) -> Vec<Strike> {
    let seed = noise(index as u32 + 1);
    let mut events = Vec::with_capacity(song.notes.len());
    let mut due = -1.;
    let mut timing = 0.;
    for (i, n) in song.notes.iter().enumerate() {
        if n.t != due {
            due = n.t;
            let roll = noise(seed ^ i as u32);
            // The two hands of a chord keep the same timing. A wide miss
            // expires on the late edge, just like an untouched player note.
            let error = (roll & 0xffff) as f32 / 65535.;
            timing = error * 0.237 * if roll & 0x10000 != 0 { -1. } else { 1. };
        }
        let grade = judgment(timing);
        let time = n.t + if grade == Grade::Miss { WINDOW } else { timing };
        events.push(Strike {
            time,
            keys: 1 << n.lane,
            grade,
        });
    }
    events.sort_by(|a, b| a.time.total_cmp(&b.time));
    events
}

pub struct Game {
    seed: u32,
    first: usize,
    consumed: Vec<bool>,
    player: Strike,
    presses: [Strike; 4],
    rival: Strike,
    script: Vec<Strike>,
    cursor: usize,
    score: u32,
    streak: u32,
    shown_ratio: f32,
    gestures: [Gestures; 2],
    leader: std::cmp::Ordering,
    lead_time: f32,
}

impl Game {
    pub fn new(song: &Song, index: usize) -> Self {
        Self {
            seed: noise(index as u32 + 1),
            first: 0,
            consumed: vec![false; song.notes.len()],
            player: Strike::IDLE,
            presses: [Strike::IDLE; 4],
            rival: Strike::IDLE,
            script: performance(song, index),
            cursor: 0,
            score: 0,
            streak: 0,
            shown_ratio: 0.5,
            gestures: [Gestures::REST; 2],
            leader: std::cmp::Ordering::Equal,
            lead_time: -9.,
        }
    }

    pub fn rival_score(&self) -> u32 {
        self.score
    }
    pub fn won(&self, run: &Run) -> bool {
        run.score > 0 && run.score >= self.score
    }

    fn award(&mut self, i: usize, n: Note, at: f32, grade: Grade, run: &mut Run) {
        let lane = n.lane as usize;
        self.consumed[i] = true;
        run.judge(grade, points(run.combo, grade), 0., lane as u8);
        let strike = Strike {
            time: at,
            keys: 1 << lane,
            grade,
        };
        self.gestures[0].play(strike, run.combo);
        self.player.record(strike);
        self.presses[lane] = strike;
    }

    pub fn update(&mut self, f: &Frame, pad: &Pad, run: &mut Run) {
        let now = f.t;
        let notes = &f.song.notes;
        while let Some(&event) = self.script.get(self.cursor) {
            if event.time > now {
                break;
            }
            self.rival.record(event);
            self.score += points(self.streak, event.grade);
            self.streak = if event.grade == Grade::Miss {
                0
            } else {
                self.streak + 1
            };
            self.gestures[1].play(event, self.streak);
            self.cursor += 1;
        }
        // Retire everything passed during a dropped frame. An already played
        // half of a chord is skipped even if its partner is still in flight.
        while let Some(&n) = notes.get(self.first) {
            if self.consumed[self.first] {
                self.first += 1;
                continue;
            }
            if f.auto && n.t <= now {
                self.award(self.first, n, n.t, Grade::Perfect, run);
            } else if now > n.t + WINDOW {
                self.award(self.first, n, n.t + WINDOW, Grade::Miss, run);
            } else {
                break;
            }
            self.first += 1;
        }
        if !f.auto {
            let pressed = KEYS.map(|key| pad.hit(key));
            let valid = pressed.iter().filter(|&&active| active).count() <= 2;
            for (lane, down) in pressed.into_iter().enumerate() {
                if !down {
                    continue;
                }
                let nearest = notes
                    .iter()
                    .enumerate()
                    .skip(self.first)
                    .take_while(|(_, n)| n.t <= now + WINDOW)
                    .filter(|(i, n)| valid && n.lane as usize == lane && !self.consumed[*i])
                    .min_by(|(_, a), (_, b)| (a.t - now).abs().total_cmp(&(b.t - now).abs()));
                if let Some((i, &note)) = nearest {
                    self.award(i, note, now, judgment(now - note.t), run);
                } else {
                    // A wrong key provides tactile feedback, leaving a chance
                    // to correct the action before its note expires.
                    self.presses[lane] = Strike {
                        time: now,
                        keys: 1 << lane,
                        grade: Grade::Miss,
                    };
                    run.cue(lane as u8);
                }
            }
        }
        while self.consumed.get(self.first) == Some(&true) {
            self.first += 1;
        }
        let lead = run.score.cmp(&self.score);
        if lead != self.leader && !lead.is_eq() {
            self.leader = lead;
            self.lead_time = now;
        }
        let ratio = (run.score as f32 + 260.) / (run.score as f32 + self.score as f32 + 520.);
        run.energy = ratio.clamp(0.01, 0.99);
        self.shown_ratio += (run.energy - self.shown_ratio) * (1. - (-f.dt * 14.2).exp());
    }

    fn windup(&self, player: bool, f: &Frame) -> f32 {
        let next = if player {
            f.song.notes.get(self.first).map(|n| n.t)
        } else {
            self.script.get(self.cursor).map(|n| n.time)
        };
        next.map_or(0., |t| {
            if t > f.t {
                ease(1. - (t - f.t) / 0.224)
            } else {
                0.
            }
        })
    }

    fn finale(&self, f: &Frame) -> f32 {
        f.song
            .notes
            .last()
            .map_or(0., |n| ease((f.t - n.t - 0.37) / 0.52))
    }

    pub fn draw(&self, f: &Frame, b: &mut Batch, run: &Run) {
        let lens = arena::Lens::new(f, self);
        arena::draw(b, self, f, run, &lens);
        runway::draw(b, self, f, &lens);
    }

    pub fn hud(&self, f: &Frame, ui: &Ui, run: &Run) {
        runway::hud(ui, self, f, run);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn example(notes: &[(f32, i32)]) -> Song {
        Song {
            title: "",
            duration: 8.,
            beats: (0..=16).map(|i| i as f32 * 0.5).collect(),
            lyrics: vec![],
            notes: notes
                .iter()
                .map(|&(t, lane)| Note { t, lane, flags: 0 })
                .collect(),
        }
    }

    #[test]
    fn timing_edges_and_wrong_key_recovery() {
        let s = example(&[(1., 0), (2., 1), (3., 2), (4., 3)]);
        let mut g = Game::new(&s, 3);
        let mut run = Run::default();
        for (t, key) in [
            (1. - WINDOW - 0.001, Key::L1),
            (1. - WINDOW, Key::L1),
            (1., Key::L1),
            (2., Key::Up),
            (2. + PERFECT, Key::Left),
            (3. - PERFECT, Key::A),
            (4. + WINDOW, Key::R1),
        ] {
            g.update(
                &s.frame(t, 0.016, false, false),
                &Pad::press(&[key]),
                &mut run,
            );
        }
        assert_eq!((run.perfect, run.good, run.misses), (2, 2, 0));
        assert_eq!(run.score, 406);
        assert_eq!(g.first, 4);
    }

    #[test]
    fn either_hand_can_lead_a_chord() {
        let s = example(&[(1., 0), (1., 3), (2., 2), (2., 1), (3., 1), (3., 2)]);
        let mut g = Game::new(&s, 31);
        let mut run = Run::default();
        for (t, pad) in [
            (0.961, Pad::press(&[Key::R1])),
            (1.025, Pad::press(&[Key::L1])),
            (2., Pad::press(&[Key::Left, Key::A])),
            (3., Pad::press(&[Key::A])),
            (3.3, Pad::default()),
        ] {
            g.update(&s.frame(t, 0.016, false, false), &pad, &mut run);
        }
        assert_eq!((run.perfect, run.good, run.misses), (5, 0, 1));
        assert_eq!(run.best_combo, 5);
        assert_eq!(g.first, 6);
    }

    #[test]
    fn rival_plays_the_same_take_at_every_frame_rate() {
        let song: Song = serde_json::from_str(include_str!("../assets/tracks/003.json")).unwrap();
        let mut reference = None;
        for (hz, demo) in [(23., false), (30., true), (60., true), (101., false)] {
            let mut g = Game::new(&song, 3);
            let mut run = Run::default();
            for step in 0..=(song.duration * hz).ceil() as usize {
                let f = song.frame(step as f32 / hz, 1. / hz, false, demo);
                run.tick(f.dt);
                g.update(&f, &Pad::default(), &mut run);
                assert!(run.energy > 0.);
            }
            let rival = g.rival_score();
            assert_eq!(g.cursor, song.notes.len());
            assert_eq!(run.perfect + run.misses, song.notes.len() as u32);
            assert_eq!(g.won(&run), demo);
            assert_eq!(rival, *reference.get_or_insert(rival));
            if demo {
                let ratio = rival as f32 / run.score as f32;
                assert!((0.4..0.8).contains(&ratio));
                assert_eq!(run.misses, 0);
            }
        }
    }

    #[test]
    fn staggered_hands_keep_individual_impacts_and_grades() {
        let s = example(&[(1., 1), (1., 2)]);
        let mut g = Game::new(&s, 5);
        let mut run = Run::default();
        g.update(
            &s.frame(1., 0.016, false, false),
            &Pad::press(&[Key::Left]),
            &mut run,
        );
        g.update(
            &s.frame(1.13, 0.13, false, false),
            &Pad::press(&[Key::A]),
            &mut run,
        );
        assert_eq!((run.perfect, run.good, run.score), (1, 1, 201));
        let [left, right] = g.gestures[0].hands;
        assert_eq!((left.grade, right.grade), (Grade::Perfect, Grade::Good));
        assert!(left.power(1.13) > 0.);
        assert_eq!(right.power(1.12), 0.);
        assert!(right.power(1.13) > 0.);
        assert_eq!(right.power(1.6), 0.);
    }

    #[test]
    fn milestones_and_crown_do_not_change_either_score() {
        for (index, player, rival) in [(5, 33885, 17480), (81, 37485, 18162)] {
            let s = crate::library::chart(index).unwrap();
            let mut g = Game::new(&s, index);
            let mut run = Run::default();
            for n in &s.notes {
                g.update(&s.frame(n.t, 0.016, false, true), &Pad::default(), &mut run);
                if run.combo == 8 {
                    assert_eq!(g.gestures[0].bloom(n.t), 1.);
                }
            }
            g.update(
                &s.frame(s.duration, 0.016, false, true),
                &Pad::default(),
                &mut run,
            );
            assert_eq!(run.score, player);
            assert_eq!(g.rival_score(), rival);
            assert_eq!(run.perfect, s.notes.len() as u32);
            assert!(g.leader.is_gt());
        }
    }

    #[test]
    fn no_credit_for_mashing_or_repeated_taps() {
        let s = example(&[(1., 1), (1., 2)]);
        let mut g = Game::new(&s, 7);
        let mut run = Run::default();
        let frame = s.frame(1., 0., false, false);
        g.update(&frame, &Pad::press(&KEYS), &mut run);
        assert_eq!(run.score, 0);
        for _ in 0..3 {
            g.update(&frame, &Pad::press(&[Key::A]), &mut run);
        }
        assert_eq!(run.score, 120);
        g.update(&s.frame(2., 1., false, false), &Pad::default(), &mut run);
        assert_eq!(run.misses, 1);
    }
}
