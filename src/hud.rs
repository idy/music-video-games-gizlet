use crate::{
    game::{Frame, Grade, Run, Track},
    stage::mix,
    ui::*,
};
pub fn clock(t: f32) -> String {
    format!("{}:{:02}", t as i32 / 60, t as i32 % 60)
}
pub fn draw(f: &Frame, ui: &Ui, id: Track, run: &Run) {
    let zh = f.zh;
    let col = id.color();
    let hush = id == Track::Penguin
        && f.song.notes.first().is_some_and(|n| n.flags & 4 == 0)
        && (95.4..100.38).contains(&f.t);
    if !hush {
        let l = ui.left().max(-80.) + 12.;
        let r = 640. - l;
        let mid = 320.;
        ui.panel(l, 10., 129., 39., 13., INK, 226);
        ui.print(l + 11., 13., 13., if zh { "得分" } else { "SCORE" }, col);
        ui.print(l + 10., 22., 25., &format!("{:07}", run.score), MILK);
        ui.panel(mid - 100., 10., 200., 34., 12., INK, 222);
        let time = format!("{} / {}", clock(f.t), clock(f.song.duration));
        ui.print(mid - 89., 12., 15., &time, MILK);
        let label = match (id, zh) {
            (Track::Matter, true) => "速度",
            (Track::Matter, _) => "SPEED",
            (_, true) => "能量",
            _ => "ENERGY",
        };
        ui.print(mid + 89. - ui.width(14., label), 13., 14., label, col);
        ui.rect(mid - 89., 30., 178., 7., 3., 0x434468);
        ui.rect(
            mid - 89.,
            30.,
            178. * run.energy.clamp(0., 1.),
            7.,
            3.,
            if run.energy < 0.25 { CORAL } else { col },
        );
        ui.panel(r - 115., 10., 115., 39., 13., INK, 226);
        ui.text(r - 57., 11., 15., if zh { "连击" } else { "COMBO" }, col);
        ui.text(
            r - 57.,
            22.,
            25. + run.impact * 3.,
            &format!("x{}", run.combo),
            MILK,
        );
        if let Some(g) = run.verdict.filter(|_| run.age < 0.42) {
            let (word, c) = match g {
                Grade::Perfect => (if zh { "完美!" } else { "PERFECT!" }, GOLD),
                Grade::Good => (if zh { "命中!" } else { "GOOD!" }, MINT),
                Grade::Miss => (if zh { "错过" } else { "MISS" }, CORAL),
            };
            let s = 23. + (1. - run.age * 9.).max(0.) * 9.;
            let y = 62. - run.age * 29.;
            let w = ui.width(s, word) + 26.;
            ui.panel(320. - w * 0.5, y - 1., w, s + 4., 10., INK, 216);
            ui.text(320., y, s, word, c);
        }
    }
    if let Some(line) = f.song.line(f.t) {
        let total: f32 = line
            .iter()
            .map(|word| ui.width(30., &word.text) + 7.)
            .sum::<f32>()
            - 7.;
        let k = (590. / total.max(1.)).min(1.);
        let width = total * k;
        let y = 437.;
        let mut x = 320. - width * 0.5;
        ui.panel(x - 17., 424., width + 34., 47., 16., INK, 221);
        for w in line {
            let active = f.t >= w.s && f.t < w.e;
            let size = 30. * k;
            let c = if active {
                GOLD
            } else if f.t < w.s {
                0xd3d9f9
            } else {
                0x8e9bcc
            };
            let ww = ui.width(size, &w.text);
            if active {
                ui.rect(x, y + 24., ww, 2.5, 1., c);
            }
            ui.print(
                x,
                y + (30. - size) * 0.5 - 4. - if active { 2. } else { 0. },
                size,
                &w.text,
                c,
            );
            x += ww + k * 7.;
        }
    } else if !hush && f.t < f.song.notes.last().map_or(0., |n| n.t) {
        let msg = match (id, zh) {
            (Track::Matter, false) => "D-pad  /  Shift form      A  /  Act on the beat",
            (Track::Matter, true) => "十字键变身    A  踩拍行动",
            (Track::Spectrum, false) => "Left / Right   Catch light and slip through gaps",
            (Track::Spectrum, true) => "左右转向  收集光子  穿过缺口",
            (Track::Penguin, false) => "L1   Left   A   R1     Dance to the notes",
            (Track::Penguin, true) => "L1   左   A   R1    跟着音符跳舞",
        };
        let msg = if f.t >= 8. && !f.song.title.is_empty() && f.song.lyrics.is_empty() {
            f.song.title
        } else {
            msg
        };
        let w = ui.width(20., msg).min(560.) + 30.;
        ui.panel(320. - w * 0.5, 432., w, 33., 14., INK, 208);
        ui.fit_text(320., 438., 20., 560., msg, MILK);
    }
    ui.rect(
        ui.left(),
        ui.bottom() - 4.,
        ui.right() - ui.left(),
        4.,
        0.,
        0x252051,
    );
    ui.rect(
        ui.left(),
        ui.bottom() - 4.,
        (ui.right() - ui.left()) * (f.t / f.song.duration).clamp(0., 1.),
        4.,
        0.,
        mix(col, 0xffffff, f.pulse * 0.45),
    );
}
