//! Turntable and album art share the live play models.
use crate::{
    arcade::mascot,
    game::{Track, TRACKS},
    hud::clock,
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
fn backdrop(b: &mut Batch, id: Track, t: f32, center: Vec3, art: bool) {
    let col = id.color();
    let (a, z, field) = match id {
        Track::Matter => (0x16205b, 0x2055c6, 0x167ec9),
        Track::Spectrum => (0x231047, 0x72278d, 0xad3287),
        Track::Penguin => (0x10235f, 0x4d35a7, 0x6842c5),
    };
    b.sky(a, z);
    b.camera(vec3(0., 0., 10.), Vec3::ZERO, 36.87);
    let p = vec3(center.x * 1.48, center.y * 1.48, -4.8);
    let base = if art { 5.48 } else { 3.09 };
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
    b.glow(p + Vec3::Z * 0.12, base * 1.2, col, 0.95);
    for j in 0..106 {
        let k = j as f32;
        let x = 11.0 * (k * 53.6821).sin();
        let y = 5.8 * (k * 34.617).cos() + 0.055 * (t + k).cos();
        let h = vec3(x, y, -5.0 + (k % 5.) * 0.1);
        if !art && x < 0.2 && y.abs() < 3.1 {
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
        if !art && pos.x < 0.6 {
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
pub fn cover(b: &mut Batch, ui: &Ui, icon: bool) {
    if icon {
        backdrop(b, Track::Matter, 0.72, Vec3::ZERO, true);
        b.camera(vec3(0., 0., 10.), Vec3::ZERO, 28.);
        mascot(b, Track::Matter, vec3(0.17, -0.27, 0.), 2.63, 0.5);
        sparkle(b, vec3(-2.21, 1.66, 2.3), 0.31, MILK);
        sparkle(b, vec3(2.01, 1.87, 2.3), 0.22, GOLD);
        b.flush(ui.w, ui.h);
        return;
    }
    reunion(b, ui, 0.58, true);
    wordmark(ui, 93., 126., 1.45, false);
    ui.text(94., 315., 23., "L A N T E R N S", 0xffefbc);
}
// The path ends at the point where the two bands of light meet the sun.
fn reunion(b: &mut Batch, ui: &Ui, t: f32, art: bool) {
    let x = if art { 1.76 } else { 1.94 };
    let h = if art { 1.62 } else { 1.39 };
    let eye = vec3(0., if art { 1.29 } else { 2.14 }, 10.);
    b.camera(eye, vec3(0., if art { 1.80 } else { 1.55 }, 0.), 36.87);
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
    crate::matter::pair(b, vec3(x, h + if art { 0.02 } else { 0.25 }, 0.), h, t);
    b.flush(ui.w, ui.h);
    ui.side_shade(0x0a0d32);
}
fn wordmark(ui: &Ui, x: f32, y: f32, k: f32, zh: bool) {
    let lines = if zh {
        ["音乐", "宇宙"]
    } else {
        ["PULSE", "PARADE"]
    };
    let sizes = if zh { [75., 75.] } else { [74., 57.] };
    for i in 0..2 {
        let s = sizes[i] * k;
        let top = y + i as f32 * (if zh { 64. } else { 57. }) * k;
        let color = if i == 0 { MILK } else { GOLD };
        for (dx, dy, c) in [
            (4., 7., 0x0f1247),
            (1., 4., 0x0f1247),
            (0., 2., 0x3b2f84),
            (0., 0., color),
        ] {
            ui.text(x + dx * k, top + dy * k, s, lines[i], c);
        }
    }
}
fn show_hero(ui: &Ui, b: &mut Batch, id: Track, t: f32, age: f32) {
    let center = vec3(2.02, 0.52, 0.);
    backdrop(b, id, t, center, false);
    let arrival = (1. - age * 3.5).max(0.);
    let floor = vec3(2.05, -1.06, 0.);
    b.cone(floor - Vec3::Y * 0.24, floor, 1.47, 1.64, 0x131947);
    b.cone(
        floor - Vec3::Y * 0.16,
        floor - Vec3::Y * 0.11,
        1.605,
        1.62,
        id.color(),
    );
    b.ring(floor + Vec3::Y * 0.01, Vec3::Y, 1.41, 0.095, id.color());
    b.ring(floor + Vec3::Y * 0.012, Vec3::Y, 1.23, 0.025, MILK);
    let beat = (TAU * 2. * t).cos();
    let p = center + vec3(arrival * arrival * 2., 0.075 * beat - 0.028, 0.);
    let h = match id {
        Track::Matter => 1.46,
        Track::Penguin => 1.26,
        Track::Spectrum => 1.24,
    };
    mascot(b, id, p, h * (1. - 0.18 * arrival), t);
    b.flush(ui.w, ui.h);
}
#[allow(clippy::too_many_arguments)]
pub fn home(
    ui: &Ui,
    b: &mut Batch,
    id: Track,
    t: f32,
    age: f32,
    zh: bool,
    best: u32,
    duration: f32,
) {
    if id == Track::Matter {
        reunion(b, ui, t, false);
        ui.panel(
            ui.left(),
            339.,
            ui.right() - ui.left(),
            ui.bottom() - 339.,
            0.,
            0x101335,
            203,
        );
    } else {
        show_hero(ui, b, id, t, age);
    }
    let c = id.color();
    ui.key(27., 19., "X", if zh { "设置" } else { "Settings" }, MINT);
    ui.panel(497., 14., 123., 33., 14., INK, 190);
    ui.key(504., 19., "SELECT", if zh { "EN" } else { "中文" }, MILK);
    wordmark(ui, 164., 62., 1.17, zh);
    ui.rect(187., 12., 264., 35., 16., 0x121535);
    ui.key(
        198.,
        18.,
        "START",
        if zh {
            "灯火之旅   三曲联奏"
        } else {
            "Story  /  Lanterns"
        },
        GOLD,
    );
    let baseline = if zh { 227. } else { 207. };
    for j in 0..27 {
        let height = 4.
            + 13.
                * (t * 4.3 + j as f32 * 0.64).sin().abs()
                * (0.3 + 0.7 * (j as f32 * 0.92).cos().abs());
        ui.rect(
            58. + 8. * j as f32,
            baseline - height / 2.,
            4.6,
            height,
            2.,
            mix(MINT, c, j as f32 / 26.),
        );
    }
    ui.text(
        164.,
        baseline + 21.,
        18.,
        &format!("0{}  /  03      {}", id as usize + 1, clock(duration)),
        c,
    );
    ui.fit_text(164., baseline + 40., 36., 298., id.name(zh), MILK);
    ui.fit_text(164., baseline + 78., 18., 292., id.song(), 0xd9e6ff);
    if best > 0 {
        ui.text(
            164.,
            baseline + 101.,
            16.,
            &format!("{}   {best:07}", if zh { "最高分" } else { "BEST" }),
            GOLD,
        );
    }
    let y = 357.;
    for (j, track) in TRACKS.iter().enumerate() {
        let on = *track == id;
        let x = 26. + j as f32 * 199.;
        let (tint, fg) = if on {
            (track.color(), INK)
        } else {
            (0x182258, 0xdce6ff)
        };
        let yy = y - if on { 5. } else { 0. };
        ui.rect(x, yy + 5., 188., 54., 13., 0x0b1237);
        ui.rect(x, yy, 188., 54., 13., tint);
        ui.disc(x + 27., yy + 27., 17., if on { INK } else { 0x344380 });
        ui.text(x + 27., yy + 15., 23., &format!("{}", j + 1), track.color());
        ui.fit_text(x + 111., yy + 14., 24., 123., track.name(zh), fg);
    }
    ui.key(33., 435., "B", if zh { "退出" } else { "Quit" }, MILK);
    ui.key(
        250.,
        435.,
        "L1 / R1",
        if zh { "选择曲目" } else { "Select track" },
        MILK,
    );
    ui.key(509., 435., "A", if zh { "开始" } else { "Play" }, GOLD);
}
pub fn guide(ui: &Ui, b: &mut Batch, id: Track, t: f32, zh: bool) {
    show_hero(ui, b, id, t, 1.);
    let c = id.color();
    ui.print(
        24.,
        40.,
        20.,
        if zh { "玩法介绍" } else { "HOW TO PLAY" },
        c,
    );
    ui.print(23., 67., 39., id.name(zh), MILK);
    let rows = match (id, zh) {
        (Track::Matter, true) => [
            ("上 / 下", "蒸汽飞跃  /  水滴滑行"),
            ("左 / 右", "冰块撞碎  /  电浆放电"),
            ("A", "踩准节拍发动动作"),
        ],
        (Track::Matter, false) => [
            ("UP / DOWN", "Vapor jumps  /  Water slides"),
            ("LEFT / RIGHT", "Ice smashes  /  Plasma zaps"),
            ("A", "Act when the ring closes"),
        ],
        (Track::Spectrum, true) => [
            ("左 / 右", "轻点换轨  长按连续转向"),
            ("光子", "依次接住发光的星星"),
            ("闸门", "从红色闸门的缺口钻过"),
        ],
        (Track::Spectrum, false) => [
            ("LEFT / RIGHT", "Tap to shift, hold to carve"),
            ("STARS", "Catch each beam of light"),
            ("GATES", "Fly through the open sector"),
        ],
        (Track::Penguin, true) => [
            ("L1 / R1", "左脚和右脚踩拍"),
            ("左 / A", "展翅和拍手"),
            ("双键", "两键同时按  定住时别动"),
        ],
        (Track::Penguin, false) => [
            ("L1 / R1", "Step with the left or right foot"),
            ("LEFT / A", "Flap or clap on the beat"),
            ("PAIRS", "Hit both! Stay still on Freeze"),
        ],
    };
    for (j, (key, tip)) in rows.iter().enumerate() {
        let y = 132. + j as f32 * 65.;
        ui.rect(24., y, ui.width(16., key) + 25., 22., 7., c);
        ui.print(36., y + 2., 16., key, INK);
        ui.print(24., y + 27., 21., tip, MILK);
    }
    ui.panel(22., 352., 596., 61., 14., INK, 191);
    let tip = match (id, zh) {
        (Track::Matter, true) => "第一关用水滴。听节拍，等光圈合拢再按 A。",
        (Track::Matter, false) => "Start as water. Wait for the ring, then press A to slide.",
        (Track::Spectrum, true) => "盯住前面的星星，跟随箭头转向。无需按 A。",
        (Track::Spectrum, false) => {
            "Look ahead for stars. Steer into them to collect automatically."
        }
        (Track::Penguin, true) => "跟随落下的音符。每命中十次，舞队就会壮大。",
        (Track::Penguin, false) => "Play as the notes land. Every ten hits grow your dance crew.",
    };
    ui.fit_text(320., 370., 22., 550., tip, MILK);
    ui.key(32., 436., "B", if zh { "返回" } else { "Back" }, MILK);
    ui.key(261., 436., "Y", if zh { "演示" } else { "Demo" }, MINT);
    ui.key(
        490.,
        436.,
        "A",
        if zh { "挑战" } else { "Start song" },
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
    reunion(b, ui, t, false);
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
