//! A circular three-body view of the current system. The middle body always
//! owns focus, including while the previous selection eases out of the way.
use crate::{
    app::{App, Screen},
    game::Frame,
    hud::clock,
    library::{self, catalog},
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
fn tint(mode: usize) -> u32 {
    [0x52e6f6, 0x72f8bc, 0xffac65, 0x9ebfff][mode]
}
fn motif(mode: usize) -> usize {
    [3, 0, 1, 2][mode]
}
fn name(mode: usize, zh: bool) -> &'static str {
    library::mode_name(mode, zh)
}
fn star(ui: &Ui, x: f32, y: f32, r: f32, c: u32) {
    let p = |j: i32| {
        let a = (j as f32 * 0.1 - 0.25) * TAU;
        let len = r * if j % 2 == 0 { 1. } else { 0.48 };
        vec2(x + len * a.cos(), y + len * a.sin())
    };
    for j in 0..10 {
        ui.tri(vec2(x, y), p(j), p(j + 1), c);
    }
}
fn stars(ui: &Ui, n: usize, x: f32, y: f32, r: f32, s: f32) {
    for j in 0..5 {
        star(
            ui,
            x + j as f32 * s,
            y,
            r,
            if j < n { 0xffd556 } else { 0x47557a },
        );
    }
}
fn player(app: &App, ui: &Ui, y: f32) {
    let entry = &catalog().tracks[app.save.album];
    let preview = app.audio.auditioning();
    let progress = preview.map_or(0., |(_, p)| p.clamp(0., 1.));
    let playing = preview.is_some() && !app.audio.preview_paused();
    let elapsed = app.preview_time();
    let beat = elapsed * entry.bpm as f32 / 60.;
    let home = app.screen != Screen::Songs;
    let x = if home { 320. } else { 170. };
    let n = if home { 39 } else { 29 };
    let start = x - (n - 1) as f32 * 3.2;
    if preview.is_some() {
        for j in 0..n {
            let k = j as f32;
            let h = if playing {
                3. + 11. * (k * 0.55 + beat * PI).cos().abs()
            } else {
                3.
            };
            ui.rect(
                start + k * 6.4,
                y - h / 2.,
                3.8,
                h,
                1.8,
                if k / (n - 1) as f32 <= progress {
                    MINT
                } else {
                    0x465c8f
                },
            );
        }
        ui.text(start - 37., y - 8., 16., &clock(elapsed), MINT);
        ui.text(
            x + (x - start) + 37.,
            y - 8.,
            16.,
            &clock(entry.seconds),
            0xc2cdec,
        );
    } else if home {
        for i in 0..4 {
            let nx = x - 30. + i as f32 * 20.;
            if app.save.planet == i {
                ui.rect(nx - 7., y - 3., 14., 6., 3., MINT);
            } else {
                ui.disc(nx, y, 3., 0x53679b);
            }
        }
    } else {
        ui.text(
            x,
            y - 9.,
            17.,
            if app.save.zh {
                "按 X 播放歌曲"
            } else {
                "Press X to listen"
            },
            0xa3badb,
        );
    }
}
fn play_label(app: &App) -> &'static str {
    match (
        app.audio.auditioning().is_some(),
        app.audio.preview_paused(),
        app.save.zh,
    ) {
        (true, true, true) => "继续",
        (true, true, _) => "Resume",
        (true, false, true) => "暂停",
        (true, false, _) => "Pause",
        (false, _, true) => "播放",
        _ => "Listen",
    }
}
pub fn map(app: &App, ui: &Ui, b: &mut Batch) {
    let mode = app.save.planet;
    let idx = app.save.album;
    let zh = app.save.zh;
    let t = app.time;
    let color = tint(mode);
    let warp = if app.screen == Screen::Warp {
        ease(app.age / 0.66)
    } else {
        0.
    };
    let elapsed = app.preview_time();
    let current = app.map_beats.partition_point(|v| *v <= elapsed);
    let last = app
        .map_beats
        .get(current.saturating_sub(1))
        .copied()
        .unwrap_or(0.);
    let pulse = if app.audio.auditioning().is_some() && !app.audio.preview_paused() {
        (-10. * (elapsed - last).max(0.)).exp()
    } else {
        0.
    };
    space(b, t, warp, color);
    orbital_paths(b, t);
    for j in -2i32..=2 {
        let id = (mode as i32 + j).rem_euclid(4) as usize;
        let u = j as f32 + app.drag;
        if u.abs() > 1.94 {
            continue;
        }
        let p = 1. - ease(u.abs());
        let a = u.abs().min(2.);
        let pos = vec3(u * 3.07, 0.44 - 0.255 * a * a, -0.75 * a + warp * 7.6 * p);
        let r = (0.53 + 0.56 * p + 0.03 * p * pulse) * (1. - ease(a - 1.));
        world(b, motif(id), pos, r, t, p > 0.4);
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
        if zh { "147 首歌曲" } else { "147 SONGS" },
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
    ui.panel(31., 59., 578., 35., 17., 0x090f32, 221);
    for j in 0..4 {
        let x = 107. + 142. * j as f32;
        if j == mode {
            ui.rect(x - 70., 61., 140., 31., 15., color);
        }
        ui.fit_text(
            x,
            66.,
            19.,
            130.,
            name(j, zh),
            if j == mode { INK } else { 0xb6c8ef },
        );
    }
    for side in [-1i32, 1] {
        let x = 320. + side as f32 * 208.;
        let i = (mode as i32 + side).rem_euclid(4) as usize;
        ui.fit_text(x, 276., 18., 164., name(i, zh), 0xbcd3f9);
        chevron(ui, 320. + side as f32 * 290., 223., -8. * side as f32);
    }
    ui.panel(
        ui.left(),
        309.,
        ui.right() - ui.left(),
        ui.bottom() - 309.,
        0.,
        0x070c26,
        218,
    );
    ui.text(320., 314., 33., name(mode, zh), MILK);
    let verb = if zh {
        [
            "四键对战，击拍赢过电脑对手",
            "变换形态，穿过空中实验室",
            "沿轨道滑行，穿过光谱闸门",
            "展翅、踏步、拍手，组建企鹅舞队",
        ][mode]
    } else {
        [
            "Hit four lanes to outscore your rival",
            "Switch forms and dash through a sky lab",
            "Steer through light and slip past gates",
            "Step, flap and clap with your crew",
        ][mode]
    };
    if app.audio.auditioning().is_some() {
        ui.fit_text(320., 349., 20., 565., &catalog().tracks[idx].title, color);
    } else {
        ui.fit_text(320., 349., 19., 565., verb, color);
    }
    player(app, ui, 386.);
    ui.line(20., 406., 620., 406., 1., 0x263362);
    ui.key(25., 418., "B", if zh { "退出" } else { "Quit" }, 0xb9cae9);
    ui.key(152., 418., "X", play_label(app), MINT);
    ui.key(
        287.,
        418.,
        "A",
        if zh { "进入选歌" } else { "Pick a song" },
        GOLD,
    );
    ui.key(
        460.,
        418.,
        "START",
        if zh { "灯火之旅" } else { "Lanterns" },
        0xffa6b9,
    );
    ui.text(
        320.,
        451.,
        16.,
        if zh {
            "左右切换玩法星球    每颗星球都能玩 147 首歌"
        } else {
            "Left / Right   Choose a planet      All 147 songs on every world"
        },
        0xb6c7e8,
    );
}
pub fn songs(app: &App, ui: &Ui, b: &mut Batch) {
    let mode = app.save.planet;
    let s = app.save.system;
    let idx = app.save.album;
    let lib = catalog();
    let group = &lib.systems[s];
    let list = library::playlist(mode, s, app.sorted);
    let pos = list.iter().position(|&n| n == idx).unwrap_or(0);
    let c = tint(mode);
    let zh = app.save.zh;
    space(b, app.time, 0., c);
    world(b, motif(mode), vec3(-3.75, 2.89, 0.), 0.30, app.time, true);
    world(b, motif(mode), vec3(6.02, -3.95, -3.), 2.7, app.time, false);
    b.flush(ui.w, ui.h);
    ui.print(86., 18., 25., name(mode, zh), c);
    ui.print(
        86.,
        45.,
        15.,
        if zh { "选择歌曲" } else { "SONG SELECT" },
        0xc6d3ef,
    );
    ui.key(
        351.,
        23.,
        "Y",
        if app.sorted {
            if zh {
                "按专辑"
            } else {
                "By album"
            }
        } else if zh {
            "按难度"
        } else {
            "By difficulty"
        },
        MINT,
    );
    ui.text(
        555.,
        24.,
        18.,
        &format!("{:02} / {:02}", pos + 1, list.len()),
        MILK,
    );
    ui.panel(22., 74., 596., 39., 15., 0x151d4b, 225);
    ui.text(68., 85., 16., "L1", 0xc3ccee);
    ui.text(573., 85., 16., "R1", 0xc3ccee);
    chevron(ui, 38., 93., 7.);
    chevron(ui, 602., 93., -7.);
    let head = if app.sorted {
        if zh {
            "全部歌曲    从易到难".into()
        } else {
            "All songs    Easy to hard".into()
        }
    } else {
        format!(
            "{:02} / 15     {}    ·    {}",
            s,
            group.name(zh),
            group.language()
        )
    };
    ui.fit_text(320., 82., 22., 432., &head, MILK);
    ui.print(38., 121., 15., if zh { "曲名" } else { "SONG" }, 0xb7c8e4);
    ui.text(423., 121., 15., "BPM", 0xb7c8e4);
    ui.text(483., 121., 15., if zh { "时长" } else { "TIME" }, 0xb7c8e4);
    ui.text(562., 121., 15., if zh { "难度" } else { "LEVEL" }, 0xb7c8e4);
    for distance in -2i32..=2 {
        let j = (pos as i32 + distance).rem_euclid(list.len() as i32) as usize;
        let id = list[j];
        let row = &lib.tracks[id];
        let mark = library::rating(mode, id);
        let y = 143. + distance as f32 * 45. + 90. + app.drag * 7.;
        let active = distance == 0;
        let ink = if active { MILK } else { 0xc4cfe9 };
        if active {
            ui.rect(19., y - 2., 602., 45., 11., c);
            ui.rect(21., y, 598., 41., 10., 0x203167);
            ui.rect(20., y + 8., 5., 24., 2., c);
        } else {
            ui.panel(23., y, 594., 40., 10., 0x0a1133, 221);
        }
        ui.text(
            46.,
            y + 11.,
            16.,
            &format!("{:02}", j + 1),
            if active { c } else { 0x829acb },
        );
        let featured = id == library::DEFAULT_PICKS[mode] && mode != 0;
        let max = if featured { 261. } else { 322. };
        let size = if active { 22. } else { 20. };
        let fs = size * (max / ui.width(size, &row.title).max(1.)).min(1.);
        ui.print(70., y + (40. - fs) * 0.50, fs, &row.title, ink);
        if featured {
            ui.rect(335., y + 10., 54., 20., 7., 0x584328);
            ui.text(
                362.,
                y + 12.,
                15.,
                if zh { "原曲" } else { "ORIGINAL" },
                GOLD,
            );
        }
        ui.text(423., y + 10., 18., &row.bpm.to_string(), ink);
        ui.text(483., y + 10., 18., &clock(row.seconds), ink);
        stars(ui, mark.stars, 533., y + 20., 6.8, 15.);
    }
    let mark = library::rating(mode, idx);
    let label = if zh {
        ["入门", "简单", "适中", "困难", "极限"]
    } else {
        ["Starter", "Easy", "Normal", "Hard", "Expert"]
    };
    let units = if zh {
        ["音符", "机关", "目标", "舞步"]
    } else {
        ["notes", "gates", "targets", "moves"]
    };
    let info = format!(
        "{}   ·   {} {}    ·    {}  {:06}",
        label[mark.stars - 1],
        mark.count,
        units[mode],
        if zh { "最佳" } else { "BEST" },
        app.save.record(mode, idx)
    );
    ui.panel(22., 371., 596., 36., 10., 0x090f33, 235);
    player(app, ui, 389.);
    ui.fit_text(462., 380., 16., 293., &info, 0xffdf91);
    ui.panel(
        ui.left(),
        412.,
        ui.right() - ui.left(),
        ui.bottom() - 412.,
        0.,
        0x070c27,
        219,
    );
    ui.key(26., 419., "B", if zh { "星图" } else { "Map" }, 0xc3d7fc);
    ui.key(149., 419., "X", play_label(app), MINT);
    ui.key(286., 419., "A", if zh { "玩法介绍" } else { "Guide" }, GOLD);
    ui.key(
        448.,
        419.,
        "START",
        if zh { "直接开始" } else { "Play now" },
        GOLD,
    );
    ui.fit_text(
        320.,
        453.,
        16.,
        600.,
        if zh {
            "上下选歌    左右换专辑    星级按当前玩法评定"
        } else {
            "Up / Down   Song     Left / Right   Album     Ratings are mode-specific"
        },
        0xcbddff,
    );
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
    ui.key(34., 430., "B", if zh { "选歌" } else { "Songs" }, MILK);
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
    ui.key(42., 430., "B", if zh { "选歌" } else { "Songs" }, MILK);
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
