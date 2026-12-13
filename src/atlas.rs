//! A circular three-body view of the current system. The middle body always
//! owns focus, including while the previous selection eases out of the way.
use crate::{
    app::{App, Screen},
    game::{Frame, TRACKS},
    hud::clock,
    library::catalog,
    stage::{mix, Batch},
    ui::*,
};
use glam::{vec2, vec3, Quat, Vec3};
use std::f32::consts::{PI, TAU};

const COLORS: [u32; 12] = [
    0x14d9ef, 0xff8d40, 0x7899fd, 0xa596ff, 0xff5b6d, 0x28ecc6, 0xffac52, 0x74caff, 0xc67aff,
    0xf75298, 0x40b7fc, 0x79f0ba,
];
fn tone(i: usize) -> u32 {
    COLORS[i % COLORS.len()]
}
fn noise(i: usize) -> f32 {
    let x = (i as u32 + 2026).wrapping_mul(2654435761);
    let x = (x ^ (x >> 13)).wrapping_mul(0x85ebca6b);
    (x ^ (x >> 16)) as f32 / (u32::MAX as f32)
}
fn ease(x: f32) -> f32 {
    let t = x.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn streak(b: &mut Batch, p: Vec3, s: f32, c: u32) {
    let x = Vec3::X * s;
    let y = Vec3::Y * s;
    for a in [-1., 1.] {
        b.tri(p + x * 0.135, p - x * 0.135, p + a * y, c);
        b.tri(p - y * 0.11, p + y * 0.11, p + x * a * 0.78, c);
    }
}
fn space(b: &mut Batch, t: f32, warp: f32, hue: u32) {
    b.camera(vec3(0., 0., 10.), Vec3::ZERO, 36.87);
    b.sky(0x040624, 0x180f36);
    for (x, y, s, c) in [
        (-4.7, 1.4, 10., 0x182d74),
        (1.2, 0.5, 8.5, 0x30236a),
        (5.7, -0.7, 8., 0x294d76),
        (-7., -1., 5., 0x413170),
    ] {
        b.glow(vec3(x, y, -5.), s, c, 0.73);
    }
    for i in 0..19 {
        let x = noise(i) * 18. - 9.;
        let y = 0.6 + (x * 0.42 + t * 0.018).sin() * 1.14 + noise(i + 352) * 1.8;
        let col = mix(0x6c41d9, hue, noise(i + 94) * 0.4);
        b.glow(vec3(x, y, -5.8), 0.96 + noise(i + 789) * 2.27, col, 0.15);
    }
    for i in 0..386 {
        let seed = noise(i + 888);
        let z = -8. + 4.6 * seed;
        let x = (noise(i + 124) * 28. + t * (0.009 + seed * 0.044)).rem_euclid(28.) - 14.;
        let y = noise(i + 982) * 13. - 6.5;
        let p = vec3(x, y, z);
        let k = 0.008 + 0.019 * seed;
        let flare = (t * 1.8 + i as f32).sin() * 0.19 + 0.77;
        let color = mix(
            0x444888,
            if i % 5 == 0 { 0xa4edff } else { 0xfff7f3 },
            flare * seed,
        );
        let dx = Vec3::X * k;
        b.tri(p - dx, p + dx, p + Vec3::Y * k * 1.6, color);
        if i % 19 == 0 {
            streak(b, p, k * 4., 0xfffcde);
            b.glow(p, 0.19, 0x8ff8ff, 0.56);
        }
        if warp > 0.01 {
            b.tri(p - dx, p + dx, p + vec3(x, y, 0.) * warp * 0.43, 0xcfefff);
        }
    }
    for i in 0..4 {
        let progress = (t * 0.085 + noise(9024 + i)).fract();
        let p = vec3(
            12. - 25. * progress,
            5.5 - 4.3 * progress - noise(i + 11) * 3.5,
            -4.,
        );
        b.tri(
            p + Vec3::Y * 0.011,
            p - Vec3::Y * 0.011,
            p + vec3(0.74, 0.137, 0.),
            0x7993bd,
        );
        b.glow(p, 0.18, 0xe0ffff, 0.77);
    }
}
fn world(b: &mut Batch, id: usize, p: Vec3, r: f32, t: f32, active: bool) {
    let c = tone(id);
    b.globe(p, r, c, id, t, active);
    b.glow(p, r * 1.75, c, 0.8);
    b.glow(p, r * 2.17, mix(c, 0x4536d4, 0.46), 0.54);
    let theta = if id == 0 {
        -0.31
    } else {
        0.52 * (0.67 * id as f32 + 1.43).sin()
    };
    let axis = Quat::from_rotation_z(theta) * Quat::from_rotation_x(0.31 + 0.15 * noise(id));
    let normal = axis * Vec3::Y;
    let band = mix(c, 0xfff5cc, 0.65);
    if id % 3 != 2 {
        for (radius, width, col) in [
            (1.21, 0.022, c),
            (1.28, 0.079, mix(c, 0xd5d9ff, 0.45)),
            (1.345, 0.027, band),
            (1.393, 0.014, c),
            (1.46, 0.014, band),
        ] {
            b.ring(p, normal, r * radius, r * width, col);
        }
    } else {
        b.ring(p, normal, 1.33 * r, 0.016 * r, band);
        for i in 0..20 {
            let a = i as f32 * TAU / 20. + 0.32 * t;
            let v = p + axis * vec3(a.sin(), 0., a.cos()) * (r * 1.38);
            b.dot(v, r * 0.04, band);
        }
    }
    if active {
        for i in 0..3 {
            let a = t * (0.42 + 0.19 * i as f32) + TAU * noise(230 + i + id);
            let k = r * (1.64 + i as f32 * 0.07);
            let u = p + axis * vec3(k * a.cos(), 0.08 * r, k * a.sin());
            if i == 0 {
                b.globe(u, r * 0.123, mix(c, 0xf9bc84, 0.70), id + 2, t, false);
                b.glow(u, 0.30 * r, c, 0.38);
            } else {
                b.dot(u, 0.033 * r, 0xffe7a1);
                b.glow(u, 0.18 * r, 0xffb23f, 0.76);
            }
        }
        // Polar beacons and tiny satellites make the terminator feel inhabited.
        let a = t * 0.34;
        let at = p + vec3(a.sin() * 1.2, 0.95 + 0.1 * a.cos(), 0.18) * r;
        let q = Quat::from_rotation_z(0.32 * a.cos()) * Quat::from_rotation_y(t * 0.65);
        b.cube(at, Vec3::splat(0.098 * r), q, 0xffcc46);
        for side in [-1., 1.] {
            b.cube(
                at + q * Vec3::X * 0.137 * r * side,
                vec3(0.143, 0.075, 0.019) * r,
                q,
                0x4e96df,
            );
        }
        b.glow(at + Vec3::Z * 0.063 * r, 0.19 * r, 0xffbb6f, 0.85);
    }
}
fn orbital_paths(b: &mut Batch, t: f32) {
    for j in 0..3 {
        let pos = |u: f32| {
            vec3(
                u,
                0.65 + (j as f32 - 1.) * 0.16 - 0.042 * u * u + 0.03 * (t + u).cos(),
                -0.6,
            )
        };
        for k in 0..100 {
            let a = k as f32 * 0.15 - 7.5;
            let v = Vec3::Y * if j == 1 { 0.009 } else { 0.004 };
            let (p, q) = (pos(a), pos(a + 0.15));
            b.quad(
                p - v,
                p + v,
                q + v,
                q - v,
                if j == 1 { 0x6075bb } else { 0x384479 },
            );
            if j == 1 && k % 5 == 0 {
                b.dot(p, 0.026, 0x7f9bcf);
            }
        }
    }
}
fn title(ui: &Ui, zh: bool) {
    // The mark uses three bars from a musical waveform and an orbit.
    let x = 32.;
    let y = 30.;
    ui.arc(x, y, 16., 2., -0.55, 4.85, 0x6ff4fb);
    ui.disc(x + 12., y - 11., 3.2, GOLD);
    for (j, h) in [8., 19., 13.].into_iter().enumerate() {
        ui.rect(x - 6.7 + j as f32 * 5., y - h * 0.5, 3.5, h, 2., MILK);
    }
    ui.print(
        56.,
        if zh { 16. } else { 17. },
        if zh { 26. } else { 23. },
        if zh {
            "科学音乐对战"
        } else {
            "STEM Music Battle"
        },
        MILK,
    );
}
fn chevron(ui: &Ui, x: f32, y: f32, dx: f32) {
    ui.line(x + dx, y - 9., x, y, 3., MILK);
    ui.line(x, y, x + dx, y + 9., 3., MILK);
}
pub fn map(app: &App, ui: &Ui, b: &mut Batch) {
    let lib = catalog();
    let group = &lib.systems[app.save.system];
    let idx = app.save.album;
    let at = group.position(idx);
    let entry = &lib.tracks[idx];
    let zh = app.save.zh;
    let t = app.time;
    let s = app.save.system;
    let color = mix(tone(idx), 0xf1fdff, 0.47);
    let warp = if app.screen == Screen::Warp {
        ease(app.age / 0.68)
    } else {
        0.
    };
    let audition = app.audio.auditioning();
    let elapsed = app.preview_time();
    let beat = elapsed * entry.bpm as f32 / 60.;
    let paused = app.audio.preview_paused();
    let pulse = if audition.is_some() && !paused {
        let current = app.map_beats.partition_point(|v| *v <= elapsed);
        let last = app
            .map_beats
            .get(current.saturating_sub(1))
            .copied()
            .unwrap_or(0.);
        (-10. * (elapsed - last).max(0.)).exp()
    } else {
        0.
    };
    space(b, t, warp, color);
    orbital_paths(b, t);
    let dim = group.tracks.len();
    let shift = app.drag;
    let n = 2;
    for j in -n..=n {
        let i = group.shift(idx, j as isize);
        let u = j as f32 + shift;
        if u.abs() > 1.94 {
            continue;
        }
        let prominence = 1. - ease(u.abs());
        let side = u.abs().min(2.);
        let pos = vec3(
            u * 3.07,
            0.44 - 0.255 * side * side - app.lift * 1.54,
            -0.75 * side + warp * 7.6 * prominence,
        );
        let radius = (0.53 + 0.56 * prominence + 0.033 * pulse * prominence)
            * (1. - app.lift.abs() * 0.27)
            * (1. - ease(side - 1.));
        world(b, i, pos, radius, t, prominence > 0.4);
    }
    b.flush(ui.w, ui.h);
    if warp > 0.01 {
        ui.tint(0xe4ffff, (255. * ease((warp - 0.24) / 0.74)) as u8);
    }
    if warp > 0.21 {
        return;
    }
    title(ui, zh);
    ui.panel(265., 17., 106., 25., 12., 0x13234d, 232);
    ui.text(
        318.,
        21.,
        16.,
        &format!(
            "{}  {}",
            lib.tracks.len(),
            if zh { "首歌曲" } else { "SONGS" }
        ),
        MINT,
    );
    ui.key(
        399.,
        20.,
        "Y",
        if zh { "设置" } else { "Settings" },
        0x91c8fc,
    );
    ui.key(509., 20., "SELECT", if zh { "EN" } else { "中文" }, MILK);
    ui.panel(142., 60., 356., 35., 16., 0x111a42, 202);
    ui.text(
        180.,
        69.,
        16.,
        &format!("{:02}/{:02}", s + 1, lib.systems.len()),
        0x91c4f4,
    );
    ui.fit_text(326., 65., 23., 220., group.name(zh), MILK);
    ui.text(467., 69., 16., group.language(), MINT);
    for sign in [-1, 1] {
        let id = group.shift(idx, sign);
        let x = 320. + sign as f32 * 208.;
        let txt = if s == 0 {
            TRACKS[id].name(zh)
        } else {
            &lib.tracks[id].title
        };
        ui.fit_text(x, 278., 17., 164., txt, 0xb5c7ec);
        chevron(ui, 320. + sign as f32 * 290., 223., -8. * sign as f32);
    }
    let selected = if s == 0 {
        TRACKS[idx].name(zh)
    } else {
        &entry.title
    };
    ui.panel(
        ui.left(),
        313.,
        ui.right() - ui.left(),
        ui.bottom() - 313.,
        0.,
        0x070c26,
        209,
    );
    ui.fit_text(320., 318., 32., 565., selected, MILK);
    let detail = if s == 0 {
        entry.title.clone()
    } else if zh {
        format!("节奏对战    {} 个音符", entry.count)
    } else {
        format!("Rhythm Battle    {} notes", entry.count)
    };
    let meta = format!(
        "{}     {}     {} BPM",
        detail,
        if audition.is_some() {
            format!("{} / {}", clock(elapsed), clock(entry.seconds))
        } else {
            clock(entry.seconds)
        },
        entry.bpm
    );
    ui.fit_text(320., 353., 17., 567., &meta, color);
    let best = if s == 0 {
        app.save.best[idx]
    } else {
        app.save.duel_best[idx]
    };
    let page = format!("{:02} / {:02}", at + 1, dim);
    ui.print(22., 380., 17., &page, 0xadbedc);
    ui.text(
        559.,
        380.,
        17.,
        &format!("{}  {:06}", if zh { "最佳" } else { "BEST" }, best),
        0xffda87,
    );
    if let Some((_, progress)) = audition {
        for j in 0..45 {
            let k = j as f32;
            let h = if paused {
                4.
            } else {
                4. + 12. * (k * 0.46 + beat * PI).cos().abs() + 4. * pulse
            };
            ui.rect(
                165. + k * 6.8,
                389. - h / 2.,
                4.,
                h,
                2.,
                if k / 45. <= progress { MINT } else { 0x445a95 },
            );
        }
    } else {
        let spacing = 13.0f32.min(314. / dim as f32);
        for k in 0..dim {
            let x = 320. + (k as f32 - (dim - 1) as f32 * 0.5) * spacing;
            ui.disc(
                x,
                388.,
                if at == k { 4.5 } else { 2.25 },
                if at == k { color } else { 0x465784 },
            );
        }
    }
    ui.line(20., 408., 620., 408., 1., 0x263362);
    ui.key(
        24.,
        418.,
        "L1 / R1",
        if zh { "切换星系" } else { "System" },
        0xa8caff,
    );
    ui.key(
        200.,
        418.,
        "X",
        match (audition.is_some(), zh) {
            (true, true) if paused => "继续",
            (true, false) if paused => "Resume",
            (true, true) => "暂停",
            (true, false) => "Pause",
            (false, true) => "试听",
            _ => "Listen",
        },
        MINT,
    );
    ui.key(340., 418., "A", if zh { "进入星球" } else { "Enter" }, GOLD);
    ui.key(
        459.,
        418.,
        "START",
        if zh { "灯火之旅" } else { "Story" },
        0xffa6b9,
    );
    let tip = if zh {
        "左右选星球    上下换星系    B 退出"
    } else {
        "Left / Right   Planet      Up / Down   System      B   Quit"
    };
    ui.fit_text(320., 451., 16., 565., tip, 0x9eaed3);
}
pub fn guide(app: &App, ui: &Ui, b: &mut Batch) {
    let i = app.save.album;
    let item = &catalog().tracks[i];
    let zh = app.save.zh;
    space(b, app.time, 0., tone(i));
    world(b, i, vec3(2.19, 0.43, 0.), 1.07, app.time, true);
    b.flush(ui.w, ui.h);
    ui.side_shade(0x060c28);
    ui.print(
        25.,
        29.,
        17.,
        if zh {
            "单人对战   /   电脑对手"
        } else {
            "SOLO DUEL   /   VS CPU"
        },
        MINT,
    );
    ui.fit_text(320., 65., 35., 590., &item.title, MILK);
    let keys = ["L1", "LEFT", "A", "R1"];
    for (j, col) in [0x31e9ff, 0xab92ff, 0xffce47, 0xff678b]
        .into_iter()
        .enumerate()
    {
        let x = 26. + j as f32 * 73.;
        ui.rect(x, 141., 64., 47., 11., col);
        ui.text(
            x + 32.,
            152.,
            23.,
            if zh && j == 1 { "左" } else { keys[j] },
            INK,
        );
    }
    let instructions = if zh {
        [
            "音符到达下方光圈时按对应键。",
            "两个音符同时落下就一起按。",
            "连击加分。赢过对手，拿下星球！",
        ]
    } else {
        [
            "Press as the notes reach the rings.",
            "Play pairs together on the beat.",
            "Chain hits to outscore your rival.",
        ]
    };
    for (j, text) in instructions.iter().enumerate() {
        ui.fit_text(182., 218. + 32. * j as f32, 21., 323., text, MILK);
    }
    ui.panel(37., 352., 566., 45., 15., 0x151e42, 228);
    ui.text(
        320.,
        361.,
        23.,
        &format!(
            "{} BPM      {}      {} {}",
            item.bpm,
            clock(item.seconds),
            item.count,
            if zh { "音符" } else { "NOTES" }
        ),
        GOLD,
    );
    ui.key(34., 430., "B", if zh { "星图" } else { "Map" }, MILK);
    ui.key(260., 430., "Y", if zh { "演示" } else { "Demo" }, MINT);
    ui.key(489., 430., "A", if zh { "开战" } else { "Battle" }, GOLD);
}
pub fn now_playing(ui: &Ui, f: &Frame, index: usize) {
    ui.panel(
        ui.left(),
        426.,
        ui.right() - ui.left(),
        ui.bottom() - 426.,
        0.,
        0x0b1130,
        234,
    );
    ui.fit_text(320., 434., 20., 570., &catalog().tracks[index].title, MILK);
    ui.rect(50., 464., 540., 4., 2., 0x3e4069);
    ui.rect(
        50.,
        464.,
        540. * (f.t / f.song.duration).clamp(0., 1.),
        4.,
        2.,
        GOLD,
    );
}
pub fn outcome(app: &App, ui: &Ui, b: &mut Batch) {
    let i = app.save.album;
    let song = &catalog().tracks[i];
    let zh = app.save.zh;
    let win = app.session.victory();
    let t = app.time;
    let c = if win { GOLD } else { CORAL };
    space(b, t, 0., tone(i));
    world(b, i, vec3(2., 0.26, 0.), 1.05, t, true);
    b.flush(ui.w, ui.h);
    let label = match (app.session.demo, win, zh) {
        (true, _, true) => "演示结束",
        (true, _, _) => "DEMO COMPLETE",
        (_, true, true) => "对战胜利",
        (_, true, _) => "VICTORY",
        (_, false, true) => "再试一次",
        _ => "REMATCH?",
    };
    ui.text(175., 59., 37., label, c);
    ui.fit_text(175., 109., 19., 305., &song.title, MILK);
    for (j, (key, v)) in [
        (if zh { "我方" } else { "YOU" }, app.session.run.score),
        (if zh { "对手" } else { "CPU" }, app.session.rival()),
        (
            if zh { "最佳连击" } else { "COMBO" },
            app.session.run.best_combo,
        ),
        (if zh { "最高分" } else { "BEST" }, app.save.duel_best[i]),
    ]
    .iter()
    .enumerate()
    {
        let y = 176. + j as f32 * 46.;
        ui.print(46., y, 20., key, 0xb7cbf6);
        ui.text(
            235.,
            y - 4.,
            28.,
            &v.to_string(),
            if j == 0 { c } else { MILK },
        );
    }
    ui.key(42., 430., "B", if zh { "星图" } else { "Map" }, MILK);
    ui.key(
        441.,
        430.,
        "A",
        if zh { "再战" } else { "Play again" },
        GOLD,
    );
}

// Cartridge art uses the same spheres and rings as interactive selection.
pub fn cover(b: &mut Batch, ui: &Ui, icon: bool) {
    space(b, 6.2, 0., 0x12e1ef);
    if icon {
        b.camera(Vec3::Z * 10., Vec3::ZERO, 30.);
        world(b, 0, Vec3::ZERO, 2.18, 6.2, true);
        b.flush(ui.w, ui.h);
        let x = 316.;
        let y = 239.;
        for (delta, r, col) in [(5., 21., INK), (0., 15., MILK)] {
            let a = vec2(x - 36., y + 38. + delta);
            let z = vec2(x + 40., y + 18. + delta);
            for p in [a, z] {
                ui.disc(p.x, p.y, r + 4., col);
                ui.line(p.x + 12., p.y, p.x + 12., p.y - 85., r, col);
            }
            ui.line(a.x + 8., a.y - 81., z.x + 17., z.y - 81., r + 3., col);
        }
        return;
    }
    world(b, 0, vec3(2.23, 0.15, 0.), 1.92, 6.2, true);
    world(b, 1, vec3(-0.77, 2.19, -1.32), 0.58, 1.2, false);
    world(b, 4, vec3(5.2, 2.14, -1.04), 0.53, 3., false);
    world(b, 2, vec3(-0.62, -2.62, -1.55), 0.51, 3.4, false);
    for i in 0..87 {
        let u = i as f32 / 86.;
        let a = u * 9.;
        let x = (u - 0.5) * 15.;
        let h = 0.085 + 0.58 * (a * 2.3).sin().abs() * (a * 3.5).sin().abs();
        let y = -2.21 + 0.34 * (a + u * 2.71).sin() + x * 0.094;
        let c = mix(0x1b7ed0, 0x38f6ef, noise(i + 79));
        b.cube(vec3(x, y, -1.), vec3(0.097, h, 0.054), Quat::IDENTITY, c);
    }
    b.flush(ui.w, ui.h);
    ui.side_shade(0x100d33);
    for (j, (label, color, size)) in [
        ("STEM", MINT, 84.),
        ("MUSIC", MILK, 94.),
        ("BATTLE", GOLD, 88.),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 84. + j as f32 * 80.;
        for (dx, dy, col) in [(6., 9., 0x060d2b), (2., 5., 0x252269), (0., 0., color)] {
            ui.print(-30. + dx, y + dy, size, label, col);
        }
    }
}
