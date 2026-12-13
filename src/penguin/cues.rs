use super::*;

// Side rails leave the full dance, including the feet, in view. Their
// separation and the note size grow as the notes approach the pads.
const LEAD: f32 = 1.50;
const TOP: f32 = 86.0;
const LINE: f32 = 353.0;
const INK: u32 = 0x171845;
const WHITE: u32 = 0xfffefe;

fn rail(lane: usize, k: f32) -> Vec2 {
    let x = [63.0, 115.0, 525.0, 577.0][lane];
    let edge = [40.0, 106.0, 534.0, 600.0][lane];
    vec2(x + k * (edge - x), TOP + k * (LINE - TOP))
}

fn keycap(ui: &Ui, at: Vec2, lane: usize, size: f32, c: u32) {
    if lane == 1 {
        let a = at - vec2(0.55 * size, 0.0);
        ui.tri(
            a,
            at - vec2(0.03, 0.48) * size,
            at + vec2(-0.03, 0.48) * size,
            c,
        );
        ui.rect(
            at.x - size * 0.064,
            at.y - 0.17 * size,
            size * 0.57,
            size * 0.34,
            1.9,
            c,
        );
    } else {
        ui.text(
            at.x,
            at.y - size * 0.55,
            size,
            ["L1", "", "A", "R1"][lane],
            c,
        );
    }
}

fn star(ui: &Ui, at: Vec2, r: f32, color: u32) {
    let x = Vec2::X * r;
    let y = Vec2::Y * r;
    ui.tri(at + y, at - x * 0.37, at + x * 0.37, color);
    ui.tri(at - y, at - x * 0.37, at + x * 0.37, color);
    ui.tri(at + x, at - y * 0.37, at + y * 0.37, color);
    ui.tri(at - x, at - y * 0.37, at + y * 0.37, color);
}

fn note(ui: &Ui, lane: usize, k: f32, flags: u32) {
    // Late notes settle inside the target, clear of the action label.
    let late = ((k - 1.0) * LEAD / WINDOW).clamp(0.0, 1.0);
    let pos = rail(lane, k.min(1.0)) + Vec2::Y * (16.0 * late);
    let scale = (0.82 + k * 0.18 - 0.31 * late) * smooth(k * 10.0);
    if scale < 0.2 {
        return;
    }
    let chord = flags & 2 != 0;
    let color = COLORS[lane];
    let h = 15.75 * scale;
    let w = if lane == 2 { h * 1.18 } else { h * 1.47 };
    let curve = if (1..=2).contains(&lane) { h } else { h * 0.61 };
    for (inset, c) in [
        (0.0, INK),
        (2.0, if chord { 0xffe454 } else { WHITE }),
        (4.0, color),
    ] {
        let a = inset * scale;
        ui.rect(
            pos.x - w + a,
            pos.y - h + a,
            2.0 * (w - a),
            2.0 * (h - a),
            curve - a,
            c,
        );
    }
    keycap(ui, pos, lane, 19.5 * scale, INK);
    if flags & 1 != 0 {
        let side = if lane < 2 { 1.0 } else { -1.0 };
        let at = pos + vec2(side * (w - 1.0), -h * 0.56);
        star(ui, at, 7.7 * scale, INK);
        star(ui, at, 5.6 * scale, 0xfff4ac);
    }
    if chord {
        let at = pos - vec2(0.0, h + 6.4);
        ui.disc(at.x, at.y, 8.7, INK);
        ui.disc(at.x, at.y, 6.8, 0xffe658);
        ui.line(at.x - 4.0, at.y, at.x + 4.0, at.y, 2.4, INK);
        ui.line(at.x, at.y - 4.0, at.x, at.y + 4.0, 2.4, INK);
    }
}

// The clock empties from the top of the snowflake. Even with the
// lyrics hidden, a player can see how long to hold the freeze.
fn freeze_clock(ui: &Ui, t: f32, zh: bool, broken: bool) {
    let ink = if broken { 0xff839b } else { 0x9ff9ff };
    let word = match (broken, zh) {
        (true, true) => "动啦",
        (true, false) => "You moved!",
        (false, true) => "定住！别按键",
        (false, false) => "Freeze! Hands off!",
    };
    let width = ui.width(22., word) + 82.;
    let o = vec2(320. - width * 0.5 + 25., 85.);
    ui.panel(320. - width * 0.5, 62., width, 46., 23., INK, 231);
    ui.arc(o.x, o.y, 17., 2., 0., TAU, 0x474976);
    let left = 1. - ((t - FREEZE) / (SWAY - FREEZE)).clamp(0., 1.);
    ui.arc(o.x, o.y, 17., 3., -PI * 0.5, TAU * left - PI * 0.5, ink);
    if broken {
        for s in [-1.0_f32, 1.] {
            ui.line(o.x - 7., o.y - 7. * s, o.x + 7., o.y + 7. * s, 3.1, ink);
        }
    } else {
        for i in 0..6 {
            let a = TAU * i as f32 / 6. + PI * 0.5;
            let dir = vec2(a.cos(), a.sin());
            let edge = o + dir * 11.;
            let fork = o + dir * 6.;
            ui.line(o.x, o.y, edge.x, edge.y, 2.2, ink);
            for s in [-1., 1.] {
                let end = fork + dir * 2.6 + vec2(-dir.y, dir.x) * s * 3.3;
                ui.line(fork.x, fork.y, end.x, end.y, 1.7, ink);
            }
        }
    }
    ui.text(335., 73., 22., word, ink);
}

impl Game {
    fn rail_and_pad(&self, f: &Frame, ui: &Ui, lane: usize, offset: f32) {
        let shift = Vec2::X * if lane < 2 { -offset } else { offset };
        let at = rail(lane, 1.0) + shift;
        let high = rail(lane, 0.0) + shift;
        let color = COLORS[lane];
        let age = f.t - self.hit[lane];
        let hit = fade(age, 0.32);
        let miss = fade(f.t - self.missed[lane], 0.43);
        let press = fade(f.t - self.pressed[lane], 0.13);
        let lyrics = self.routine.cues(f.t).lyrics;
        let locked = (FREEZE..SWAY).contains(&lyrics);
        let light = if locked {
            0x92beef
        } else {
            mix(color, 0xff5d79, miss)
        };
        let active = (FEVER..LAST_CHORUS).contains(&lyrics);
        let pulse = if active { f.pulse } else { 0.0 };
        let due = f
            .song
            .notes
            .iter()
            .enumerate()
            .skip(self.head)
            .take_while(|(_, n)| n.t <= f.t + 0.28)
            .find(|(i, n)| !self.done[*i] && n.lane as usize == lane)
            .map_or(0., |(_, n)| smooth(1. - (n.t - f.t).abs() / 0.28));

        ui.line(high.x, high.y, at.x, at.y, 11.0, INK);
        ui.line(
            high.x,
            high.y,
            at.x,
            at.y,
            5.0,
            mix(INK, light, 0.49 + 0.44 * hit),
        );
        ui.disc(high.x, high.y, 8.6, INK);
        ui.disc(high.x, high.y, 5.3 + f.pulse, light);
        for j in 0..4 {
            let progress = if locked { 0.0 } else { f.beat.rem_euclid(1.0) };
            let k = (progress + j as f32) * 0.25;
            let p = rail(lane, k) + shift;
            ui.disc(p.x, p.y, 2.3, light);
        }

        let x = at.x;
        let y = at.y + 3.1 * press;
        let flash = (0.82 * hit + 0.45 * press + 0.31 * pulse).min(1.0);
        ui.rect(x - 29.5, at.y - 20.0, 59.0, 75.0, 20.0, INK);
        ui.disc(x, at.y + 3.3, 31.3, INK);
        ui.disc(x, y, 28.8, mix(light, WHITE, due * 0.83));
        if due > 0.03 {
            // A closing arc follows each note into its matching pad.
            let sweep = due * PI * 0.77;
            ui.arc(x, y, 33.5, 2.7, PI * 0.5 - sweep, PI * 0.5 + sweep, light);
        }
        ui.disc(x, y, 25.7, mix(INK, light, 0.24 + flash * 0.65));
        ui.arc(
            x,
            y,
            22.6,
            2.3,
            PI * 1.13,
            PI * 1.80,
            mix(WHITE, light, 0.25),
        );
        keycap(
            ui,
            vec2(x, y),
            lane,
            24.5,
            if flash > 0.49 { INK } else { WHITE },
        );
        if hit > 0.0 {
            let perfect = self.perfect[lane];
            let r = 26.0 + 18.0 * (1.0 - hit);
            ui.arc(
                x,
                at.y,
                r,
                4.0 * hit,
                0.0,
                TAU,
                if perfect { WHITE } else { color },
            );
            for j in 0..if perfect { 7 } else { 4 } {
                let a = j as f32 * 0.527 - PI;
                let p = at + vec2(a.cos(), a.sin()) * (r + 4.5);
                star(ui, p, 7.8 * hit, if j % 2 == 0 { 0xffed89 } else { WHITE });
            }
        }
        // Keep the action label readable through the expanding hit ring.
        ui.rect(x - 24., at.y + 33., 48., 17., 6., INK);
        let labels = if f.zh {
            ["左脚", "展翅", "拍手", "右脚"]
        } else {
            ["LEFT", "FLAP", "CLAP", "RIGHT"]
        };
        ui.text(
            x,
            at.y + 33.0,
            if f.zh { 16.0 } else { 14.0 },
            labels[lane],
            light,
        );
    }

    pub(super) fn hide_rails(cue: Cues) -> f32 {
        passage(
            cue.lyrics,
            FREEZE - 0.38,
            FREEZE + 0.12,
            FEVER - 0.59,
            FEVER - 0.06,
        )
        .max(smooth((cue.bow - GRAND + 0.13) / 0.49))
    }

    pub(super) fn guides(&self, f: &Frame, ui: &Ui) {
        // There are no chart notes during the break or the closing bow.
        let cue = self.routine.cues(f.t);
        let hide = Self::hide_rails(cue);
        if hide < 1.0 {
            for lane in 0..4 {
                self.rail_and_pad(f, ui, lane, (177.0 - ui.left()) * hide);
            }
        }
        let notes = &f.song.notes;
        let end = notes.partition_point(|n| n.t <= f.t + LEAD);
        for i in (self.head..end).rev() {
            if self.done[i] {
                continue;
            }
            let n = notes[i];
            let k = 1.0 - (n.t - f.t) / LEAD;
            note(ui, n.lane as usize, k, n.flags);
        }
        let t = cue.lyrics;
        let say = |en: &str, zh: &str, c: u32, y: f32, w: f32| {
            ui.rect(320.0 - w * 0.5, y, w, 35.0, 17.5, INK);
            ui.text(320.0, y + 5.0, 21.0, if f.zh { zh } else { en }, c);
        };
        if cue.intro < 6.23 {
            say("Try the four pads!", "试试四个按键", 0xffe784, 363.0, 237.0);
        } else if cue.intro < 7.74 {
            say("Step on the beat!", "跟着节拍踏步", WHITE, 363.0, 222.0);
        } else if (FREEZE..SWAY).contains(&t) {
            freeze_clock(ui, t, f.zh, self.freeze == Freeze::Broken);
        } else if (SWAY..REST).contains(&t) && self.freeze == Freeze::Held {
            say("Frozen!  +1000", "定住了  +1000", 0xffed80, 68.0, 208.0);
        } else if (REST..FEVER - 0.83).contains(&t) {
            ui.text(
                320.0,
                70.0,
                21.0,
                if f.zh { "休息一下" } else { "Take a rest" },
                0xc9edff,
            );
        } else if (FEVER..LAST_CHORUS - 0.66).contains(&t) {
            say(
                &format!("Tap fast!  {}", self.frenzy),
                &format!("快速连按  {}", self.frenzy),
                0xffda57,
                68.0,
                186.0,
            );
        }
    }
}
