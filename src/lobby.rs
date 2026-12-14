//! Turntable and album art share the live play models.
use crate::{
    arcade::mascot,
    game::Track,
    stage::{mix, Batch},
    ui::*,
};
use glam::{vec2, vec3, Quat, Vec3};
use std::f32::consts::{PI, TAU};

fn sparkle(b: &mut Batch, p: Vec3, r: f32, c: u32) {
    let x = Vec3::X * r;
    let y = Vec3::Y * r;
    for sign in [-1., 1.] {
        b.tri(p - x * 0.2, p + y * sign, p + x * 0.2, c);
        b.tri(p - y * 0.16, p + x * sign * 0.78, p + y * 0.16, c);
    }
}
fn disk(b: &mut Batch, p: Vec3, r: f32, c: u32) {
    b.ring(p, Vec3::Z, r * 0.5, r, c);
}
fn backdrop(b: &mut Batch, id: Track, t: f32, center: Vec3, col: u32) {
    let (a, z, field) = match id {
        Track::Matter => (0x16205b, 0x2055c6, 0x167ec9),
        Track::Spectrum => (0x070e33, 0x322373, 0x141b54),
        Track::Penguin => (0x10235f, 0x4d35a7, 0x6842c5),
    };
    b.sky(a, z);
    b.camera(vec3(0., 0., 10.), Vec3::ZERO, 36.87);
    let p = vec3(center.x * 1.48, center.y * 1.48, -4.8);
    let base = 3.09;
    for (rad, c) in [
        (1.18, mix(a, z, 0.45)),
        (1.09, mix(z, field, 0.45)),
        (1.0, field),
        (0.95, mix(field, col, 0.16)),
    ] {
        disk(b, p + vec3(0., 0., (1.3 - rad) * 0.05), rad * base, c);
    }
    for j in 0..48 {
        let u = j as f32;
        let phi = TAU * u / 48. + t * 0.055;
        let axis = vec3(phi.cos(), phi.sin(), 0.);
        let r =
            base * (0.84 + 0.058 * (t * 3. + u * 1.491).cos() + 0.042 * (t * 6. - u * 0.6).sin());
        let c = mix(col, 0xffffff, 0.2 + 0.2 * (t + u).sin());
        let k = p + Vec3::Z * 0.05;
        b.cube(
            k + axis * ((r + base) * 0.5),
            vec3(base - r, 0.079, 0.015),
            Quat::from_rotation_z(phi),
            c,
        );
    }
    b.ring(p + Vec3::Z * 0.08, Vec3::Z, base * 0.74, 0.022, col);
    b.ring(
        p + Vec3::Z * 0.09,
        Vec3::Z,
        base * 0.68,
        0.07,
        mix(field, col, 0.48),
    );
    let glow = if id == Track::Spectrum { 0.16 } else { 0.95 };
    b.glow(p + Vec3::Z * 0.12, base * 1.2, col, glow);
    for j in 0..106 {
        let k = j as f32;
        let x = 11.0 * (k * 53.6821).sin();
        let y = 5.8 * (k * 34.617).cos() + 0.055 * (t + k).cos();
        let h = vec3(x, y, -5.0 + (k % 5.) * 0.1);
        if x < 0.2 && y.abs() < 3.1 {
            continue;
        }
        // Keep background stars clear of the lone playable light.
        if id == Track::Spectrum && h.distance_squared(p) < (base * 0.74).powi(2) {
            continue;
        }
        let size = 0.018 + (k * 2.54 + t).sin().abs() * 0.029;
        if j % 7 == 0 {
            sparkle(b, h, size * 4.2, MILK);
        } else {
            b.dot(h, size, mix(col, MILK, k % 2.));
        }
    }
    for j in 0..9 {
        let a = t * 0.19 + j as f32 * 0.698;
        let pos = p + vec3(a.cos() * base * 1.18, a.sin() * base * 1.18, 0.3);
        if pos.x < 0.6 {
            continue;
        }
        if j % 2 == 0 {
            b.cube(
                pos,
                vec3(0.15, 0.27, 0.1),
                Quat::from_rotation_z(a * 3.7) * Quat::from_rotation_y(a),
                [0xffbd33, 0x54ffed, 0xfc5e98][j % 3],
            );
        } else {
            sparkle(b, pos, 0.16, MILK);
        }
    }
}
// The path ends at the point where the two bands of light meet the sun.
fn reunion(b: &mut Batch, ui: &Ui, t: f32) {
    let x = 1.94;
    let h = 1.39;
    let eye = vec3(0., 2.14, 10.);
    b.camera(eye, vec3(0., 1.55, 0.), 36.87);
    crate::film::landscape(b, t, 0.85, 0.70, -3.6);
    for j in 0..59 {
        let k = j as f32;
        let p = vec3(
            (k * 4.777).sin() * 16.2 + 4.,
            (k * 3.7 + t * 0.38).rem_euclid(13.) + 0.68,
            -1.9 - (k * 6.57).rem_euclid(26.),
        );
        crate::film::lantern(
            b,
            p,
            0.075 + 0.22 * (k * 3.4).cos().abs(),
            0.54 + 0.46 * k.cos(),
        );
    }
    for side in [-1., 1.] {
        let c = if side > 0. { GOLD } else { MINT };
        let mut v = vec3(x + side * 0.56, 0.096, 0.29);
        for j in 1..=48 {
            let u = j as f32 / 48.;
            let w = (0.050 + u * 0.045) * side;
            let z = 0.29 + u * 6.;
            let k = vec3(
                x + side * (0.56 + 0.68 * u) + 0.4 * (u * 3.6 + t * 1.7).sin() * u,
                0.098 + 0.012 * u,
                z,
            );
            b.quad(
                v - Vec3::X * w,
                v + Vec3::X * w,
                k + Vec3::X * w,
                k - Vec3::X * w,
                c,
            );
            if j % 4 == 0 {
                b.glow(k, 0.25, c, 0.58);
            }
            v = k;
        }
    }
    crate::matter::pair(b, vec3(x, h + 0.25, 0.), h, t);
    ui.draw_scene(b);
    ui.side_shade(0x0a0d32);
}
fn platform(b: &mut Batch, col: u32) {
    let floor = vec3(2.05, -1.06, 0.);
    b.cone(floor - Vec3::Y * 0.24, floor, 1.47, 1.64, 0x131947);
    b.cone(
        floor - Vec3::Y * 0.16,
        floor - Vec3::Y * 0.11,
        1.605,
        1.62,
        col,
    );
    b.ring(floor + Vec3::Y * 0.01, Vec3::Y, 1.41, 0.095, col);
    b.ring(floor + Vec3::Y * 0.012, Vec3::Y, 1.23, 0.025, MILK);
}
fn show_hero(ui: &Ui, b: &mut Batch, id: Track, t: f32, age: f32) {
    let center = vec3(2.02, 0.52, 0.);
    backdrop(b, id, t, center, id.color());
    platform(b, id.color());
    let arrival = (1. - age * 3.5).max(0.);
    let beat = (TAU * 2. * t).cos();
    let p = center + vec3(arrival * arrival * 2., 0.075 * beat - 0.028, 0.);
    let h = match id {
        Track::Matter => 1.46,
        Track::Penguin => 1.26,
        Track::Spectrum => 1.24,
    };
    mascot(b, id, p, h * (1. - 0.18 * arrival), t);
    ui.draw_scene(b);
}
fn matter_preview(ui: &Ui, b: &mut Batch, time: f32, zh: bool, preview: (usize, usize, f32)) {
    let (form, previous, u) = preview;
    let colors = crate::matter::COLORS;
    let tint = mix(colors[previous], colors[form], u);
    let center = vec3(2.05, 0.57, 0.);
    backdrop(b, Track::Matter, time, center, mix(0x172174, tint, 0.54));
    platform(b, tint);
    // The expanding ring and the silhouette share a single eased clock.
    if u < 1. {
        let ring = vec3(2.33, 0.65, -1.38);
        let r = 1.22 + (1. - (1. - u).powi(2)) * 1.15;
        b.ring(ring, Vec3::Z, r, 0.063 * (1. - u), tint);
        for i in 0..10 {
            let a = TAU * i as f32 / 10. + u * 0.39;
            let p = ring + vec3(a.cos(), a.sin(), 0.) * r;
            sparkle(b, p, 0.14 * (1. - u), MILK);
            b.glow(p, 0.34, tint, 0.6 * (1. - u));
        }
    }
    let sizes = [1.42, 1.44, 1.19, 1.34];
    let height = sizes[previous] + (sizes[form] - sizes[previous]) * u;
    let p = center + vec3(0., 0.043 * (time * 3.5).sin(), 0.);
    crate::matter::form_portrait(b, p, height, time, form, previous, u);
    ui.draw_scene(b);

    ui.print(
        24.,
        19.,
        18.,
        if zh { "玩法介绍" } else { "HOW TO PLAY" },
        MINT,
    );
    ui.print(23., 40., 39., Track::Matter.name(zh), MILK);
    ui.print(
        25.,
        87.,
        if zh { 22. } else { 19. },
        if zh {
            "按方向键变身"
        } else {
            "Try the D-pad to switch forms"
        },
        0xc4d8ff,
    );
    let labels = if zh {
        [
            ("左", "冰块", "撞碎"),
            ("下", "水滴", "滑行"),
            ("上", "蒸汽", "飞跃"),
            ("右", "电浆", "放电"),
        ]
    } else {
        [
            ("Left", "Ice", "Smash"),
            ("Down", "Water", "Slide"),
            ("Up", "Vapor", "Jump"),
            ("Right", "Plasma", "Zap"),
        ]
    };
    for (i, (key, name, action)) in labels.into_iter().enumerate() {
        let y = 121. + i as f32 * 54.;
        let color = colors[i];
        let active = form == i;
        let ink = if active { INK } else { MILK };
        let accent = if active { INK } else { color };
        let fill = if active {
            mix(color, MILK, 0.28 * (1. - u))
        } else {
            0x122059
        };
        ui.panel(23., y, 284., 45., 12., fill, if active { 255 } else { 183 });
        let x = 47.;
        let cy = y + 22.5;
        ui.rect(x - 15., cy - 15., 30., 30., 8., accent);
        let dir = [vec2(-1., 0.), vec2(0., 1.), vec2(0., -1.), vec2(1., 0.)][i];
        let from = vec2(x, cy) - dir * 8.;
        let end = vec2(x, cy) + dir * 9.;
        let across = dir.perp() * 8.;
        let arrow = if active { color } else { INK };
        ui.line(from.x, from.y, x, cy, 4., arrow);
        ui.tri(end, vec2(x, cy) + across, vec2(x, cy) - across, arrow);
        let label_size = if zh { 22. } else { 19. };
        ui.print(70., cy - label_size * 0.54, label_size, key, ink);
        ui.print(130., y + 10., if zh { 24. } else { 22. }, name, accent);
        ui.disc(215., cy, 10.5, accent);
        ui.text(215., y + 13., 17., "A", if active { color } else { INK });
        ui.print(232., cy - label_size * 0.54, label_size, action, ink);
    }
}

fn photon_preview(ui: &Ui, b: &mut Batch, t: f32, zh: bool, turn: f32) {
    let center = vec3(2.06, 0.53, 0.);
    let tint = mix(
        Track::Spectrum.color(),
        if turn < 0. { 0x4de8ff } else { 0xffc142 },
        turn.abs(),
    );
    backdrop(b, Track::Spectrum, t, center, tint);
    platform(b, tint);
    crate::spectrum::preview(b, center, 1.23, t, turn);
    ui.draw_scene(b);
    ui.print(
        24.,
        19.,
        18.,
        if zh { "玩法介绍" } else { "HOW TO PLAY" },
        MINT,
    );
    ui.print(23., 40., 39., Track::Spectrum.name(zh), MILK);
    ui.print(
        25.,
        87.,
        if zh { 22. } else { 19. },
        if zh {
            "按左或右移动光点"
        } else {
            "Move the light left or right"
        },
        0xc4d8ff,
    );
    for (j, label) in (if zh {
        ["左转", "右转"]
    } else {
        ["LEFT", "RIGHT"]
    })
    .iter()
    .enumerate()
    {
        let dir = if j == 0 { -1. } else { 1. };
        let x = 24. + j as f32 * 146.;
        let power = (dir * turn).max(0.);
        let color = mix(0x1b2050, tint, power);
        let ink = if power > 0.5 { INK } else { MILK };
        ui.rect(x, 134., 136., 54., 12., color);
        let mid = x + 30.;
        ui.line(mid - dir * 8., 161., mid + dir * 8., 161., 3., ink);
        for side in [-1., 1.] {
            ui.line(mid, 161. + side * 8., mid + dir * 8., 161., 3., ink);
        }
        ui.text(x + 84., 148., 22., label, ink);
    }
    let tips = if zh {
        [
            "轻点换轨，长按连续转向",
            "接住星星，跟上节拍",
            "从红色闸门的缺口穿过",
        ]
    } else {
        [
            "Tap to shift, hold to carve",
            "Follow the stars on the beat",
            "Aim for the gap in each gate",
        ]
    };
    for (j, text) in tips.iter().enumerate() {
        let y = 214. + 40. * j as f32;
        ui.disc(37., y + 11., 4., [0x58ddff, GOLD, CORAL][j]);
        ui.print(53., y, if zh { 21. } else { 19. }, text, MILK);
    }
}

fn rhythm_preview(app: &crate::app::App, ui: &Ui, b: &mut Batch, dance: bool) {
    let zh = app.save.zh;
    let lights = app.practice.lights(app.age);
    let lane = (0..4)
        .max_by(|&i, &j| lights[i].total_cmp(&lights[j]))
        .unwrap();
    let power = lights[lane];
    let palette = if dance {
        [0x40dcff, 0xff76ba, 0xffca46, 0x6dfa9e]
    } else {
        [0x31e9ff, 0xab92ff, 0xffce47, 0xff678b]
    };
    let id = if dance { Track::Penguin } else { Track::Matter };
    let tint = mix(id.color(), palette[lane], power);
    let center = vec3(2.08, 0.52, 0.);
    backdrop(b, id, app.time, center, tint);
    platform(b, tint);
    if dance {
        crate::penguin::preview(b, center, 1.28, app.time, lane, power);
    } else {
        crate::battle::preview(b, center, 1.40, app.time, lane, power);
    }
    ui.draw_scene(b);
    let playing = app.practice.active;
    let label = match (playing, zh) {
        (true, true) => "自由练习  /  不计分",
        (true, false) => "PRACTICE  /  NO SCORE",
        (false, true) if !dance => "单人对战  /  电脑对手",
        (false, false) if !dance => "SOLO DUEL  /  VS CPU",
        (false, true) => "玩法介绍",
        _ => "HOW TO PLAY",
    };
    ui.print(24., 18., 17., label, if playing { GOLD } else { MINT });
    ui.print(
        23.,
        40.,
        38.,
        crate::library::mode_name(app.save.planet, zh),
        MILK,
    );
    let action = match (playing, zh) {
        (true, true) => "跟着音乐试一试",
        (true, false) => "Play along with the song",
        (false, true) => "按 X 跟着这首歌练习",
        _ => "Press X to play along",
    };
    ui.print(25., 88., if zh { 21. } else { 19. }, action, 0xc4d8ff);
    let tags = match (dance, zh) {
        (true, true) => ["左脚", "展翅", "拍手", "右脚"],
        (true, false) => ["Step L", "Flap", "Clap", "Step R"],
        (false, true) => ["第一轨", "第二轨", "第三轨", "第四轨"],
        _ => ["Lane 1", "Lane 2", "Lane 3", "Lane 4"],
    };
    for (i, &key) in ["L1", if zh { "左" } else { "LEFT" }, "A", "R1"]
        .iter()
        .enumerate()
    {
        let x = 24. + i as f32 * 73.;
        let power = lights[i];
        let y = 132. + power * 6.;
        let color = palette[i];
        ui.rect(x, 139., 65., 46., 11., 0x080e30);
        ui.rect(x, y, 65., 46., 11., mix(color, MILK, 0.55 * power));
        ui.text(x + 32.5, y + 10., 22., key, INK);
        ui.text(
            x + 32.5,
            191.,
            16.,
            tags[i],
            if power > 0.1 { color } else { MILK },
        );
        ui.rect(x + 4., 214., 57., 4., 2., 0x29316a);
        ui.rect(x + 4., 214., 57. * power, 4., 2., color);
    }
    let notes = match (dance, zh) {
        (true, true) => ["音符落到光圈时踩拍", "双音符要同时按", "连击召集舞伴"],
        (true, false) => [
            "Hit the rings on the beat",
            "Play pairs together",
            "Keep the beat to grow your crew",
        ],
        (_, true) => [
            "音符到白线时按对应键",
            "双音符要同时按",
            "连击加分，赢过电脑对手",
        ],
        _ => [
            "Tap when notes reach the line",
            "Play pairs together",
            "Chain hits to beat your rival",
        ],
    };
    for (j, text) in notes.iter().enumerate() {
        let y = 239. + 32. * j as f32;
        ui.disc(35., y + 10., 3.6, palette[j]);
        ui.print(49., y, if zh { 20. } else { 18. }, text, MILK);
    }
}

pub fn guide(app: &crate::app::App, ui: &Ui, b: &mut Batch) {
    let zh = app.save.zh;
    let mode = app.save.planet;
    let item = &crate::library::catalog().tracks[app.save.album];
    let c = if mode == 0 { MINT } else { app.id().color() };
    match mode {
        1 => matter_preview(ui, b, app.time, zh, app.matter_preview()),
        2 => photon_preview(ui, b, app.time, zh, app.practice.bank),
        _ => rhythm_preview(app, ui, b, mode == 3),
    }
    ui.panel(22., 352., 596., 61., 14., INK, 211);
    let tip = match (mode, zh) {
        (1, true) => "第一关用水滴。听节拍，等光圈合拢再按 A。",
        (1, false) => "Start as water. Wait for the ring, then press A to slide.",
        (2, true) => "左右移动光点，碰到星星就能收集，无需按 A。",
        (2, false) => "Move the light into the stars. No need to press A.",
        (3, true) if app.save.album == 2 => "听到 Freeze 停住，等节拍回来再继续。",
        (3, false) if app.save.album == 2 => "Hold still on Freeze, then come back on the beat.",
        (3, true) => "跟着节拍，持续命中让舞队壮大。",
        (3, false) => "Follow the beat to fill the stage with friends.",
        (_, true) => "踩准节拍，赢过对手，拿下星球！",
        _ => "Play on the beat and outscore the computer.",
    };
    ui.fit_text(320., 357., 20., 550., &item.title, c);
    let line = if app.practice.active {
        if zh {
            "按 Start 从头挑战，练习不会改写成绩。"
        } else {
            "Start begins a scored run from the top."
        }
    } else {
        tip
    };
    if mode == 0 && !app.practice.active {
        ui.fit_text(
            320.,
            383.,
            19.,
            550.,
            &format!(
                "{} BPM       {}       {} {}",
                item.bpm,
                crate::hud::clock(item.seconds),
                item.count,
                if zh { "音符" } else { "NOTES" }
            ),
            MILK,
        );
    } else {
        ui.fit_text(320., 383., 19., 550., line, MILK);
    }
    let pads = matches!(mode, 0 | 3);
    ui.key(32., 436., "B", if zh { "返回" } else { "Back" }, MILK);
    if pads {
        let label = match (app.practice.active, zh) {
            (false, true) => "练习",
            (true, true) => "结束练习",
            (false, false) => "Practice",
            _ => "End practice",
        };
        ui.key(151., 436., "X", label, 0xa9d8ff);
    }
    ui.key(
        if pads { 333. } else { 261. },
        436.,
        "Y",
        if zh { "演示" } else { "Demo" },
        MINT,
    );
    ui.key(
        468.,
        436.,
        if app.practice.active { "START" } else { "A" },
        if zh { "挑战" } else { "Play" },
        GOLD,
    );
}
pub fn dialog(ui: &Ui, title: &str, options: &[&str], selected: usize, c: u32) {
    ui.tint(0x080821, 164);
    let y = 209. - options.len() as f32 * 23.;
    let h = options.len() as f32 * 48. + 102.;
    ui.rect(145., y - 21., 350., h, 25., 0x050c2a);
    ui.rect(145., y - 26., 350., h, 25., 0x161c48);
    ui.text(320., y - 6., 31., title, MILK);
    for (i, text) in options.iter().enumerate() {
        let on = i == selected;
        let yy = y + 45. + 48. * i as f32;
        ui.rect(170., yy, 300., 40., 12., if on { c } else { 0x293261 });
        if on {
            ui.tri(
                vec2(184., yy + 13.),
                vec2(194., yy + 20.),
                vec2(184., yy + 27.),
                INK,
            );
        }
        ui.fit_text(320., yy + 8., 22., 239., text, if on { INK } else { MILK });
    }
}
#[allow(clippy::too_many_arguments)]
pub fn results(
    ui: &Ui,
    b: &mut Batch,
    id: Track,
    t: f32,
    zh: bool,
    run: &crate::game::Run,
    best: u32,
    demo: bool,
) {
    show_hero(ui, b, id, t, 1.);
    let clear = run.energy > 0.;
    let c = if clear { GOLD } else { CORAL };
    let label = match (demo, zh, clear) {
        (true, true, _) => "演示结束",
        (true, _, _) => "DEMO COMPLETE",
        (_, true, true) => "挑战成功",
        (_, true, _) => "再接再厉",
        (_, _, true) => "STAGE CLEAR",
        _ => "TRY AGAIN",
    };
    ui.text(174., 38., 31., label, c);
    ui.disc(174., 141., 60., INK);
    ui.arc(174., 141., 55., 4., -PI / 2., TAU - PI / 2., c);
    ui.text(174., 94., 90., run.rank(), c);
    ui.text(174., 212., 39., &format!("{:07}", run.score), MILK);
    let rows = if zh {
        ["完美", "命中", "错过", "最高连击"]
    } else {
        ["PERFECT", "GOOD", "MISS", "BEST COMBO"]
    };
    for (j, n) in [run.perfect, run.good, run.misses, run.best_combo]
        .iter()
        .enumerate()
    {
        let y = 268. + j as f32 * 23.;
        ui.print(64., y, 18., rows[j], id.color());
        let v = n.to_string();
        ui.print(284. - ui.width(19., &v), y, 19., &v, MILK);
    }
    ui.text(
        174.,
        379.,
        20.,
        &format!("{}   {:07}", if zh { "最高分" } else { "BEST" }, best),
        GOLD,
    );
    ui.key(37., 436., "B", if zh { "选曲" } else { "Tracks" }, MILK);
    ui.key(
        484.,
        436.,
        "A",
        if zh { "再玩一次" } else { "Play again" },
        GOLD,
    );
}

pub fn story_end(ui: &Ui, b: &mut Batch, t: f32, zh: bool, points: u32, best: u32) {
    reunion(b, ui, t);
    ui.text(
        164.,
        85.,
        23.,
        if zh { "灯火之旅" } else { "LANTERNS" },
        GOLD,
    );
    ui.fit_text(
        164.,
        130.,
        44.,
        282.,
        if zh {
            "我们到家了"
        } else {
            "HOME AT LAST"
        },
        MILK,
    );
    ui.text(
        164.,
        209.,
        20.,
        if zh { "三首歌总分" } else { "TOTAL SCORE" },
        MINT,
    );
    ui.text(164., 235., 42., &format!("{points:07}"), MILK);
    ui.text(
        164.,
        296.,
        20.,
        &format!("{}   {best:07}", if zh { "最高分" } else { "BEST" }),
        GOLD,
    );
    ui.key(39., 434., "B", if zh { "选曲" } else { "Tracks" }, MILK);
    ui.key(
        472.,
        434.,
        "A",
        if zh { "再出发" } else { "Play again" },
        GOLD,
    );
}
