//! A continuous beam of constant projected width. Its leading edge touches
//! the score plane and the rest carries the player's turns off screen.
use super::*;

const SAMPLES: usize = 33;
const CYAN: u32 = 0x10edff;
const SPAN: f32 = 0.4;

fn trajectory(game: &Game, cue: f32) -> (Vec3, [Vec2; SAMPLES]) {
    let age = cue - LAST_PICKUP;
    let lift = smooth(age / 2.7);
    let head = game.traces[0];
    let drift = vec3(
        1.40 * (age * 1.19).sin(),
        0.51 + 0.19 * (age * 1.73).sin(),
        -0.62,
    ) * lift;
    let at = Vec3::Z * PLANE + radial(head.lane - game.camera) * ORBIT + drift;

    // Sample by music time, not frame count. Always move down the image
    // so quick reversals never fold the beam back across incoming stars.
    let phase = age * 1.19;
    let base = phase.sin();
    let mut k = 0;
    let mut path: [Vec2; SAMPLES] = std::array::from_fn(|i| {
        let u = i as f32 / (SAMPLES - 1) as f32;
        let time = head.time - SPAN * u;
        while k + 2 < TAIL && game.traces[k + 1].time > time {
            k += 1;
        }
        let (a, b) = (game.traces[k], game.traces[k + 1]);
        let t = ((a.time - time) / (a.time - b.time).max(0.0001)).clamp(0., 1.);
        let turn = (a.lane - head.lane) + (b.lane - a.lane) * t;
        let bend = 2.15 * (turn * 0.34).clamp(-1.47, 1.47).sin();
        let wave = if lift > 0. {
            1.32 * ((phase - 3.9 * u).sin() - base)
        } else {
            0.
        };
        vec2(bend + wave * lift, -u * (3.25 + 1.1 * lift))
    });
    // Smooth lane changes, leaving the actual scoring position pinned.
    for _ in 0..3 {
        let mut prev = path[0];
        for i in 1..SAMPLES - 1 {
            let v = path[i];
            path[i] = (prev + v * 2. + path[i + 1]) * 0.25;
            prev = v;
        }
    }
    (at, path)
}

fn half_width(path: &[Vec2; SAMPLES], i: usize, radius: f32) -> Vec2 {
    (path[(i + 1).min(SAMPLES - 1)] - path[i.saturating_sub(1)])
        .normalize_or_zero()
        .perp()
        * radius
}

fn beam(b: &mut Batch, at: Vec3, path: &[Vec2; SAMPLES], radius: f32, tint: u32, pulse: f32) {
    let (origin, right, up) = b.billboard(at);
    let plane = |p: Vec2| right * p.x + up * p.y;
    let slices: [_; SAMPLES] = std::array::from_fn(|i| {
        let t = i as f32 / (SAMPLES - 1) as f32;
        let color = mix(CYAN, tint, smooth(t * 1.32));
        (
            origin + plane(path[i]),
            plane(half_width(path, i, radius)),
            color,
        )
    });
    b.grid(
        5,
        SAMPLES,
        slices.iter().flat_map(|&(p, w, edge)| {
            let rim = mix(0x125fff, edge, 0.58);
            let white = mix(edge, 0xffffff, 0.83);
            [
                (p - w, Vec3::ZERO, rim),
                (p - w * 0.56, Vec3::ZERO, white),
                (p, Vec3::ZERO, 0xffffff),
                (p + w * 0.56, Vec3::ZERO, white),
                (p + w, Vec3::ZERO, rim),
            ]
        }),
    );
    // Cap the stroke with half-discs of exactly its own radius. No
    // separate sprite at the scoring end, even when a beat is struck.
    let mut cap = |i: usize, sign: f32| {
        let (p, w, edge) = slices[i];
        let tangent = plane(half_width(path, i, radius).perp()) * sign;
        b.grid(
            3,
            11,
            (0..=10).flat_map(|k| {
                let (sin, cos) = (k as f32 * TAU / 20.).sin_cos();
                let ray = w * cos + tangent * sin;
                [
                    (p, Vec3::ZERO, 0xffffff),
                    (p + ray * 0.56, Vec3::ZERO, mix(edge, 0xffffff, 0.83)),
                    (p + ray, Vec3::ZERO, mix(0x125fff, edge, 0.58)),
                ]
            }),
        );
        (p + tangent * 4.3, w * 4.3, edge, 1.)
    };
    let start = cap(0, 1.);
    let end = cap(SAMPLES - 1, -1.);
    b.glow_strip(
        std::iter::once(start)
            .chain(slices.into_iter().map(|(p, w, c)| (p, w * 4.3, c, 0.)))
            .chain(std::iter::once(end)),
        0.63 + 0.23 * pulse,
    );
}

pub(super) fn flight(b: &mut Batch, game: &Game, f: &Frame, run: &Run) {
    let cue = f.cue(SCORE_DURATION);
    let color = if band(cue) == 3 {
        0x775aff
    } else {
        BANDS[band(cue)]
    };
    let tint = mix(color, RED, run.hurt);
    let (at, path) = trajectory(game, cue);
    beam(
        b,
        at,
        &path,
        0.078,
        tint,
        (f.pulse + run.impact * 0.65).min(1.),
    );
}

pub(super) fn portrait(b: &mut Batch, center: Vec3, size: f32, time: f32, turn: f32) {
    let turn = turn.clamp(-1., 1.);
    let path = std::array::from_fn(|i| {
        let t = i as f32 / (SAMPLES - 1) as f32;
        let x = 0.63 * turn * (1. - t)
            + 0.28 * (time * 2.7 - t * TAU).sin() * (0.46 + 2.16 * t * (1. - t));
        vec2(x, (0.81 - 1.62 * t) * (1. - 0.29 * turn.abs())) * size
    });
    beam(
        b,
        center,
        &path,
        0.056 * size,
        0x954aff,
        0.5 + 0.5 * (time * 4.).cos(),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn beam_keeps_its_width_through_lane_wraps_and_sunrise() {
        let song = crate::game::Track::Spectrum.load();
        let mut reference = None::<[Vec2; SAMPLES]>;
        for hz in [30., 60., 120.] {
            let mut game = Game::new(&song);
            game.camera = 15.9;
            *game.traces = std::array::from_fn(|i| {
                let age = i as f32 / hz;
                Trace {
                    time: 24. - age,
                    lane: 16.1 - 8. * age,
                }
            });
            let (head, path) = trajectory(&game, 24.);
            assert!(head.distance(Vec3::Z * PLANE + radial(0.2) * ORBIT) < 1e-5);
            if let Some(earlier) = reference {
                for (a, b) in earlier.iter().zip(path) {
                    assert!(a.distance(b) < 1e-4);
                }
            }
            reference = Some(path);
            for line in [path, trajectory(&game, 153.).1] {
                assert_eq!(line[0], Vec2::ZERO);
                assert!(line[SAMPLES - 1].y < -3.);
                assert!(line.windows(2).all(|p| p[1].y < p[0].y));
                for i in 0..SAMPLES {
                    assert!((half_width(&line, i, 0.078).length() - 0.078).abs() < 1e-5);
                }
            }
        }
    }
}
