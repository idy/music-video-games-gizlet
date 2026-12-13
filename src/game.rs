//! Shared musical time, player actions and results.
pub use gizlet_device_input::Button as Key;
use serde::Deserialize;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Track {
    Matter,
    Spectrum,
    Penguin,
}
pub const TRACKS: [Track; 3] = [Track::Matter, Track::Spectrum, Track::Penguin];
impl Track {
    pub fn id(self) -> &'static str {
        ["matter", "spectrum", "penguin"][self as usize]
    }
    pub fn name(self, zh: bool) -> &'static str {
        (if zh {
            ["物态跑酷", "光谱滑行", "企鹅舞会"]
        } else {
            ["Matter Run", "Spectrum Slide", "Penguin Party"]
        })[self as usize]
    }
    pub fn color(self) -> u32 {
        [0x70ffe6, 0xff93cc, 0xffd762][self as usize]
    }
    pub fn load(self) -> Song {
        let text = match self {
            Self::Matter => include_str!("../assets/charts/matter.json"),
            Self::Spectrum => include_str!("../assets/charts/spectrum.json"),
            Self::Penguin => include_str!("../assets/charts/penguin.json"),
        };
        serde_json::from_str(text).expect("bundled chart")
    }
}
#[derive(Debug, Deserialize, Clone, Copy)]
pub struct Note {
    pub t: f32,
    pub lane: i32,
    pub flags: u32,
}
#[derive(Deserialize, Debug, Clone)]
pub struct Word {
    pub s: f32,
    pub e: f32,
    pub text: String,
}
#[derive(Deserialize, Clone)]
pub struct Song {
    #[serde(skip)]
    pub title: &'static str,
    pub duration: f32,
    pub beats: Vec<f32>,
    pub notes: Vec<Note>,
    pub lyrics: Vec<Vec<Word>>,
}
impl Song {
    pub fn frame(&self, t: f32, dt: f32, zh: bool, auto: bool) -> Frame<'_> {
        let i = self
            .beats
            .partition_point(|v| *v <= t)
            .saturating_sub(1)
            .min(self.beats.len() - 2);
        let d = t - self.beats[i];
        let beat = i as f32 + d / (self.beats[i + 1] - self.beats[i]).max(0.005);
        Frame {
            t,
            dt,
            beat,
            pulse: (-8. * d.max(0.)).exp(),
            auto,
            song: self,
            zh,
        }
    }
    pub fn line(&self, t: f32) -> Option<&[Word]> {
        let i = self.lyrics.partition_point(|a| a[0].s - 0.24 <= t);
        if i == 0 {
            return None;
        }
        let l = &self.lyrics[i - 1];
        (t <= l.last()?.e + 0.52).then_some(l.as_slice())
    }
}
#[derive(Clone, Copy)]
pub struct Frame<'a> {
    pub t: f32,
    pub dt: f32,
    pub beat: f32,
    pub pulse: f32,
    pub auto: bool,
    pub song: &'a Song,
    pub zh: bool,
}
impl Frame<'_> {
    /// Song-relative time for authored scenery only. Inputs and notes stay on the real clock.
    pub fn cue(&self, original_duration: f32) -> f32 {
        if (self.song.duration - original_duration).abs() < 0.001 {
            self.t
        } else {
            self.t * original_duration / self.song.duration
        }
    }
}
#[derive(Clone, Copy, Default)]
pub struct Pad {
    held: u32,
    just: u32,
    pub stick: f32,
}
impl Pad {
    pub fn hit(&self, k: Key) -> bool {
        self.just & k.bit() != 0
    }
    pub fn down(&self, k: Key) -> bool {
        self.held & k.bit() != 0
    }
    pub fn poll(&mut self, f: gizlet_device_input::Frame) {
        let prior = self.held;
        let (x, y) = f.mapped.sticks[0];
        self.held = f.mapped.bits();
        for (k, d) in [
            (Key::Right, x),
            (Key::Left, -x),
            (Key::Up, -y),
            (Key::Down, y),
        ] {
            if d > 0.58 {
                self.held |= k.bit();
            }
        }
        self.just = (self.held & !prior) | gizlet_device_input::bits(&f.presses);
        self.stick = if f.mapped.down(Key::Right) || f.mapped.down(Key::Left) {
            f.mapped.down(Key::Right) as u8 as f32 - f.mapped.down(Key::Left) as u8 as f32
        } else {
            x
        };
    }
    #[cfg(test)]
    pub fn press(keys: &[Key]) -> Self {
        let bits = keys.iter().fold(0, |n, k| n | k.bit());
        Self {
            held: bits,
            just: bits,
            stick: if keys.contains(&Key::Right) {
                1.
            } else if keys.contains(&Key::Left) {
                -1.
            } else {
                0.
            },
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grade {
    Perfect,
    Good,
    Miss,
}
#[derive(Clone)]
pub struct Run {
    pub score: u32,
    pub combo: u32,
    pub best_combo: u32,
    pub energy: f32,
    pub perfect: u32,
    pub good: u32,
    pub misses: u32,
    pub impact: f32,
    pub hurt: f32,
    pub verdict: Option<Grade>,
    pub age: f32,
    pub sound: Option<u8>,
}
impl Default for Run {
    fn default() -> Self {
        Self {
            score: 0,
            combo: 0,
            best_combo: 0,
            energy: 1.,
            perfect: 0,
            good: 0,
            misses: 0,
            impact: 0.,
            hurt: 0.,
            verdict: None,
            age: 1.,
            sound: None,
        }
    }
}
impl Run {
    pub fn tick(&mut self, dt: f32) {
        self.age += dt;
        self.impact = (self.impact - dt * 5.).max(0.);
        self.hurt = (self.hurt - dt * 3.).max(0.);
        self.sound = None;
    }
    pub fn judge(&mut self, grade: Grade, points: u32, energy_delta: f32, tone: u8) {
        self.age = 0.;
        self.verdict = Some(grade);
        self.energy = (self.energy + energy_delta).clamp(0., 1.);
        if grade == Grade::Miss {
            self.misses += 1;
            self.combo = 0;
            self.hurt = 1.;
            self.sound = Some(8);
            return;
        }
        self.combo += 1;
        self.best_combo = self.combo.max(self.best_combo);
        self.score += points;
        self.impact = if grade == Grade::Perfect {
            self.perfect += 1;
            1.
        } else {
            self.good += 1;
            0.65
        };
        self.sound = Some(tone % 4 + if grade == Grade::Perfect { 4 } else { 0 });
    }
    pub fn cue(&mut self, tone: u8) {
        if self.sound.is_none() {
            self.sound = Some(9 + tone % 4);
        }
    }
    pub fn rank(&self) -> &'static str {
        if self.energy <= 0. {
            return "F";
        }
        let accuracy = (self.perfect as f32 + 0.65 * self.good as f32)
            / (self.perfect + self.good + self.misses).max(1) as f32;
        if accuracy >= 0.95 {
            "S"
        } else if accuracy >= 0.85 {
            "A"
        } else if accuracy >= 0.70 {
            "B"
        } else if accuracy >= 0.5 {
            "C"
        } else {
            "D"
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn data_shape() {
        for (id, n) in TRACKS.into_iter().zip([66, 314, 207]) {
            let s = id.load();
            assert_eq!(s.notes.len(), n);
            assert!(s.notes.windows(2).all(|n| n[0].t <= n[1].t));
            assert!(s.beats.windows(2).all(|w| w[0] < w[1]));
            assert!(s.lyrics.iter().all(|l| !l.is_empty()));
            assert!(s.notes.last().unwrap().t < s.duration);
            for (i, t) in s.beats.iter().enumerate() {
                assert!((s.frame(*t, 0., false, true).beat - i as f32).abs() < 0.001)
            }
        }
    }
    #[test]
    fn chords() {
        let s = Track::Penguin.load();
        let mut chords = vec![];
        for ns in s.notes.windows(2) {
            if ns[0].t == ns[1].t {
                chords.push((ns[0].lane, ns[1].lane));
                assert_eq!(ns[1].flags & 2, 2)
            }
        }
        assert_eq!(chords.len(), 9);
        assert!(chords.iter().all(|c| matches!(c, (0, 3) | (1, 2))));
    }
    #[test]
    fn score_combo_and_fail() {
        let mut r = Run::default();
        r.judge(Grade::Perfect, 300, 0.1, 1);
        r.judge(Grade::Good, 100, -0.05, 0);
        r.judge(Grade::Miss, 0, -1., 0);
        assert_eq!((r.score, r.combo, r.best_combo, r.rank()), (400, 0, 2, "F"));
    }
}
