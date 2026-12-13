//! Planet indices are stable save keys. The three original tracks also appear
//! in their own albums, where they use the same rules as every other duel.
use crate::game::Song;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
pub struct System {
    pub en: String,
    pub zh: String,
    pub cn: bool,
    pub tracks: Vec<usize>,
}
impl System {
    pub fn name(&self, zh: bool) -> &str {
        if zh {
            &self.zh
        } else {
            &self.en
        }
    }
    pub fn language(&self) -> &'static str {
        if self.cn {
            "中文"
        } else {
            "EN"
        }
    }
    pub fn position(&self, track: usize) -> usize {
        self.tracks.iter().position(|&id| id == track).unwrap_or(0)
    }
    pub fn shift(&self, track: usize, d: isize) -> usize {
        self.tracks
            [(self.position(track) as isize + d).rem_euclid(self.tracks.len() as isize) as usize]
    }
}
#[derive(Deserialize)]
pub struct Entry {
    pub title: String,
    pub seconds: f32,
    pub bpm: usize,
    pub count: usize,
}
#[derive(Deserialize)]
pub struct Catalog {
    pub systems: Vec<System>,
    pub tracks: Vec<Entry>,
}
static CATALOG: OnceLock<Catalog> = OnceLock::new();
pub fn catalog() -> &'static Catalog {
    CATALOG.get_or_init(|| {
        serde_json::from_str(include_str!("../assets/library.json")).expect("music catalog")
    })
}
pub fn chart(i: usize) -> Result<Song, String> {
    let b = std::fs::read(format!("assets/tracks/{i:03}.json")).map_err(|e| e.to_string())?;
    let mut s: Song = serde_json::from_slice(&b).map_err(|e| e.to_string())?;
    if let Some(id) = crate::game::TRACKS.get(i) {
        s.lyrics = id.load().lyrics;
    }
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn full_library_is_reachable_and_playable() {
        let cat = catalog();
        assert_eq!((cat.tracks.len(), cat.systems.len()), (147, 16));
        assert_eq!(cat.systems[0].tracks, [0, 1, 2]);
        assert_eq!(cat.systems[1].tracks.len(), 25);
        let mut seen = vec![0; cat.tracks.len()];
        for sys in &cat.systems[1..] {
            let mut i = sys.tracks[0];
            for _ in 0..sys.tracks.len() {
                seen[i] += 1;
                let s = chart(i).unwrap();
                let t = &cat.tracks[i];
                assert!((s.duration - t.seconds).abs() < 0.002);
                assert_eq!(s.notes.len(), t.count);
                assert!(s.beats.windows(2).all(|w| w[0] < w[1]));
                for n in &s.notes {
                    assert!((0..4).contains(&n.lane) && n.t >= 3.5 && n.t < s.duration);
                }
                for n in s.notes.windows(2) {
                    if n[0].t == n[1].t {
                        assert_eq!(n[0].lane + n[1].lane, 3);
                    } else {
                        assert!(n[1].t - n[0].t > 0.3);
                    }
                }
                let next = sys.shift(i, 1);
                assert_eq!(sys.shift(next, -1), i);
                i = next;
            }
            assert_eq!(i, sys.tracks[0]);
        }
        assert!(seen.into_iter().all(|n| n == 1));
    }
}

#[cfg(test)]
mod duel_checks {
    use super::*;
    use crate::{
        arcade::Session,
        game::{Key, Pad},
    };

    #[test]
    fn every_chart_can_be_won_with_the_four_physical_buttons() {
        let keys = [Key::L1, Key::Left, Key::A, Key::R1];
        let mut total = 0;
        for index in 0..catalog().tracks.len() {
            let chart = chart(index).unwrap();
            let mut session = Session::duel(&chart, index, false);
            let mut first = 0;
            for step in 0..=(30. * chart.duration).ceil() as usize {
                let t = step as f32 / 30.;
                let begin = first;
                while first < chart.notes.len() && chart.notes[first].t <= t {
                    first += 1;
                }
                let keys_at_frame = chart.notes[begin..first]
                    .iter()
                    .map(|note| keys[note.lane as usize])
                    .collect::<Vec<_>>();
                session.advance(t, &chart, &Pad::press(&keys_at_frame), false);
            }
            assert_eq!(
                session.run.perfect as usize,
                chart.notes.len(),
                "chart {index}"
            );
            assert!(session.victory() && session.rival() > 0, "chart {index}");
            total += session.run.perfect;
        }
        assert_eq!(total, 32772);
    }
}
