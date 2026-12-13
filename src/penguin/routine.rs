//! A dance phrase follows the recording's beat grid. The source chart's
//! accent and chord bits capture measured peaks in the original audio.
use super::*;

const ARRANGED: u32 = 4;
const ACCENT: u32 = 1;
const PAIR: u32 = 2;
const FIRST: f32 = 8.034;
const CLASSIC_END: f32 = 135.73082;

#[derive(Clone, Copy)]
enum Move {
    Step,
    Flap,
    Clap,
}

/// Turn an ordinary four-lane chart into a sequence of dance moves. Keep
/// the recorded beat times intact, even where the drummer changes tempo.
pub fn arrange(song: &mut Song, index: usize) {
    use Move::*;
    const INTRO: [Move; 8] = [Step, Step, Step, Step, Flap, Step, Clap, Step];
    const WADDLE: [Move; 8] = [Step, Step, Flap, Step, Step, Clap, Step, Step];
    const SWIM: [Move; 8] = [Step, Flap, Step, Flap, Step, Step, Clap, Step];
    const CALL: [Move; 8] = [Step, Clap, Step, Flap, Step, Clap, Step, Clap];
    const ANSWER: [Move; 8] = [Step, Step, Clap, Flap, Step, Step, Flap, Clap];

    // Only a single beat remains even when the original duel used two
    // simultaneous pads. The new pairings depend on the dance phrase.
    let mut beats = std::mem::take(&mut song.notes);
    beats.dedup_by(|a, b| a.t == b.t);
    beats.retain(|n| n.t <= song.duration - 2.5);
    let bpm = crate::library::catalog().tracks[index].bpm;
    let fast = bpm >= 132;
    let recovery = if fast { 6.0 } else { 5.0 };
    let mut notes = Vec::with_capacity(beats.len());
    let mut right = false;
    let mut last_pair = NEVER;
    let mut jump = true;
    let mut previous = NEVER;
    for (phrase, group) in beats.chunks(8).enumerate() {
        let peaks = group
            .iter()
            .filter(|n| n.flags & (PAIR | ACCENT) != 0)
            .count();
        let moves = if phrase == 0 {
            INTRO
        } else if peaks < 2 {
            if (phrase + index).is_multiple_of(2) {
                WADDLE
            } else {
                SWIM
            }
        } else if (phrase + index).is_multiple_of(2) {
            CALL
        } else {
            ANSWER
        };
        for (i, n) in group.iter().enumerate() {
            let accent = n.flags & (PAIR | ACCENT) != 0;
            // Slow phrases keep the pulse. Leave the offbeat free to
            // transfer weight on faster music, especially after a jump.
            let rest = if fast && peaks < 2 {
                i % 2 == 1
            } else if fast || peaks < 2 {
                i % 4 == 3
            } else {
                i == 7
            };
            if phrase != 0 && !accent && (rest || n.t - last_pair < 0.51) && n.t - previous < 0.79 {
                continue;
            }
            previous = n.t;
            // Reserve a full-body move for the strongest downbeats. Give
            // the dancer several measures to recover before the next one.
            if n.flags & PAIR != 0 && n.t - last_pair >= recovery {
                last_pair = n.t;
                for lane in if jump { [0, 3] } else { [1, 2] } {
                    notes.push(Note {
                        t: n.t,
                        lane,
                        flags: ARRANGED | ACCENT | PAIR,
                    });
                }
                jump = !jump;
            } else {
                let lane = match moves[i] {
                    Step => {
                        let lane = if right { 3 } else { 0 };
                        right = !right;
                        lane
                    }
                    Flap => 1,
                    Clap => 2,
                };
                notes.push(Note {
                    t: n.t,
                    lane,
                    flags: ARRANGED | u32::from(accent),
                });
            }
        }
    }
    song.notes = notes;
}

/// The original has a sung rest and a solo with no chart notes. Other
/// recordings have continuous play. Only the intro, dawn and final bow
/// share animation curves with the original, each with its own time origin.
#[derive(Clone, Copy)]
pub(super) struct Routine {
    pub catalog: bool,
    pub recruit_every: usize,
    pub curtain: f32,
    first: f32,
    crest: f32,
    bow_speed: f32,
    pub beats_per_second: f32,
}

#[derive(Clone, Copy)]
pub(super) struct Cues {
    pub intro: f32,
    pub lyrics: f32,
    pub dawn: f32,
    pub bow: f32,
}

impl Routine {
    pub fn new(song: &Song) -> Self {
        let Some(first) = song.notes.first().filter(|n| n.flags & ARRANGED != 0) else {
            return Self {
                catalog: false,
                recruit_every: 10,
                curtain: GRAND,
                first: FIRST,
                crest: LAST_CHORUS,
                bow_speed: 1.0,
                beats_per_second: 2.65,
            };
        };
        let target = song.duration * 0.76;
        let crest = song
            .notes
            .iter()
            .filter(|n| n.flags & ACCENT != 0 && (n.t - target).abs() <= song.duration * 0.085)
            .min_by(|a, b| (a.t - target).abs().total_cmp(&(b.t - target).abs()))
            .map_or(target, |n| n.t);
        let last = song.notes.last().unwrap().t;
        let curtain = (song.duration - 3.25).max(last + WINDOW + 0.24);
        Self {
            catalog: true,
            first: first.t.max(0.1),
            crest,
            curtain,
            bow_speed: (CLASSIC_END - GRAND) / (song.duration - curtain).max(0.1),
            // A clean run can fill the stage even on a quiet, short track.
            recruit_every: (song.notes.len() * 3 / (4 * FRIENDS)).clamp(1, 16),
            beats_per_second: song.beats.len() as f32 / song.duration,
        }
    }

    pub fn cues(self, t: f32) -> Cues {
        if self.catalog {
            Cues {
                intro: t * FIRST / self.first,
                lyrics: NEVER,
                dawn: LAST_CHORUS + (t - self.crest),
                bow: GRAND + (t - self.curtain) * self.bow_speed,
            }
        } else {
            Cues {
                intro: t,
                lyrics: t,
                dawn: t,
                bow: t,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{game::Track, library};

    #[test]
    fn every_dance_can_be_played_with_the_four_buttons() {
        let songs = &library::catalog().tracks;
        let mut shortest = f32::MAX;
        let mut longest = 0.0_f32;
        for (index, entry) in songs.iter().enumerate() {
            let song = library::arrangement(3, index).unwrap();
            let mut game = Game::new(&song);
            let mut run = Run::default();
            let catalog = index != Track::Penguin as usize;
            assert_eq!(game.routine.catalog, catalog, "song {index}");
            shortest = shortest.min(song.duration);
            longest = longest.max(song.duration);
            if catalog {
                assert!(song.notes.len() < entry.count, "unchanged duel {index}");
                assert!(song.notes.last().unwrap().t + WINDOW < song.duration - 2.0);
                let mut foot = None;
                let mut pairs = 0;
                for pads in song.notes.chunk_by(|a, b| a.t == b.t) {
                    let n = pads[0];
                    assert!(song.beats.binary_search_by(|t| t.total_cmp(&n.t)).is_ok());
                    assert!(pads
                        .iter()
                        .all(|p| p.flags & ARRANGED != 0 && (0..4).contains(&p.lane)));
                    if pads.len() == 2 {
                        pairs += 1;
                        assert_eq!(pads[0].lane + pads[1].lane, 3);
                        assert!(pads.iter().all(|p| p.flags & PAIR != 0));
                    } else {
                        assert_eq!(pads.len(), 1);
                        if n.lane == 0 || n.lane == 3 {
                            assert_ne!(foot, Some(n.lane));
                            foot = Some(n.lane);
                        }
                    }
                }
                assert!(pairs > 0, "missing jump in {index}");
            }
            // Check both ends of each hit window. A demonstration run
            // would miss defects in input suppression or rail visibility.
            for n in &song.notes {
                for time in [n.t - WINDOW, n.t + WINDOW] {
                    let cue = game.routine.cues(time);
                    assert_eq!(
                        Game::hide_rails(cue),
                        0.0,
                        "hidden pad at {time} in {index}"
                    );
                    assert!(!(FREEZE..SWAY).contains(&cue.lyrics));
                }
            }
            let mut next = 0;
            let hz = [30.0, 45.0, 60.0][index % 3];
            for i in 0..=(song.duration * hz).ceil() as usize {
                let t = i as f32 / hz;
                let start = next;
                let mut keys = [Key::A; 2];
                while next < song.notes.len() && song.notes[next].t <= t {
                    keys[next - start] = PADS[song.notes[next].lane as usize];
                    next += 1;
                }
                let frame = song.frame(t, 1.0 / hz, false, false);
                run.tick(frame.dt);
                game.update(&frame, &Pad::press(&keys[..next - start]), &mut run);
            }
            assert_eq!(run.perfect as usize, song.notes.len(), "song {index}");
            assert_eq!(run.combo, run.perfect);
            assert_eq!(run.energy, 1.0);
            assert!(game.joined.iter().all(|&t| t != NEVER));
            if catalog {
                assert!(game.freeze == Freeze::Waiting);
                assert_eq!(game.frenzy, 0);
                let score = song
                    .notes
                    .iter()
                    .map(|n| if n.flags & ACCENT != 0 { 450 } else { 300 })
                    .sum::<u32>();
                assert_eq!(run.score, score, "unexpected break bonus in {index}");
            } else {
                assert!(game.freeze == Freeze::Held);
                assert_eq!(song.notes.len(), 207);
            }
        }
        assert!(shortest < FREEZE && longest > GRAND);
    }
}
