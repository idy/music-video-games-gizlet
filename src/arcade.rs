use crate::{game::*, matter, penguin, spectrum, stage::Batch, ui::Ui};
use glam::Vec3;

pub fn closing(id: Track) -> f32 {
    [117.55, 149.4, 132.82][id as usize]
}
pub fn ending(id: Track, s: &Song) -> f32 {
    let cue = match id {
        Track::Matter => closing(id) * s.duration / 121.6363,
        Track::Spectrum => closing(id) * s.duration / 155.3981,
        Track::Penguin if s.notes.first().is_some_and(|n| n.flags & 4 != 0) => s.duration - 2.,
        Track::Penguin => closing(id),
    };
    cue.max(s.notes.last().map_or(0., |n| n.t + 0.33))
}
pub enum Mode {
    Duel(usize, crate::battle::Game),
    Matter(matter::Game),
    Spectrum(spectrum::Game),
    Penguin(penguin::Game),
}
pub struct Session {
    pub id: Track,
    pub run: Run,
    pub t: f32,
    mode: Mode,
    pub demo: bool,
}
impl Session {
    pub fn new(id: Track, song: &Song, demo: bool) -> Self {
        Self {
            id,
            run: Run::default(),
            t: 0.,
            demo,
            mode: match id {
                Track::Matter => Mode::Matter(matter::Game::new(song)),
                Track::Spectrum => Mode::Spectrum(spectrum::Game::new(song)),
                Track::Penguin => Mode::Penguin(penguin::Game::new(song)),
            },
        }
    }
    pub fn duel(song: &Song, index: usize, demo: bool) -> Self {
        Self {
            id: Track::Matter,
            run: Run::default(),
            t: 0.,
            mode: Mode::Duel(index, crate::battle::Game::new(song, index)),
            demo,
        }
    }
    pub fn join_story(&mut self) {
        if let Mode::Matter(game) = &mut self.mode {
            game.duet = true;
        }
    }
    pub fn rival(&self) -> u32 {
        match &self.mode {
            Mode::Duel(_, g) => g.rival_score(),
            _ => 0,
        }
    }
    pub fn victory(&self) -> bool {
        match &self.mode {
            Mode::Duel(_, g) => g.won(&self.run),
            _ => self.run.energy > 0.,
        }
    }
    pub fn advance(&mut self, to: f32, song: &Song, pad: &Pad, zh: bool) {
        let t = to.max(self.t);
        let dt = t - self.t;
        self.run.tick(dt);
        let f = song.frame(t, dt, zh, self.demo);
        match &mut self.mode {
            Mode::Duel(_, g) => g.update(&f, pad, &mut self.run),
            Mode::Matter(g) => g.update(&f, pad, &mut self.run),
            Mode::Spectrum(g) => g.update(&f, pad, &mut self.run),
            Mode::Penguin(g) => g.update(&f, pad, &mut self.run),
        }
        self.t = t;
    }
    pub fn render(&self, song: &Song, zh: bool, b: &mut Batch, ui: &Ui) -> usize {
        let f = song.frame(self.t, 0., zh, self.demo);
        let run = &self.run;
        match &self.mode {
            Mode::Duel(_, g) => g.draw(&f, b, run),
            Mode::Matter(g) => g.draw(&f, b, run),
            Mode::Spectrum(g) => g.draw(&f, b, run, ui.w / ui.h.max(1.)),
            Mode::Penguin(g) => g.draw(&f, b, run),
        }
        let tris = b.triangles();
        ui.draw_scene(b);
        if !matches!(self.mode, Mode::Duel(..)) && f.t > ending(self.id, song) {
            let a = ((f.t - ending(self.id, song)) / 0.78).clamp(0., 1.);
            let h = a * a * (3. - 2. * a) * 38.;
            ui.panel(
                ui.left(),
                ui.top(),
                ui.right() - ui.left(),
                h,
                0.,
                0x060916,
                248,
            );
            ui.panel(
                ui.left(),
                ui.bottom() - h,
                ui.right() - ui.left(),
                h,
                0.,
                0x060916,
                248,
            );
            return tris;
        }
        match &self.mode {
            Mode::Duel(i, g) => {
                g.hud(&f, ui, run);
                crate::atlas::now_playing(ui, &f, *i);
                return tris;
            }
            Mode::Matter(g) => g.hud(&f, ui, run),
            Mode::Spectrum(g) => g.hud(&f, ui, run),
            Mode::Penguin(g) => g.hud(&f, ui, run),
        }
        crate::hud::draw(&f, ui, self.id, run);
        tris
    }
    pub fn seek_replay(&mut self, song: &Song, to: f32, zh: bool) {
        debug_assert!(self.demo);
        while self.t < to {
            self.advance((self.t + 1. / 120.).min(to), song, &Pad::default(), zh);
        }
    }
}
pub fn mascot(b: &mut Batch, id: Track, p: Vec3, r: f32, t: f32) {
    match id {
        Track::Matter => matter::mascot(b, p, r, t),
        Track::Spectrum => spectrum::mascot(b, p, r, t),
        Track::Penguin => penguin::mascot(b, p, r, t),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn perfect_runs_in_three_frame_budgets() {
        for id in TRACKS {
            let s = id.load();
            for hz in [30., 60., 90.] {
                let mut play = Session::new(id, &s, true);
                for j in 0..=(hz * s.duration).ceil() as usize {
                    play.advance(j as f32 / hz, &s, &Pad::default(), false);
                    assert!(play.run.energy > 0.);
                }
                let r = &play.run;
                assert_eq!(r.misses, 0, "{id:?} {hz}");
                assert!(
                    r.perfect + r.good >= s.notes.len() as u32,
                    "{id:?} {hz} {}",
                    r.perfect
                );
            }
        }
    }
    #[test]
    fn ignoring_the_music_loses() {
        for id in TRACKS {
            let s = id.load();
            let mut play = Session::new(id, &s, false);
            for j in 0..(s.duration * 60.) as usize {
                play.advance(j as f32 / 60., &s, &Pad::default(), false);
                if play.run.energy <= 0. {
                    break;
                }
            }
            assert!(play.run.energy <= 0., "{id:?}");
        }
    }
}
