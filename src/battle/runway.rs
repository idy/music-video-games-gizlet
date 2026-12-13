//! The note surface is a perspective plane. Labels and targets use the
//! same projection as their beveled keys, including on wider displays.
use super::arena::Lens;
use super::*;

const START: f32 = 212.;
const STRIKE: f32 = 379.;
const WIDTH: f32 = 94.;
const KEY_NAMES: [&str; 4] = ["L1", "", "A", "R1"];

#[derive(Clone, Copy)]
struct PadSite {
    x: f32,
    y: f32,
    scale: f32,
    d: f32,
}

fn site(lane: f32, u: f32) -> PadSite {
    let scale = 0.547 + 0.453 * u;
    PadSite {
        x: 320. + (lane - 1.5) * WIDTH * scale,
        y: START + (STRIKE - START) * u,
        scale,
        d: 4.82 / scale,
    }
}

// Push the key and its glyph together. The beat line stays fixed.
fn receptor(lane: usize, strike: Strike, t: f32) -> PadSite {
    let mut key = site(lane as f32, 1.);
    let age = t - strike.time;
    if (0.0..0.234).contains(&age) {
        if strike.grade == Grade::Miss {
            key.x += 4.1 * (age * 88.).sin() * strike.hurt(t);
        } else {
            let u = age / 0.234;
            key.y += 5.8 * (u * 4.81).cos() * (1. - u);
        }
    }
    key
}

fn pending<'a>(g: &'a Game, f: &'a Frame) -> impl Iterator<Item = (Note, PadSite)> + 'a {
    f.song
        .notes
        .iter()
        .copied()
        .enumerate()
        .skip(g.first)
        .take_while(|(_, n)| n.t <= f.t + LEAD)
        .filter(|(i, _)| !g.consumed[*i])
        .map(|(_, n)| {
            let lead = (n.t - f.t) / LEAD;
            // Slight acceleration into the line keeps an approaching key
            // clear of the previous flash. It coasts just below for late taps.
            let u = 1.
                - if lead < 0. {
                    lead * 0.418
                } else {
                    lead * (1.162 - 0.162 * lead)
                };
            (n, site(n.lane as f32, u))
        })
}

fn deck(b: &mut Batch, g: &Game, f: &Frame, lens: &Lens) {
    let pt = |lane, u, z| {
        let a = site(lane, u);
        lens.at(a.x, a.y, a.d - z)
    };
    let strip = |b: &mut Batch, left, right, start, end, z, c| {
        b.quad(
            pt(left, start, z),
            pt(right, start, z),
            pt(right, end, z),
            pt(left, end, z),
            c,
        );
    };
    strip(b, -0.609, 3.609, -0.014, 1.245, -0.1, 0x111126);
    let phase = f.beat.fract();
    for s in [-1., 1.] {
        let side = |l: f32| 1.5 + s * (2. + l);
        strip(b, side(0.), side(0.092), 0., 1.226, 0., 0x696299);
        strip(b, side(0.037), side(0.056), 0., 1.219, 0.009, 0xcfdcf6);
        for i in 0..8 {
            let u = (i as f32 + phase) * 0.153;
            strip(
                b,
                side(0.04),
                side(0.079),
                u,
                u + 0.037,
                0.023,
                if s < 0. { MINT } else { PINK },
            );
        }
    }
    for (lane, &color) in NOTE.iter().enumerate() {
        let row = lane as f32;
        let press = g.presses[lane];
        let power = press.power(f.t);
        let hit = press.hurt(f.t);
        let deck = if lane % 2 == 0 { 0x191b42 } else { 0x202451 };
        let edge = mix(
            mix(deck, color, 0.049 + power * 0.36),
            0x861c4a,
            hit * 0.496,
        );
        let top = mix(0x161a3c, color, 0.11);
        let p = |x: f32, u| pt(row + x, u, 0.);
        let [a, d, v, e] = [
            p(-0.489, 0.),
            p(0.489, 0.),
            p(0.489, 1.219),
            p(-0.489, 1.219),
        ];
        b.gradient([a, d, v], [Vec3::ZERO; 3], [top, top, edge]);
        b.gradient([a, v, e], [Vec3::ZERO; 3], [top, edge, edge]);
        for s in [-1., 1.] {
            strip(
                b,
                row + s * 0.452,
                row + s * 0.479,
                0.,
                1.211,
                0.012,
                mix(deck, color, 0.36 + 0.53 * power),
            );
        }
        for i in 0..4 {
            let u = (i as f32 + phase) * 0.266;
            strip(
                b,
                row - 0.389,
                row + 0.389,
                u,
                u + 0.007,
                0.018,
                mix(deck, color, 0.27),
            );
        }
        if power > 0. {
            // Return a wave along the rails behind the incoming notes.
            let u = ease((f.t - press.time) / 0.287);
            let y = 1. - 0.968 * u;
            for side in [-1., 1.] {
                let outer = row + side * 0.464;
                strip(
                    b,
                    outer,
                    outer - side * 0.052,
                    y,
                    (y + 0.164).min(1.024),
                    0.054,
                    WHITE,
                );
                let a = pt(outer, y, 0.061);
                let c = pt(outer - side * 0.246, (y + 0.17).min(1.034), 0.061);
                b.gradient(
                    [a, pt(outer, y + 0.164, 0.061), c],
                    [Vec3::ZERO; 3],
                    [WHITE, color, edge],
                );
                b.glow(a, 0.219, color, 0.583 * power);
            }
        }
    }
    strip(b, -0.546, 3.546, 0.992, 1.016, 0.044, WHITE);
    strip(b, -0.587, 3.587, 1.216, 1.227, 0.037, 0x877cbb);
}

fn tile(b: &mut Batch, lens: &Lens, p: PadSite, color: u32, active: bool, boost: f32) {
    let outline = if active { INK } else { color };
    let top = if active {
        mix(color, WHITE, 0.314)
    } else {
        mix(0x2b3156, color, 0.95 * boost)
    };
    let lower = if active {
        color
    } else {
        mix(INK, color, 0.747 * boost)
    };
    let w = if active { 33. } else { 39. };
    let h = if active { 16. } else { 22. };
    let scale = if active {
        p.scale.sqrt()
    } else {
        1. + boost * 0.072
    };
    let cut = if active { 8. } else { 11. };
    let outline_pts = [
        (-w + cut, -h),
        (w - cut, -h),
        (w, -h + cut),
        (w, h - cut),
        (w - cut, h),
        (-w + cut, h),
        (-w, h - cut),
        (-w, -h + cut),
    ];
    // Keep the approaching key above the physical rim of its receptor.
    let z = if active { p.d - 1.329 } else { p.d - 0.464 };
    let pt = |i: usize, r: f32, y: f32, d: f32| {
        let (x, v) = outline_pts[i % 8];
        lens.at(p.x + x * scale * r, p.y + (v * r + y) * scale, z - d)
    };
    for i in 0..8 {
        let j = i + 1;
        let bevel = match i {
            0 | 1 | 7 => {
                if active {
                    WHITE
                } else {
                    mix(color, WHITE, 0.637)
                }
            }
            3..=5 => mix(color, INK, 0.418),
            _ => color,
        };
        b.quad(
            pt(i, 1.07, 5., 0.),
            pt(j, 1.07, 5., 0.),
            pt(j, 1.062, 0., 0.061),
            pt(i, 1.062, 0., 0.061),
            INK,
        );
        b.quad(
            pt(i, 1.062, 0., 0.061),
            pt(j, 1.062, 0., 0.061),
            pt(j, 1., 0., 0.082),
            pt(i, 1., 0., 0.082),
            outline,
        );
        b.quad(
            pt(i, 1., 0., 0.082),
            pt(j, 1., 0., 0.082),
            pt(j, 0.849, 0., 0.168),
            pt(i, 0.849, 0., 0.168),
            bevel,
        );
        let tint = |k: usize| {
            if outline_pts[k % 8].1 < 0. {
                top
            } else {
                lower
            }
        };
        b.gradient(
            [
                pt(i, 0.849, 0., 0.168),
                pt(j, 0.849, 0., 0.168),
                lens.at(p.x, p.y, z - 0.169),
            ],
            [Vec3::ZERO; 3],
            [tint(i), tint(j), mix(top, lower, 0.5)],
        );
    }
}

pub(super) fn draw(b: &mut Batch, g: &Game, f: &Frame, lens: &Lens) {
    deck(b, g, f, lens);
    for s in [-1., 1.] {
        let x = 320. + s * 203.;
        let col = if s < 0. { MINT } else { PINK };
        let p = |dx: f32, dy| lens.at(x + dx * s, STRIKE + dy, 3.918);
        b.tri(p(-8., 0.), p(3., -9.), p(3., 9.), WHITE);
        b.glow(p(-4., 0.), 0.142, col, 0.61 + f.pulse * 0.32);
    }
    for (i, &color) in NOTE.iter().enumerate() {
        let strike = g.presses[i];
        let p = receptor(i, strike, f.t);
        let a = sat((f.t - strike.time) / 0.375);
        let miss = strike.grade == Grade::Miss;
        let shade = if miss && a < 0.75 { 0xff355c } else { color };
        tile(b, lens, p, shade, false, strike.power(f.t));
        if a >= 1. {
            continue;
        }
        if miss {
            for side in [-1., 1.] {
                let dx = side * (39. + 8. * a);
                let pos = |x, y| lens.at(p.x + dx + x, p.y + y, 3.84);
                b.tri(pos(0., -12.), pos(0., 12.), pos(side * 6., 0.), shade);
            }
            continue;
        }
        // Eight tapered sparks follow a ballistic path around the pressed key.
        for j in 0..10 {
            let k = j as f32;
            let (x, y) = (k * TAU / 10.).sin_cos();
            let pos = |v: f32| {
                lens.at(
                    p.x + x * (31. + v * 24.),
                    p.y + y * (19. + v * 13.) - v * (61. + k * 3.) + 76. * v * v,
                    3.913,
                )
            };
            let point = pos(a);
            let w = (Vec3::X * y - Vec3::Y * x) * (0.025 * (1. - a));
            b.gradient(
                [point - w, point + w, pos((a - 0.195).max(-0.103))],
                [Vec3::ZERO; 3],
                [WHITE, WHITE, shade],
            );
            b.glow(point, 0.082, shade, 0.811 * (1. - a));
        }
    }
    let mut previous: Option<(f32, PadSite)> = None;
    for (n, p) in pending(g, f) {
        let c = NOTE[n.lane as usize];
        if let Some((_, q)) = previous.filter(|(t, _)| *t == n.t) {
            let line = |x, y| lens.at(x, y, p.d - 0.41);
            b.quad(
                line(q.x, p.y - 2.3),
                line(p.x, p.y - 2.3),
                line(p.x, p.y + 2.3),
                line(q.x, p.y + 2.3),
                GOLD,
            );
            let x = 0.5 * (p.x + q.x);
            b.quad(
                line(x - 5.6, p.y),
                line(x, p.y + 6.9),
                line(x + 5.6, p.y),
                line(x, p.y - 6.9),
                WHITE,
            );
            b.glow(lens.at(x, p.y, p.d - 0.5), 0.269, GOLD, 0.54);
        }
        previous = Some((n.t, p));
        let x = p.x;
        let trail = site(
            n.lane as f32,
            ((p.y - START) / (STRIKE - START) - 0.203).max(0.),
        );
        let w = 29. * p.scale;
        b.gradient(
            [
                lens.at(x - w, p.y, p.d - 0.328),
                lens.at(x + w, p.y, p.d - 0.328),
                lens.at(trail.x, trail.y, trail.d - 0.253),
            ],
            [Vec3::ZERO; 3],
            [mix(c, INK, 0.23), mix(c, INK, 0.23), 0x202452],
        );
        let tail = |dx: f32| lens.at(trail.x + dx * trail.scale, trail.y, trail.d - 0.374);
        if p.y > START + 11. {
            for s in [-1., 1.] {
                let tip = lens.at(x + s * w, p.y, p.d - 0.419);
                b.tri(tip, tail(18. * s), tail(25. * s), mix(c, INK, 0.445));
            }
        }
        tile(b, lens, p, c, true, 0.);
        b.glow(lens.at(x, p.y, p.d - 0.481), p.scale * 0.776, c, 0.436);
    }
}

fn key(ui: &Ui, x: f32, y: f32, lane: usize, size: f32, c: u32) {
    if lane == 1 {
        let v = |u: f32, w: f32| vec2(x + size * u, y + size * w);
        ui.tri(v(-0.648, 0.), v(-0.016, -0.419), v(-0.016, 0.419), c);
        ui.rect(
            x - size * 0.082,
            y - size * 0.112,
            size * 0.667,
            size * 0.224,
            0.4,
            c,
        );
    } else {
        ui.text(x, y - size * 0.544, size, KEY_NAMES[lane], c);
    }
}

fn scoreboard(ui: &Ui, g: &Game, f: &Frame, run: &Run) {
    for (player, score, combo, strike, c) in [
        (true, run.score, run.combo, g.player, MINT),
        (false, g.score, g.streak, g.rival, PINK),
    ] {
        let label = match (player, f.zh) {
            (true, true) => "玩家",
            (false, true) => "对手",
            (true, false) => "YOU",
            _ => "RIVAL",
        };
        let x = if player { 14. } else { 431. };
        let offset = if player { 0. } else { 130. };
        ui.panel(x, 10., 195., 42., 12., 0x080c27, 237);
        ui.rect(x + 5. + offset, 15., 55., 32., 8., c);
        ui.fit_text(x + 32.5 + offset, 21., 17., 48., label, INK);
        let sx = if player { x + 126. } else { x + 69. };
        ui.text(sx, 16., 26., &format!("{score:06}"), WHITE);
        let age = f.t - strike.time;
        let charge = g.gestures[usize::from(!player)].bloom(f.t);
        if combo > 0 {
            let pos = x + 32. + offset;
            let raised = charge * 2.;
            let size = 17. + raised;
            ui.rect(
                pos - 28. - raised,
                54.,
                56. + 2. * raised,
                21. + raised,
                7.,
                mix(INK, GOLD, charge),
            );
            ui.text(
                pos,
                55.,
                size,
                &format!("x{combo}"),
                if charge > 0.461 { INK } else { c },
            );
        }
        // The crown is based on the scores actually shown. A tie has no crown.
        if run.score != g.score && player == g.leader.is_gt() {
            let pos = if player { 84. } else { 556. };
            let bounce = 1. - ease((f.t - g.lead_time) / 0.449);
            let p = |dx: f32, dy: f32| vec2(pos + dx, 30. - 3.1 * bounce + dy);
            ui.tri(p(-7., -3.), p(-5., 4.), p(2., 4.), GOLD);
            ui.tri(p(7., -3.), p(5., 4.), p(-2., 4.), GOLD);
            ui.tri(p(0., -7.), p(5., 4.), p(-5., 4.), GOLD);
            ui.rect(pos - 5., 35. - 3.1 * bounce, 10., 1.7, 0.8, GOLD);
        }
        if age < 0.381 {
            let (word, shade) = match strike.grade {
                Grade::Perfect => (if f.zh { "完美!" } else { "PERFECT!" }, GOLD),
                Grade::Good => (if f.zh { "命中!" } else { "GOOD!" }, MINT),
                Grade::Miss => (if f.zh { "错过" } else { "MISS" }, PINK),
            };
            let y = 54. + 3. * strike.power(f.t);
            let size = 17. + 3. * strike.power(f.t);
            let w = ui.width(size, word) + 17.;
            ui.rect(sx - w * 0.5, y, w, size + 4., 7., INK);
            ui.text(sx, y + 0.4, size, word, shade);
        }
    }
    ui.rect(217., 18., 206., 21., 9., INK);
    ui.rect(222., 23., 196., 11., 4., PINK);
    let x = 222. + 196. * g.shown_ratio;
    ui.rect(222., 23., x - 222., 11., 4., MINT);
    ui.line(320., 18., 320., 39., 2.2, WHITE);
    let x = x.clamp(237., 403.);
    ui.disc(x, 28.5, 18., INK);
    ui.arc(x, 28.5, 16., 1.6, PI * 0.53, PI * 1.47, MINT);
    ui.arc(x, 28.5, 16., 1.6, -PI * 0.47, PI * 0.47, PINK);
    ui.text(x, 19., 17., "VS", WHITE);
}

pub(super) fn hud(ui: &Ui, g: &Game, f: &Frame, run: &Run) {
    scoreboard(ui, g, f, run);
    let mut clearance = [f32::INFINITY; 4];
    for (n, p) in pending(g, f) {
        let i = n.lane as usize;
        let pad = receptor(i, g.presses[i], f.t);
        clearance[i] = clearance[i].min(pad.y - p.y);
        key(ui, p.x, p.y, i, 23. * p.scale.sqrt(), INK);
    }
    for (i, &c) in NOTE.iter().enumerate() {
        if clearance[i] < 21. {
            continue;
        }
        // Slide the stationary label toward the bottom bevel as the next
        // note overlaps the top. Only hide it once the note covers its place.
        let overlap = 1. - ease((clearance[i] - 21.) / 10.);
        let p = receptor(i, g.presses[i], f.t);
        let light = g.presses[i].power(f.t);
        key(
            ui,
            p.x,
            p.y + 4. * overlap,
            i,
            24. + light * 2. - 5. * overlap,
            if light > 0.663 {
                INK
            } else {
                mix(c, WHITE, 0.48)
            },
        );
    }
    let first = f.song.notes.first().map_or(0., |n| n.t);
    let final_pose = g.finale(f);
    if first - f.t > LEAD + 0.05 || final_pose > 0.23 {
        let (title, c) = if final_pose > 0. {
            if g.won(run) {
                (if f.zh { "胜利!" } else { "VICTORY!" }, GOLD)
            } else {
                (if f.zh { "再来一次" } else { "TRY AGAIN" }, PINK)
            }
        } else {
            (
                if f.zh {
                    "踩拍按键"
                } else {
                    "TAP ON THE BEAT"
                },
                WHITE,
            )
        };
        let size = 23. + 5. * final_pose;
        let w = ui.width(size, title) + 34.;
        ui.panel(320. - w * 0.5, 270., w, size + 14., 12., INK, 238);
        ui.text(320., 276., size, title, c);
    }
}
