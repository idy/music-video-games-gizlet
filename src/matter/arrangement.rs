//! One transformation and one action per gate. The sung original keeps its
//! hand-authored chart; every other race borrows accents from its duel.
use super::*;

const MIN_GAP: f32 = 1.18;
const FINISH: f32 = 116.936;

/// Arrange a library chart on its recorded beat grid, leaving the music,
/// timing data and any synchronized lyrics intact.
pub fn arrange(song: &mut Song, index: usize) {
    let beats = &song.beats;
    let start = beats.partition_point(|&t| t < 3.1);
    let end = beats.partition_point(|&t| t <= song.duration * (FINISH / COURSE_SECONDS));
    if start >= end {
        return;
    }

    // Fast songs and dense passages ask for more frequent changes. Local
    // accents attract gates, but two pads on a chord never become two gates.
    let density = sat((song.notes.len() as f32 / song.duration - 1.2) / 1.24);
    let tempo = sat((beats.len() as f32 / song.duration - 1.34) / 1.19);
    let drive = 0.56 * density + 0.44 * tempo;
    let mut notes = Vec::with_capacity((song.duration / MIN_GAP) as usize);
    let mut beat = start;
    let mut last = WATER;
    let mut choices = 0b1111;
    while beat < end {
        let t = beats[beat];
        let event = song.notes.partition_point(|n| n.t < t - 0.01);
        let accent = song.notes.get(event).filter(|n| n.t < t + 0.01);
        let cue = t * COURSE_SECONDS / song.duration;
        let progress = smooth((cue - 9.) / 76.);
        let count = notes.len();
        let lane = if count < 2 || beat == end - 1 {
            WATER
        } else if drive < 0.72
            && count.is_multiple_of(4 + (drive * 7.) as usize)
            && accent.is_none_or(|n| n.flags == 0)
        {
            // A short repeated form gives gentler songs a breathing beat.
            last
        } else {
            // Deal all four forms before repeating a phrase. The source
            // gesture and the song's position rotate the starting choice.
            if choices == 0 {
                choices = 0b1111;
            }
            let shape = accent.map_or(beat, |n| n.lane as usize);
            let start = (index + shape + count / 4) % 4;
            let available = choices & !(1 << last);
            let lane = (0..4)
                .map(|j| (start + j) % 4)
                .find(|k| available & (1 << k) != 0)
                .expect("a new phrase has four choices");
            choices &= !(1 << lane);
            lane
        };
        notes.push(Note {
            t,
            lane: lane as i32,
            flags: 0,
        });
        last = lane;
        if beat == end - 1 {
            break;
        }

        // Estimate the next phrase from the next eight beats. A sustained
        // run of accents shortens the gap, while quieter passages ease off.
        let stop = (beat + 8).min(end - 1);
        let next = song.notes.partition_point(|n| n.t <= beats[stop] + 0.01);
        let local = song.notes[event..next].len() as f32 / (stop - beat + 1) as f32;
        let target = 3.25 - 1.04 * drive - (1.04 - 0.18 * drive) * progress
            + (0.91 - local).clamp(-0.5, 0.5) * 0.48;
        let mut best = f32::INFINITY;
        let mut pick = end;
        for candidate in beat + 1..end {
            let at = beats[candidate];
            let gap = at - t;
            if gap < MIN_GAP || (candidate < end - 1 && beats[end - 1] - at < MIN_GAP) {
                continue;
            }
            if gap > target + 0.77 && pick < end {
                break;
            }
            let j = song.notes.partition_point(|n| n.t < at - 0.01);
            let weight = song
                .notes
                .get(j)
                .filter(|n| n.t < at + 0.01)
                .map_or(0., |n| if n.flags != 0 { 0.213 } else { 0.079 });
            let cost = (gap - target).abs() - weight - if candidate % 4 == 0 { 0.088 } else { 0. };
            if cost < best {
                best = cost;
                pick = candidate;
            }
        }
        beat = pick;
    }
    song.notes = notes;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{game::Track, library};

    #[test]
    fn original_chapter_timing_stays_on_the_recording() {
        let original = Track::Matter.load();
        assert_eq!(original.notes.len(), 66);
        for time in [6.15, 70.82, 116.36, 117.29, 119.09] {
            assert_eq!(
                original.frame(time, 0., false, false).cue(COURSE_SECONDS),
                time
            );
        }
    }

    #[test]
    fn library_gates_are_reachable_on_the_measured_beats() {
        let mut rates = Vec::new();
        let mut total = 0;
        let mut shortest = f32::INFINITY;
        let mut first_gap = 0.;
        let mut last_gap = 0.;
        for index in 1..library::catalog().tracks.len() {
            let mut song = library::chart(index).unwrap();
            let source_rate = song.notes.len() as f32 / song.duration;
            let beats = song.beats.clone();
            let duration = song.duration;
            let lines = song.lyrics.len();
            arrange(&mut song, index);
            assert_eq!(song.beats, beats);
            assert_eq!(song.duration, duration);
            assert_eq!(song.lyrics.len(), lines);
            let notes = &song.notes;
            assert!(notes.len() > 20);
            assert_eq!(notes[0].lane, WATER as i32);
            assert!(notes[0].t >= 3.1);
            let end = song
                .frame(notes.last().unwrap().t, 0., false, false)
                .cue(COURSE_SECONDS);
            assert!(
                (115.6..=116.937).contains(&end),
                "track {index} ends at cue {end}"
            );
            let mut forms = 0;
            let mut game = Game::new(&song);
            let mut run = Run::default();
            let mut last = 0.;
            for n in notes {
                assert!((0..4).contains(&n.lane) && n.flags == 0);
                assert!(beats.binary_search_by(|b| b.total_cmp(&n.t)).is_ok());
                assert!(n.t - last >= MIN_GAP, "track {index} near {}", n.t);
                forms |= 1 << n.lane;
                shortest = shortest.min(n.t - last);
                let key = [Key::Left, Key::Down, Key::Up, Key::Right][n.lane as usize];
                let frame = song.frame(n.t, n.t - last, false, false);
                game.update(&frame, &Pad::press(&[key, Key::A]), &mut run);
                last = n.t;
            }
            assert_eq!(forms, 0b1111);
            assert_eq!(run.perfect, notes.len() as u32, "track {index}");
            first_gap += notes[5].t - notes[0].t;
            last_gap += last - notes[notes.len() - 6].t;
            total += notes.len();
            rates.push((source_rate, notes.len() as f32 / duration));
        }
        rates.sort_by(|a, b| a.0.total_cmp(&b.0));
        let avg =
            |slice: &[(f32, f32)]| slice.iter().map(|r| r.1).sum::<f32>() / slice.len() as f32;
        let quartile = rates.len() / 4;
        let slow = avg(&rates[..quartile]);
        let fast = avg(&rates[rates.len() - quartile..]);
        println!("{} adapted songs, {total} gates, min gap {shortest}, source quartiles {slow:.3}/{fast:.3}, start/end {:.3}/{:.3}",rates.len(),first_gap/(rates.len() as f32*5.),last_gap/(rates.len() as f32*5.));
        assert!(fast > slow * 1.25);
        assert!(last_gap < first_gap * 0.85);
    }
}
