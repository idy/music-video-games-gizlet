//! Matter Run. The clock belongs to the song. Changing speed affects the
//! landscape, camera and newly visible obstacles, never the hit times.
use crate::prelude::*;

mod arrangement;
mod course;
mod gate;
mod runner;

pub use arrangement::arrange;
pub use runner::{form_portrait, mascot, pair};

const ICE: usize = 0;
const WATER: usize = 1;
const VAPOR: usize = 2;
const PLASMA: usize = 3;
pub(crate) const COLORS: [u32; 4] = [0x4ac3ff, 0x2affbe, 0xffc538, 0xff73ed];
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
    const IDLE: Self = Self {
        form: WATER,
        press: -5.,
        contact: -5.,
    };
    const DURATION: f32 = 0.72;
    const HOLD: f32 = 0.115;

    fn weight(&self, t: f32) -> f32 {
        if t < self.press || t >= self.press + Self::DURATION {
            return 0.;
        }
        if t < self.contact {
            // A small immediate response, then a timed approach to the
            // obstacle. Even a tap one frame early reaches full extension.
            let lead = self.contact - self.press;
            let attack = lead.min(0.195);
            let ready = 0.14 + 0.18 * smooth((t - self.press) / 0.097);
            return ready + (1. - ready) * smooth(1. - (self.contact - t) / attack);
        }
        // On-beat and late presses start here on the very first frame.
        let settle = self.contact + Self::HOLD;
        1. - smooth((t - settle) / (self.press + Self::DURATION - settle))
    }
}

#[derive(Clone, Copy)]
struct Collision {
    form: usize,
    t: f32,
    cleared: bool,
}

pub struct Game {
    pub(super) duet: bool,
    form: usize,
    previous: usize,
    changed: f32,
    rejected: f32,
    action: Action,
    // The trajectory survives cancelling a pose with the next direction.
    last_jump: Action,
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
        runner::prepare();
        Self {
            form: WATER,
            previous: WATER,
            duet: false,
            changed: -5.,
            rejected: -5.,
            action: Action::IDLE,
            last_jump: Action::IDLE,
            armed: false,
            collision: None,
            next: 0,
            approach: vec![0.; song.notes.len()],
            distance: 0.,
            pace: 20. / 36.,
            started: false,
        }
    }

    fn visible_form(&self, t: f32) -> usize {
        if self.armed || self.action.weight(t) > 0. {
            self.action.form
        } else {
            self.form
        }
    }

    fn lift(&self, t: f32) -> f32 {
        self.last_jump.weight(t)
    }

    fn select(&mut self, form: usize, t: f32, run: &mut Run) {
        // A prepared gate owns the form through contact. Once it scores,
        // a new direction changes the body without interrupting its flight.
        if self.armed || form == self.form {
            return;
        }
        self.previous = self.visible_form(t);
        self.action = Action::IDLE;
        self.form = form;
        self.changed = t;
        self.rejected = -5.;
        run.cue(form as u8);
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
            if form == VAPOR {
                self.last_jump = self.action;
            }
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
        // Keep a direction only for this frame. If the poll crosses contact,
        // resolve the locked action first, then honor the new D-pad edge.
        let mut after_contact = None;
        if !f.auto {
            // A diagonal is one change. Keep the old priority order and
            // never treat an unseen intermediate choice as the previous body.
            let keys = [Key::Left, Key::Down, Key::Up, Key::Right];
            if let Some(form) = keys.into_iter().rposition(|key| pad.hit(key)) {
                if self.armed {
                    after_contact = Some(form);
                } else {
                    self.select(form, f.t, run);
                }
            }
        }
        let mut tap = !f.auto && pad.hit(Key::A);
        while let Some(note) = f.song.notes.get(self.next) {
            let form = note.lane as usize;
            if f.auto && f.t >= note.t - 0.97 {
                // A demo lets the previous move finish. Even the fastest
                // chart leaves time for a full switch before the next tap.
                if self.action.weight(f.t) == 0. || f.t >= note.t - 0.105 {
                    self.select(form, f.t, run);
                }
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
            if let Some(form) = after_contact.take() {
                self.select(form, f.t, run);
            }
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
        track.draw(b, f, self);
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
        let current = self.visible_form(f.t);
        let ready = want == current;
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
            let chosen = i == current;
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
        let x = 568. + dx;
        for (at, tag, form) in [
            (cx, if f.zh { "当前" } else { "NOW" }, current),
            (x, if f.zh { "目标" } else { "NEXT" }, want),
        ] {
            let color = COLORS[form];
            ui.rect(at - 55., 389., 110., 24., 10., INK);
            ui.rect(at - 51., 392., 39., 18., 7., color);
            ui.fit_text(at - 31.5, 392., 16., 35., tag, INK);
            ui.fit_text(at + 19., 390., 19., 59., label[form], color);
        }
        ui.rect(x - 41., 257., 82., 23., 10., INK);
        ui.text(x, 258., 17., action[want], COLORS[want]);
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
    fn every_accepted_action_peaks_at_contact_and_recovers() {
        let song = Track::Matter.load();
        let due = song.notes[0].t;
        for offset in [-EARLY, -PERFECT, -0.105, -0.006, 0., PERFECT, LATE] {
            let mut g = Game::new(&song);
            let mut run = Run::default();
            let press = due + offset;
            let contact = due.max(press);
            g.update(
                &song.frame(press, 0.016, false, false),
                &Pad::press(&[Key::A]),
                &mut run,
            );
            let action = g.action;
            assert_eq!(action.weight(press - 0.01), 0.);
            assert!(action.weight(press) > 0.);
            assert_eq!(action.weight(contact), 1.);
            assert_eq!(action.weight(contact + 0.11), 1.);
            assert!(action.weight(press + 0.65) > 0.);
            assert_eq!(action.weight(press + 0.74), 0.);
            g.update(
                &song.frame(contact, 0.016, false, false),
                &Pad::default(),
                &mut run,
            );
            let perfect = offset.abs() <= PERFECT;
            assert_eq!(
                (run.perfect, run.good, run.misses),
                if perfect { (1, 0, 0) } else { (0, 1, 0) }
            );
            assert_eq!(run.score, if perfect { 211 } else { 137 });
        }
    }

    #[test]
    fn a_locked_move_does_not_queue_an_unseen_form() {
        let song = Track::Matter.load();
        let due = song.notes[0].t;
        let mut g = Game::new(&song);
        let mut run = Run::default();
        for (at, keys) in [
            (due - 0.27, &[Key::A][..]),
            (due - 0.09, &[Key::Right]),
            (due, &[]),
        ] {
            g.update(
                &song.frame(at, 0.016, false, false),
                &Pad::press(keys),
                &mut run,
            );
            assert_eq!(g.visible_form(at), WATER);
            assert_eq!(g.form, WATER);
            assert_eq!(g.changed, -5.);
        }
        assert_eq!(run.good, 1);
        assert_eq!(g.action.weight(due + 0.016), 1.);
        // A fresh press on the frame after contact takes effect at once.
        for (offset, key, previous, current) in [
            (0.016, Key::Up, WATER, VAPOR),
            (0.033, Key::Left, VAPOR, ICE),
            (0.05, Key::Right, ICE, PLASMA),
            (0.07, Key::Down, PLASMA, WATER),
        ] {
            let at = due + offset;
            g.update(
                &song.frame(at, 0.016, false, false),
                &Pad::press(&[key]),
                &mut run,
            );
            assert_eq!(g.previous, previous);
            assert_eq!(g.changed, at);
            assert_eq!(g.visible_form(at), current);
            assert_eq!(g.action.weight(at), 0.);
            assert_eq!(g.collision.unwrap().form, WATER);
        }
    }

    #[test]
    fn crossing_contact_scores_once_before_honoring_the_direction_edge() {
        let song = Track::Matter.load();
        let due = song.notes[0].t;
        for at in [due, due + 0.026] {
            let mut g = Game::new(&song);
            let mut run = Run::default();
            g.update(
                &song.frame(due - 0.25, 0.016, false, false),
                &Pad::press(&[Key::A]),
                &mut run,
            );
            g.update(
                &song.frame(at, 0.033, false, false),
                &Pad::press(&[Key::Up, Key::Right, Key::A]),
                &mut run,
            );
            assert_eq!(
                (run.good, run.perfect, run.misses, run.score),
                (1, 0, 0, 137)
            );
            assert_eq!(g.collision.unwrap().form, WATER);
            assert_eq!(
                (g.previous, g.visible_form(at), g.changed),
                (WATER, PLASMA, at)
            );
            assert_eq!(g.lift(at), 0.);
            assert!(!g.armed);
        }
    }

    #[test]
    fn switching_in_midair_keeps_the_jump_but_releases_the_body() {
        let mut song = Track::Matter.load();
        song.notes[0].lane = VAPOR as i32;
        let due = song.notes[0].t;
        let mut g = Game::new(&song);
        let mut run = Run::default();
        let launch = due - 0.105;
        g.update(
            &song.frame(launch, 0.016, false, false),
            &Pad::press(&[Key::Up, Key::A]),
            &mut run,
        );
        let flight = g.action;
        assert_eq!(g.lift(launch), flight.weight(launch));
        for (offset, key, body) in [
            (0.01, Key::Left, ICE),
            (0.095, Key::Down, WATER),
            (0.21, Key::Right, PLASMA),
        ] {
            let t = due + offset;
            g.update(
                &song.frame(t, 0.016, false, false),
                &Pad::press(&[key]),
                &mut run,
            );
            assert_eq!(g.visible_form(t), body);
            assert_eq!(g.action.weight(t), 0.);
            assert_eq!(g.lift(t), flight.weight(t));
        }
        assert_eq!(run.perfect, 1);
        assert_eq!(g.lift(due + 0.11), 1.);
        assert!((0.0..1.).contains(&g.lift(due + 0.42)));
        assert_eq!(g.lift(launch + Action::DURATION), 0.);
    }

    #[test]
    fn demo_finishes_each_move_before_its_next_switch() {
        let song = Track::Matter.load();
        let mut g = Game::new(&song);
        let mut run = Run::default();
        for note in &song.notes {
            for offset in [-0.105, 0., 0.111, 0.521] {
                let at = note.t + offset;
                g.update(
                    &song.frame(at, 0.016, false, true),
                    &Pad::default(),
                    &mut run,
                );
                assert_eq!(g.visible_form(at), note.lane as usize);
                assert_eq!(g.action.press, note.t - 0.105);
                assert!(g.action.weight(at) > 0.);
            }
        }
        assert_eq!(
            (run.perfect, run.good, run.misses, run.score),
            (66, 0, 0, 65_157)
        );
    }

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
