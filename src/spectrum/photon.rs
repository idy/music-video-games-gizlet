//! One luminous point and one tapered ribbon. The core stays white across
//! the spectrum so it never looks like one of the faceted pickups.
use super::*;

const SAMPLES: usize = 19;
const CYAN: u32 = 0x21e9ff;

fn streak(b: &mut Batch, eye: Vec3, path: &[Vec3; SAMPLES], r: f32, tint: u32) {
    let mut side = Vec3::X;

    // Use the projected tangent, even at the apex of a turn. The same
    // ribbon carries the white centre line and its soft colored edges.
    let track = path.iter().enumerate().flat_map(|(i, &p)| {
        let t = i as f32 / (SAMPLES - 1) as f32;
        let before = path[i.saturating_sub(1)] - eye;
        let after = path[(i + 1).min(SAMPLES - 1)] - eye;
        let normal = before.cross(after).normalize_or_zero();
        if normal.length_squared() > 0.5 {
            let n = if normal.dot(side) < 0. {
                -normal
            } else {
                normal
            };
            side = if i == 0 {
                n
            } else {
                side.lerp(n, 0.75).normalize_or_zero()
            };
        }
        let width = side * r * 0.70 * (1. - t) * (1. - 0.32 * t);
        let edge = mix(tint, 0x214685, t * 0.82);
        let inner = mix(CYAN, edge, t);
        let center = mix(0xf7ffff, inner, smooth(t));
        [
            (p - width, Vec3::ZERO, edge),
            (p - width * 0.56, Vec3::ZERO, inner),
            (p, Vec3::ZERO, center),
            (p + width * 0.56, Vec3::ZERO, inner),
            (p + width, Vec3::ZERO, edge),
        ]
    });
    b.grid(5, SAMPLES, track);
    for i in (2..SAMPLES).step_by(3) {
        let k = 1. - i as f32 / (SAMPLES - 1) as f32;
        let p = path[i] + (eye - path[i]).normalize_or_zero() * r;
        b.glow(p, r * (1.1 + k), tint, 0.36 * k);
    }
}

fn point(b: &mut Batch, eye: Vec3, at: Vec3, r: f32, tint: u32) {
    let view = (eye - at).normalize_or_zero();
    // Face the light towards the camera and offset it along the view ray
    // so the trail joins behind the bright centre even on steep turns.
    let center = at + view * r * 1.7;
    let (x, y) = view.any_orthonormal_pair();
    let disk = (0..=32).flat_map(|i| {
        let (s, c) = (i as f32 * TAU / 32.).sin_cos();
        let ray = (x * c + y * s) * r;
        [
            (center, Vec3::ZERO, 0xffffff),
            (center + ray * 0.64, Vec3::ZERO, 0xf4ffff),
            (center + ray * 0.89, Vec3::ZERO, 0x93ffff),
            (center + ray, Vec3::ZERO, CYAN),
        ]
    });
    b.grid(4, 33, disk);
    b.glow(at, r * 5.1, tint, 0.43);
    b.glow(at, r * 2.75, CYAN, 0.81);
}

pub(super) fn flight(b: &mut Batch, game: &Game, f: &Frame, run: &Run) {
    let cue = f.cue(SCORE_DURATION);
    let color = if band(cue) == 3 {
        0x4387ff
    } else {
        BANDS[band(cue)]
    };
    let hue = mix(mix(0x0799ff, color, 0.67), RED, run.hurt);
    let radius = 0.154 + 0.017 * f.pulse + 0.023 * run.impact;

    let path = trajectory(game, f);
    let eye = vec3(0., -0.38, 0.);
    streak(b, eye, &path, radius, hue);
    point(b, eye, path[0], radius, hue);
}

fn trajectory(game: &Game, f: &Frame) -> [Vec3; SAMPLES] {
    let cue = f.cue(SCORE_DURATION);
    let sunrise = smooth((cue - LAST_PICKUP) / 2.7);
    // Resample the measured headings over a fixed time span so the tail
    // has the same length at 30, 60 and 120 Hz. In the open sky it banks
    // gently over the horizon while remaining a single point of light.
    let mut k = 0;
    let span = 0.167 - 0.067 * game.lean.abs();
    std::array::from_fn(|i| {
        let u = i as f32 / (SAMPLES - 1) as f32;
        let time = f.t - span * u;
        while k + 2 < TAIL && game.traces[k + 1].time > time {
            k += 1;
        }
        let (a, d) = (game.traces[k], game.traces[k + 1]);
        let v = ((a.time - time) / (a.time - d.time).max(0.0001)).clamp(0., 1.);
        let lane = a.lane + (d.lane - a.lane) * v - game.camera;
        let age = cue - LAST_PICKUP - u * (span + 1.05 * sunrise);
        let lift = smooth(age / 2.7);
        let drift = vec3(
            1.40 * (age * 1.19).sin(),
            0.51 + 0.19 * (age * 1.73).sin(),
            -0.62,
        ) * lift;
        Vec3::Z * (PLANE + u * (1.96 + 0.61 * sunrise)) + radial(lane) * ORBIT + drift
    })
}

pub(super) fn portrait(b: &mut Batch, center: Vec3, size: f32, time: f32, turn: f32) {
    let turn = turn.clamp(-1., 1.);
    let eye = Vec3::Z * 10.;
    let tint = mix(0x347dff, 0x03cdff, 0.5 + 0.5 * turn);
    let radius = size * (0.173 + 0.011 * (time * 4.).cos());
    let head = center
        + vec3(
            0.92 * turn,
            0.045 * (time * 2.6).sin() + 0.26 * turn * turn,
            0.,
        ) * size;
    if turn.abs() > 0.09 {
        let path = std::array::from_fn(|i| {
            let u = i as f32 / (SAMPLES - 1) as f32;
            head - vec3(turn * 0.98, turn.abs() * (0.33 - 0.10 * u), 0.08) * size * u
        });
        streak(b, eye, &path, radius * smooth(turn.abs() / 0.60), tint);
    }
    point(b, eye, head, radius, tint);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trail_tracks_one_continuous_turn_at_different_frame_rates() {
        let song = crate::game::Track::Spectrum.load();
        let mut reference = None::<[Vec3; SAMPLES]>;
        for hz in [30., 60., 120.] {
            let mut game = Game::new(&song);
            game.camera = 15.9;
            game.lean = 0.5;
            game.traces = std::array::from_fn(|i| {
                let age = i as f32 / hz;
                Trace {
                    time: 24. - age,
                    lane: 16.1 - 8. * age,
                }
            });
            let path = trajectory(&game, &song.frame(24., 1. / hz, false, false));
            let head = Vec3::Z * PLANE + radial(0.2) * ORBIT;
            assert!(head.distance(path[0]) < 0.00001);
            assert!(path.windows(2).all(|pair| pair[1].z > pair[0].z));
            if let Some(earlier) = reference {
                for (a, b) in earlier.iter().zip(path) {
                    assert!(a.distance(b) < 0.0001);
                }
            }
            reference = Some(path);
        }
    }
}
