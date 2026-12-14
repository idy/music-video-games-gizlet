//! Turn the measured pulses in a song's battle chart into a rolling flight
//! path. Each row is a sequence of signed lane changes over eight beats.
use super::*;

const CURVES: [[i32; 8]; 6] = [
    [1, 1, 2, 1, 1, 1, 2, 1],
    [2, 1, 1, 2, -2, -1, -1, -2],
    [2, 2, -1, -1, 2, 2, -1, -1],
    [2, 1, 0, -1, -2, -1, 0, 1],
    [3, -1, -1, -1, -3, 1, 1, 1],
    [1, 1, 2, -1, -1, -1, -2, 1],
];

struct Turn {
    t: f32,
    step: i32,
    flags: u32,
}

/// Leave time to see the next arrow, start a D-pad tap and transition to a
/// sustained press. Long intervals permit a quarter-turn but never a blind
/// leap to the opposite side of the tunnel.
fn reach(seconds: f32) -> i32 {
    match seconds {
        ..0.405 => 1,
        ..0.500 => 2,
        ..0.650 => 3,
        _ => 4,
    }
}

pub fn arrange(song: &mut Song, index: usize) {
    const ACCENT: u32 = 1;
    const CHORD: u32 = 2;
    let finish = song.duration * (LAST_PICKUP / SCORE_DURATION);
    let beats = &song.beats;
    // Both halves of a chord carry the same measured accent. One attack
    // becomes one maneuver, even when the battle chart calls for two hands.
    let attacks = &mut song.notes;
    attacks.dedup_by(|a, b| a.t == b.t);
    attacks.retain(|n| n.t <= finish);
    let mut turns: Vec<Turn> = Vec::with_capacity(attacks.len());
    let mut last_gate = 12.5;
    let mut last_half = 12.;
    let mut source = 0;
    for (phrase, grid) in beats.chunks(8).enumerate() {
        let begin = source;
        while source < attacks.len() && attacks[source].t <= grid[grid.len() - 1] {
            source += 1;
        }
        let group = &attacks[begin..source];
        let Some(first) = group.first() else { continue };
        let energy = group
            .iter()
            .filter(|n| n.flags & (ACCENT | CHORD) != 0)
            .count();
        let curve = CURVES[(index + phrase + first.lane as usize + energy) % CURVES.len()];
        let side = if first.lane < 2 { -1 } else { 1 };
        for note in group {
            let t = note.t;
            let slot = grid.partition_point(|&beat| beat < t);
            let beat = phrase * 8 + slot;
            let next = beats.get(beat + 1).copied().unwrap_or(t);
            let span = next - t;
            let strong = note.flags & ACCENT != 0;
            let paired = note.flags & CHORD != 0;
            // Keep full runs in loud phrases. On very fast, quiet phrases
            // the skipped beats leave time to straighten out of a turn.
            if span < 0.44 && slot % 2 == 1 && !strong && !paired && (energy < 2 || slot == 7) {
                continue;
            }
            let since = t - last_gate;
            let gate = slot.is_multiple_of(4)
                && t < finish - 1.5
                && ((paired && since >= 3.2) || (strong && since >= 4.8) || since >= 7.6);
            let step = curve[slot] * side;
            if gate {
                // A red barrier asks for a deliberate 3- or 4-lane carve.
                // Clear the lead-in instead of crowding stars into the turn.
                while turns.last().is_some_and(|prior| t - prior.t < 0.55) {
                    turns.pop();
                }
                last_gate = t;
                turns.push(Turn {
                    t,
                    step: step.signum() * if strong { 4 } else { 3 },
                    flags: GATE,
                });
                continue;
            }
            let step = if turns.len() < 5 {
                side * if turns.len() < 3 { 1 } else { -1 }
            } else if strong && step != 0 {
                step.signum() * (step.abs() + 1).min(3)
            } else {
                step
            };
            turns.push(Turn { t, step, flags: 0 });
            // On a slow accent the second light falls precisely between
            // measured beats, so changes in the recorded tempo carry through.
            let half = (t + next) * 0.5;
            if strong && span >= 0.60 && half <= finish && t - last_half > 2.4 {
                turns.push(Turn {
                    t: half,
                    step: if step == 0 { side } else { step.signum() },
                    flags: HALF,
                });
                last_half = half;
            }
        }
    }
    song.notes.clear();
    song.notes.reserve(turns.len());
    let mut lane: i32 = 0;
    let mut last = 0.;
    let mut exit = 0;
    for turn in turns {
        let limit = reach(turn.t - last);
        // Meet players near the inside of the gap, where the arrows disappear.
        let step = if song.notes.is_empty() {
            0
        } else if exit != 0 {
            exit
        } else {
            turn.step
        }
        .clamp(-limit, limit);
        lane = (lane + step).rem_euclid(16);
        song.notes.push(Note {
            t: turn.t,
            lane,
            flags: turn.flags,
        });
        exit = if turn.flags == GATE {
            -step.signum()
        } else {
            0
        };
        last = turn.t;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quiet_fast_passages_thin_out_and_slow_accents_split() {
        for interval in [0.35, 0.72] {
            let chart = |flags| {
                let beats: Vec<_> = (0..160).map(|i| i as f32 * interval).collect();
                let notes = beats
                    .iter()
                    .copied()
                    .filter(|&t| t >= 3.5)
                    .map(|t| Note { t, flags, lane: 0 })
                    .collect();
                let mut song = Song {
                    title: "",
                    duration: 160. * interval,
                    beats,
                    notes,
                    lyrics: vec![],
                };
                arrange(&mut song, 0);
                song.notes
            };
            let quiet = chart(0);
            let loud = chart(1);
            assert!(loud.len() > quiet.len());
            assert!(quiet.iter().all(|n| n.flags != HALF));
            assert_eq!(loud.iter().any(|n| n.flags == HALF), interval > 0.60);
        }
    }
}
