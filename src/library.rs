//! Stable song IDs are shared by all four game planets. The original
//! three recordings keep their hand-authored charts on their home planets.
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
}
pub fn step_song(list: &[usize], current: usize, step: isize) -> usize {
    let pos = list.iter().position(|&id| id == current).unwrap_or(0);
    list[(pos as isize + step).rem_euclid(list.len() as isize) as usize]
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
    s.title = &catalog().tracks[i].title;
    if let Some(id) = crate::game::TRACKS.get(i) {
        s.lyrics = id.load().lyrics;
    }
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_planets_rank_every_playable_song_by_their_own_charts() {
        let size = catalog().tracks.len();
        for mode in 0..4 {
            let list = sorted(mode);
            let mut seen = vec![false; size];
            let mut last = 0;
            for &i in list {
                assert!(!seen[i]);
                seen[i] = true;
                let r = rating(mode, i);
                assert!(r.count > 0);
                assert_eq!(r.count, arrangement(mode, i).unwrap().notes.len());
                assert!(r.stars >= last && r.stars <= last + 1);
                last = r.stars;
            }
            assert_eq!(last, 5);
            assert!(seen.into_iter().all(|x| x));
            assert_eq!(step_song(list, list[0], -1), list[size - 1]);
            for other in 0..mode {
                assert_ne!(list, sorted(other));
            }
        }
    }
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
                let next = step_song(&sys.tracks, i, 1);
                assert_eq!(step_song(&sys.tracks, next, -1), i);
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

// Planet numbers are stable across profile versions. The default song for
// each adventure is its hand-authored cut. The duel opens on The Angle Gang.
pub const DEFAULT_PICKS: [usize; 4] = [3, 0, 1, 2];
pub fn mode_name(mode: usize, zh: bool) -> &'static str {
    if mode == 0 {
        if zh {
            "节奏对战"
        } else {
            "Rhythm Battle"
        }
    } else {
        crate::game::TRACKS[mode - 1].name(zh)
    }
}
pub fn system_of(index: usize) -> usize {
    catalog()
        .systems
        .iter()
        .enumerate()
        .skip(1)
        .find(|(_, s)| s.tracks.contains(&index))
        .map_or(1, |(i, _)| i)
}
pub fn arrangement(mode: usize, index: usize) -> Result<Song, String> {
    if mode > 0 && index == mode - 1 {
        return Ok(crate::game::TRACKS[mode - 1].load());
    }
    let mut song = chart(index)?;
    adapt(mode, index, &mut song);
    Ok(song)
}
pub fn adapt(mode: usize, index: usize, song: &mut Song) {
    match mode {
        1 => crate::matter::arrange(song, index),
        2 => crate::spectrum::arrange(song, index),
        3 => crate::penguin::arrange(song, index),
        _ => {}
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Rating {
    pub stars: usize,
    pub count: usize,
}
struct Ratings {
    info: Vec<Rating>,
    order: Vec<usize>,
}
// Rank all 588 combinations off-device, never inside a draw call. Each
// entry contains the song ID, stars and action count in challenge order.
static DIFFICULTY: OnceLock<[Ratings; 4]> = OnceLock::new();
fn load_ratings(mode: usize) -> &'static Ratings {
    &DIFFICULTY.get_or_init(|| {
        let data: [Vec<[usize; 3]>; 4] =
            serde_json::from_str(include_str!("ratings.json")).expect("rating table");
        data.map(|rows| {
            let mut order = Vec::with_capacity(rows.len());
            let mut info = vec![Rating { stars: 0, count: 0 }; rows.len()];
            for [id, stars, count] in rows {
                order.push(id);
                info[id] = Rating { stars, count };
            }
            Ratings { info, order }
        })
    })[mode]
}

#[cfg(test)]
fn compute_ratings(mode: usize) -> Vec<[usize; 3]> {
    // Time pressure in four-second phrases, with a separate cost per
    // change of direction, switch of state, chord or rapid repeat.
    let scores: Vec<_> = (0..catalog().tracks.len())
        .map(|i| {
            let song = arrangement(mode, i).expect("bundled song");
            let mut bins = vec![0f32; 1 + (song.duration / 4.) as usize];
            let mut last_dir = 0;
            let mut weight = 0.;
            for (k, n) in song.notes.iter().enumerate() {
                let prev = song.notes[k.saturating_sub(1)];
                let gap = n.t - prev.t;
                let cost = match mode {
                    1 => {
                        1. + if prev.lane == n.lane { 0. } else { 0.72 }
                            + if gap < 1.65 { 0.22 } else { 0. }
                    }
                    2 => {
                        let d = (n.lane - prev.lane + 8).rem_euclid(16) - 8;
                        let flip = d != 0 && last_dir != 0 && d.signum() != last_dir;
                        if d != 0 {
                            last_dir = d.signum();
                        }
                        0.4 + 0.31 * d.abs() as f32
                            + if flip { 0.38 } else { 0. }
                            + if n.flags & 1 != 0 { 0.6 } else { 0. }
                    }
                    _ => {
                        1. + if gap == 0. {
                            0.56
                        } else if gap < 0.42 {
                            0.25
                        } else {
                            0.
                        } + if n.lane == prev.lane { 0.13 } else { 0. }
                    }
                };
                weight += cost;
                bins[(n.t / 4.) as usize] += cost;
            }
            bins.sort_by(f32::total_cmp);
            let pressure = weight / song.duration + 0.12 * bins[bins.len() * 9 / 10];
            (pressure, song.notes.len())
        })
        .collect();
    let mut order: Vec<usize> = (0..scores.len()).collect();
    order.sort_by(|&a, &b| scores[a].0.total_cmp(&scores[b].0).then(a.cmp(&b)));
    let cuts = [0.2, 0.4, 0.6, 0.8].map(|p| scores[order[(scores.len() as f32 * p) as usize]].0);
    order
        .into_iter()
        .map(|i| {
            let (pressure, count) = scores[i];
            [i, 1 + cuts.partition_point(|&cut| pressure >= cut), count]
        })
        .collect()
}

#[test]
fn packaged_ratings_match_all_charts() {
    let rows = [0, 1, 2, 3].map(compute_ratings);
    let table = format!(
        "[\n{}\n]\n",
        rows.iter()
            .map(|r| serde_json::to_string(r).unwrap())
            .collect::<Vec<_>>()
            .join(",\n")
    );
    if std::env::var_os("PULSE_WRITE_RATINGS").is_some() {
        std::fs::write("src/ratings.json", table).unwrap();
    } else {
        assert!(
            table == include_str!("ratings.json"),
            "Run PULSE_WRITE_RATINGS=1 cargo test --locked packaged_ratings_match_all_charts"
        );
    }
}
pub fn rating(mode: usize, index: usize) -> Rating {
    load_ratings(mode).info[index]
}
pub fn sorted(mode: usize) -> &'static [usize] {
    &load_ratings(mode).order
}
pub fn playlist(mode: usize, system: usize, by_rank: bool) -> &'static [usize] {
    if by_rank {
        sorted(mode)
    } else {
        &catalog().systems[system].tracks
    }
}
