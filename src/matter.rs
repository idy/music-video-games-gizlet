//! Matter Run. The clock belongs to the song. Changing speed affects the
//! landscape, camera and newly visible obstacles, never the hit times.
use crate::prelude::*;

mod arrangement;
mod course;
mod gate;
mod runner;

pub use arrangement::arrange;
pub use runner::{mascot, pair};

const ICE: usize = 0;
const WATER: usize = 1;
const VAPOR: usize = 2;
const PLASMA: usize = 3;
const COLORS: [u32; 4] = [0x4ac3ff, 0x2affbe, 0xffc538, 0xff73ed];
const INK: u32 = 0x18204e;
const WHITE: u32 = 0xfffefa;
const EARLY: f32 = 0.4;
const LATE: f32 = 0.28;
const PERFECT: f32 = 0.14;
const SIGHT: f32 = 57.0;
// Only narrative cues follow the reference song. All gameplay uses real seconds.
const COURSE_SECONDS: f32 = 121.6363;

fn sat(x: f32) -> f32 {
    x.clamp(0., 1.)
}

fn smooth(x: f32) -> f32 {
    let x = sat(x);
    x * x * (3. - 2. * x)
}

#[derive(Clone, Copy)]
struct Action {
    form: usize,
    press: f32,
    contact: f32,
}

impl Action {
    fn weight(&self, t: f32) -> f32 {
        smooth((t - self.press) / 0.118) * (1. - smooth((t - self.contact - 0.075) / 0.34))
    }
}

#[derive(Clone, Copy)]
struct Collision {
    form: usize,
    t: f32,
    cleared: bool,
}

pub struct Game {
    form: usize,
    changed: f32,
    rejected: f32,
    action: Action,
    // Accepted actions stay locked until the note is scored.
    armed: bool,
    collision: Option<Collision>,
    next: usize,
    approach: Vec<f32>,
    distance: f32,
    pace: f32,
    started: bool,
}

impl Game {
    pub fn new(song: &Song) -> Self {
        Self {
            form: WATER,
            changed: -5.,
            rejected: -5.,
            action: Action {
                form: WATER,
                press: -5.,
                contact: -5.,
            },
            armed: false,
            collision: None,
            next: 0,
            approach: vec![0.; song.notes.len()],
            distance: 0.,
            pace: 20. / 36.,
            started: false,
        }
    }

    fn select(&mut self, form: usize, t: f32, run: &mut Run) {
        if form != self.form {
            self.form = form;
            self.changed = t;
            self.rejected = -5.;
            run.cue(form as u8);
        }
    }

    fn press(&mut self, form: usize, due: f32, t: f32, run: &mut Run) {
        if self.armed {
            return;
        }
        if due - EARLY <= t && t <= due + LATE && self.form == form {
            self.armed = true;
            self.rejected = -5.;
            self.action = Action {
                form,
                press: t,
                contact: due.max(t),
            };
            if due - t > PERFECT {
                run.cue(form as u8);
            }
        } else {
            self.rejected = t;
            run.cue(self.form as u8);
        }
    }

    fn resolve(&mut self, form: usize, due: f32, t: f32, run: &mut Run) {
        let cleared = self.armed;
        if cleared {
            let perfect = (due - self.action.press).abs() <= PERFECT + 0.00001;
            let grade = if perfect { Grade::Perfect } else { Grade::Good };
            let streak = run.combo + 1;
            let points = if perfect { 100. } else { 65. };
            let score = points * (1 + (streak / 8).min(3)) as f32 * (1. + run.energy * 2.);
            let thrust = 1. + 0.15 * streak.min(10) as f32;
            run.judge(grade, score.round() as u32, thrust / 36., form as u8);
        } else {
            run.judge(Grade::Miss, 0, -6. / 36., form as u8);
        }
        self.collision = Some(Collision { form, t, cleared });
        self.armed = false;
        self.next += 1;
    }

    pub fn update(&mut self, f: &Frame, pad: &Pad, run: &mut Run) {
        if !self.started {
            self.started = true;
            run.energy = self.pace;
        }
        self.pace += (run.energy - self.pace) * (1. - (-f.dt * 6.5).exp());
        let speed = 8. + self.pace * 18.;
        self.distance += speed * f.dt;
        if !f.auto {
            for (form, key) in [Key::Left, Key::Down, Key::Up, Key::Right]
                .into_iter()
                .enumerate()
            {
                if pad.hit(key) {
                    self.select(form, f.t, run);
                }
            }
        }
        let mut tap = !f.auto && pad.hit(Key::A);
        while let Some(note) = f.song.notes.get(self.next) {
            let form = note.lane as usize;
            if f.auto && f.t >= note.t - 0.97 {
                self.select(form, f.t, run);
                if f.t >= note.t - 0.105 {
                    self.press(form, note.t, note.t - 0.105, run);
                }
            } else if tap && f.t <= note.t + LATE {
                self.press(form, note.t, f.t, run);
                tap = false;
            }
            if f.t < note.t || (!self.armed && f.t < note.t + LATE) {
                break;
            }
            self.resolve(form, note.t, f.t, run);
            if run.energy <= 0. {
                break;
            }
        }

        let mut last = -10.;
        for (note, approach) in f.song.notes[self.next..]
            .iter()
            .zip(&mut self.approach[self.next..])
        {
            let lead = note.t - f.t;
            if *approach == 0. {
                let d = speed * lead;
                // A sudden slowdown must not spawn a new gate in front of
                // another one that has already committed to a faster pace.
                if d > SIGHT || d < last + 5. {
                    break;
                }
                *approach = speed;
            }
            last = *approach * lead;
        }
    }

    pub fn draw(&self, f: &Frame, b: &mut Batch, run: &Run) {
        let track = course::Track::new(self.distance, self.pace, f, run);
        let lift = if self.action.form == VAPOR {
            self.action.weight(f.t)
        } else {
            0.
        };
        track.draw(b, f, lift);
        for (i, note) in f.song.notes.iter().enumerate().skip(self.next) {
            if self.approach[i] == 0. {
                break;
            }
            let d = self.approach[i] * (note.t - f.t);
            let d = if d < 0. {
                0.60 * ((d * 1.7).exp() - 1.)
            } else {
                d
            };
            gate::draw(
                b,
                track.at(d),
                note.lane as usize,
                i == self.next,
                f.t,
                None,
            );
        }
        if let Some(hit) = self.collision {
            let age = f.t - hit.t;
            if (0.0..0.56).contains(&age) {
                gate::draw(b, Vec3::ZERO, hit.form, false, f.t, Some(hit));
            }
        }
        runner::draw(b, self, f, run, &track);
    }

    pub fn hud(&self, f: &Frame, ui: &Ui, run: &Run) {
        let Some(note) = f.song.notes.get(self.next) else {
            return;
        };
        let want = note.lane as usize;
        let ready = want == self.form;
        let left = note.t - f.t;
        let active = left <= EARLY && !self.armed;
        let wrong = (1. - sat((f.t - self.rejected) / 0.25)).max(run.hurt);
        let flash = if wrong > 0. { 0xff4568 } else { COLORS[want] };
        let dx = (f.t * 80.).sin() * wrong * 5.;
        // D-pad order mirrors the physical controller. The pale outline
        // belongs to the requested form, the solid disc to the current one.
        let cx = 71. + dx;
        let cy = 330.;
        ui.rect(cx - 18., cy - 49., 36., 98., 11., INK);
        ui.rect(cx - 49., cy - 18., 98., 36., 11., INK);
        for (i, (x, y)) in [(-34., 0.), (0., 34.), (0., -34.), (34., 0.)]
            .into_iter()
            .enumerate()
        {
            let chosen = i == self.form;
            let sought = i == want;
            let x = x + cx;
            let y = y + cy;
            let r = if sought && !chosen {
                19. + f.pulse * 2.
            } else {
                18.
            };
            ui.disc(x, y, r + 3., INK);
            ui.disc(
                x,
                y,
                r,
                if sought {
                    mix(WHITE, flash, wrong)
                } else {
                    0x485982
                },
            );
            ui.disc(x, y, r - 2., if chosen { COLORS[i] } else { INK });
            symbol(ui, x, y, i, if chosen { INK } else { COLORS[i] });
        }
        if !ready {
            let dir = [-Vec2::X, Vec2::Y, -Vec2::Y, Vec2::X][want];
            let center = vec2(cx, cy) + dir * (2. + f.pulse * 1.73);
            let side = dir.perp() * 6.;
            ui.tri(
                center + dir * 6.,
                center + side - dir * 3.,
                center - side - dir * 3.,
                COLORS[want],
            );
        }
        let label = if f.zh {
            ["冰块", "水滴", "蒸汽", "电浆"]
        } else {
            ["ICE", "WATER", "VAPOR", "PLASMA"]
        };
        let action = if f.zh {
            ["撞碎", "滑行", "飞跃", "放电"]
        } else {
            ["SMASH", "SLIDE", "JUMP", "ZAP"]
        };
        for (x, name) in [(cx, label[want]), (568. + dx, action[want])] {
            ui.rect(x - 42., 389., 84., 23., 10., INK);
            ui.text(x, 390., 17., name, COLORS[want]);
        }
        let x = 568. + dx;
        let y = cy + if self.armed { 4. } else { 0. };
        let lit = (active && ready) || self.armed;
        let r = if self.armed {
            29.
        } else if lit {
            40. + f.pulse * 2.
        } else {
            35.
        };
        ui.disc(x, y + 3., r + 7., INK);
        ui.disc(x, y, r + 6., INK);
        ui.disc(x, y, r + 3., 0x475589);
        let progress = sat(1. - left / 1.65);
        let tip = TAU * progress - PI * 0.5;
        ui.arc(x, y, r, 6., -PI * 0.5, tip, flash);
        if progress > 0. && !self.armed {
            ui.disc(x + r * tip.cos(), y + r * tip.sin(), 3.38, WHITE);
        }
        ui.disc(x, y, r - 3., INK);
        ui.disc(x, y, r - 6., if lit { flash } else { 0x303f74 });
        ui.text(x, y - 17., 32., "A", if lit { INK } else { WHITE });
    }
}

fn symbol(ui: &Ui, x: f32, y: f32, form: usize, c: u32) {
    let p = |a, b| vec2(x + a, y + b);
    match form {
        ICE => {
            for i in 0..3 {
                let (a, b) = (PI * i as f32 / 3.).sin_cos();
                ui.line(x - 10. * a, y - 10. * b, x + 10. * a, y + 10. * b, 3., c);
                for sign in [-1., 1.] {
                    ui.disc(x + 8. * a * sign, y + 8. * b * sign, 2.3, c);
                }
            }
        }
        WATER => {
            ui.tri(p(0., -11.), p(-7., 0.), p(7., 0.), c);
            ui.disc(x, y + 3., 7.5, c);
        }
        VAPOR => {
            ui.disc(x - 6., y + 2., 5.5, c);
            ui.disc(x, y - 1., 7., c);
            ui.disc(x + 6., y + 2., 5.5, c);
            ui.rect(x - 6., y + 2., 12., 5.5, 1., c);
        }
        _ => {
            ui.tri(p(-8., 2.), p(5., -12.), p(2., 2.), c);
            ui.tri(p(8., -2.), p(-5., 12.), p(-2., -2.), c);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Track;

    #[test]
    fn early_hit_is_staged_and_cannot_be_upgraded() {
        let song = Track::Matter.load();
        let mut g = Game::new(&song);
        let mut run = Run::default();
        let t = song.notes[0].t;
        let mut tap = |at: f32, keys: &[Key]| {
            g.update(
                &song.frame(at, 0.016, false, false),
                &Pad::press(keys),
                &mut run,
            );
            (run.perfect, run.good, run.misses)
        };
        assert_eq!(tap(t - EARLY, &[Key::A]), (0, 0, 0));
        assert_eq!(tap(t - 0.05, &[Key::Left, Key::A]), (0, 0, 0));
        assert_eq!(tap(t, &[Key::A]), (0, 1, 0));
        assert_eq!(tap(t + 0.1, &[Key::A]), (0, 1, 0));
    }

    #[test]
    fn correct_form_requires_its_own_action() {
        let song = Track::Matter.load();
        for retry in [true, false] {
            let mut g = Game::new(&song);
            let mut run = Run::default();
            let t = song.notes[0].t;
            g.update(
                &song.frame(t, 0.016, false, false),
                &Pad::press(&[Key::Up, Key::A]),
                &mut run,
            );
            g.update(
                &song.frame(t + 0.1, 0.016, false, false),
                &Pad::press(&[Key::Down]),
                &mut run,
            );
            assert_eq!(run.combo, 0);
            let pad = if retry {
                Pad::press(&[Key::A])
            } else {
                Pad::default()
            };
            g.update(&song.frame(t + LATE, 0.016, false, false), &pad, &mut run);
            assert_eq!((run.good, run.misses), if retry { (1, 0) } else { (0, 1) });
        }
    }

    #[test]
    fn slowdowns_do_not_move_visible_gates_off_their_beats() {
        let song = Track::Matter.load();
        let mut g = Game::new(&song);
        let mut run = Run::default();
        let pad = Pad::default();
        let t = song.notes[0].t;
        g.update(&song.frame(t, 0.016, false, false), &pad, &mut run);
        let locked = g.approach[1];
        assert!(locked > 0.);
        g.update(&song.frame(t + 0.29, 0.016, false, false), &pad, &mut run);
        g.update(&song.frame(t + 0.38, 0.09, false, false), &pad, &mut run);
        assert!(g.pace < 20. / 36.);
        assert_eq!(g.approach[1], locked);
        for n in &song.notes[1..4] {
            g.update(&song.frame(n.t + 0.3, 0.033, false, false), &pad, &mut run);
        }
        assert_eq!((run.misses, run.energy), (4, 0.));
    }
}
