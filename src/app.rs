use crate::film::{self, Scene, REEL};
use crate::{arcade::Session, game::*, lobby, sound::Audio, stage::Batch, ui::*};
use crate::{
    atlas,
    library::{self, catalog},
};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Save {
    pub best: [u32; 3],
    pub zh: bool,
    pub mute: bool,
    pub offset: i32,
    pub album: usize,
    pub system: usize,
    #[serde(default = "old_planet")]
    pub planet: usize,
    pub picks: Vec<usize>,
    pub mode_best: Vec<u32>,
    pub duel_best: Vec<u32>,
    pub journey_best: u32,
}
fn old_planet() -> usize {
    usize::MAX
}
impl Save {
    fn path() -> PathBuf {
        if cfg!(target_os = "emscripten") {
            PathBuf::from("/save/progress.txt")
        } else {
            std::env::var_os("GIZLET_SAVE_DIR")
                .map_or_else(|| PathBuf::from("save"), PathBuf::from)
                .join("progress.txt")
        }
    }
    fn load() -> Self {
        #[cfg(target_os = "emscripten")]
        unsafe {
            unsafe extern "C" {
                fn pulse_restore_save();
            }
            pulse_restore_save();
        }
        let mut s: Self = std::fs::read(Self::path())
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_else(|| {
                #[cfg(not(target_os = "emscripten"))]
                let zh = std::env::var("GIZLET_LANG")
                    .unwrap_or_default()
                    .starts_with("zh");
                #[cfg(target_os = "emscripten")]
                let zh = {
                    unsafe extern "C" {
                        fn pulse_zh() -> i32;
                    }
                    (unsafe { pulse_zh() }) == 1
                };
                Self {
                    zh,
                    ..Self::default()
                }
            });
        s.restore();
        s.offset = s.offset.clamp(-200, 200);
        s
    }
    fn restore(&mut self) {
        let size = catalog().tracks.len();
        if self.planet == usize::MAX {
            self.planet = if self.system == 0 && self.album < 3 {
                self.album + 1
            } else {
                0
            };
            self.picks = library::DEFAULT_PICKS.to_vec();
            if self.album < size {
                self.picks[self.planet] = self.album;
            }
        }
        if self.planet >= 4 {
            self.planet = 0;
        }
        if self.picks.len() != 4 {
            self.picks = library::DEFAULT_PICKS.to_vec();
        }
        for (v, default) in self.picks.iter_mut().zip(library::DEFAULT_PICKS) {
            if *v >= size {
                *v = default;
            }
        }
        self.choose_planet(self.planet);
        self.duel_best.resize(size, 0);
        self.mode_best.resize(3 * size, 0);
    }
    fn choose_planet(&mut self, planet: usize) {
        self.planet = planet;
        self.album = self.picks[planet];
        self.system = library::system_of(self.album);
    }
    fn remember(&mut self, index: usize) {
        self.album = index;
        self.system = library::system_of(index);
        self.picks[self.planet] = index;
    }
    pub fn record(&self, mode: usize, index: usize) -> u32 {
        if mode == 0 {
            self.duel_best[index]
        } else if index == mode - 1 {
            self.best[index]
        } else {
            self.mode_best[(mode - 1) * catalog().tracks.len() + index]
        }
    }
    fn high_score(&mut self, score: u32) {
        let i = self.album;
        let slot = if self.planet == 0 {
            &mut self.duel_best[i]
        } else if self.planet == i + 1 {
            &mut self.best[i]
        } else {
            &mut self.mode_best[(self.planet - 1) * catalog().tracks.len() + i]
        };
        *slot = (*slot).max(score);
    }
    fn write(&self) {
        if cfg!(test) {
            return;
        }
        let path = Self::path();
        let tmp = path.with_extension("tmp");
        if let Some(d) = path.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let bytes = serde_json::to_vec(self).unwrap();
        if let Err(e) = std::fs::write(&tmp, bytes).and_then(|_| std::fs::rename(tmp, path)) {
            eprintln!("Could not save score: {e}");
            #[cfg(target_os = "emscripten")]
            return;
        }
        #[cfg(target_os = "emscripten")]
        unsafe {
            unsafe extern "C" {
                fn pulse_flush_save() -> i32;
            }
            pulse_flush_save();
        }
    }
}
#[derive(PartialEq, Eq, Debug, Clone, Copy)]
pub enum Screen {
    Home,
    Guide,
    Warp,
    Songs,
    Play,
    Pause,
    Results,
    Film,
    Hold,
    Settings,
    Quit,
    Error,
}
#[derive(Clone, Copy, Debug, PartialEq)]
struct GuideForm {
    form: usize,
    previous: usize,
    changed_at: f32,
}
impl GuideForm {
    const DURATION: f32 = 0.24;

    fn cycle(age: f32) -> Self {
        const HOLD: f32 = 2.6;
        let step = (age / HOLD) as usize;
        Self {
            form: (step + 1) % 4,
            previous: if step == 0 { 1 } else { step % 4 },
            changed_at: step as f32 * HOLD,
        }
    }

    fn progress(self, age: f32) -> f32 {
        if self.previous == self.form {
            1.
        } else {
            ((age - self.changed_at) / Self::DURATION).clamp(0., 1.)
        }
    }

    fn select(self, form: usize, age: f32) -> Self {
        if form == self.form {
            return self;
        }
        let u = self.progress(age);
        if form == self.previous {
            // A quick reversal retraces the same shape without snapping.
            Self {
                form,
                previous: self.form,
                changed_at: age - (1. - u) * Self::DURATION,
            }
        } else {
            Self {
                form,
                previous: if u < 0.5 { self.previous } else { self.form },
                changed_at: age,
            }
        }
    }
}

/// Ephemeral guide input, kept separate from a scored Session. Multiple
/// pressed pads light together even though the mascot has one lead gesture.
pub(crate) struct Practice {
    pub active: bool,
    pub bank: f32,
    last_steer: (f32, f32),
    hits: [f32; 4],
}
impl Default for Practice {
    fn default() -> Self {
        Self {
            active: false,
            bank: 0.,
            last_steer: (0., -1.),
            hits: [-1.; 4],
        }
    }
}
impl Practice {
    fn steer(&mut self, p: &Pad, age: f32, dt: f32) -> bool {
        let tap = p.hit(Key::Right) as i32 - p.hit(Key::Left) as i32;
        if tap != 0 {
            self.last_steer = (tap as f32, age);
        }
        let held = p.down(Key::Right) as i32 - p.down(Key::Left) as i32;
        let aim = if held != 0 {
            held as f32
        } else if age - self.last_steer.1 < 0.22 {
            self.last_steer.0
        } else {
            0.
        };
        self.bank += (aim - self.bank) * (1. - (-15. * dt).exp());
        tap != 0
    }
    pub fn lights(&self, age: f32) -> [f32; 4] {
        let mut lights = [0.; 4];
        if self.active {
            for (out, last) in lights.iter_mut().zip(self.hits) {
                let u = ((age - last) / 0.43).clamp(0., 1.);
                *out = 1. - u * u * (3. - 2. * u);
            }
        } else {
            let phase = age / 0.67;
            let step = phase as usize % 4;
            lights[step] = (1. - phase.fract() * 1.44).max(0.);
        }
        lights
    }
}
pub struct App {
    pub songs: [Song; 3],
    pub save: Save,
    pub screen: Screen,
    pub session: Session,
    pub audio: Audio,
    pub time: f32,
    pub age: f32,
    pub choice: usize,
    pub quit: bool,
    pub journey: bool,
    pub drag: f32,
    pub sorted: bool,
    prior_planet: usize,
    pub extra: Option<Song>,
    repeat: f32,
    guide_form: Option<GuideForm>,
    pub practice: Practice,
    auto_listen: bool,
    scene: Scene,
    sent: Option<f32>,
    journey_score: u32,
    assisted: bool,
}
fn dir(pad: &Pad) -> isize {
    (pad.hit(Key::Right) || pad.hit(Key::Down)) as isize
        - (pad.hit(Key::Left) || pad.hit(Key::Up)) as isize
}
impl App {
    pub fn new(capture: bool) -> Self {
        let songs = TRACKS.map(Track::load);
        let mut save = if capture {
            Save::default()
        } else {
            Save::load()
        };
        save.restore();
        let base = save.planet.saturating_sub(1);
        let session = Session::new(TRACKS[base], &songs[base], false);
        let audio = Audio::new(capture);
        audio.mute(save.mute);
        Self {
            songs,
            extra: None,
            repeat: 0.,
            guide_form: None,
            practice: Practice::default(),
            auto_listen: false,
            sorted: false,
            prior_planet: 0,
            drag: 0.,
            save,
            session,
            audio,
            screen: Screen::Home,
            time: 0.,
            age: 2.,
            choice: 0,
            quit: false,
            journey: false,
            scene: Scene::Pier,
            sent: None,
            journey_score: 0,
            assisted: false,
        }
    }
    pub fn id(&self) -> Track {
        if self.journey {
            TRACKS[self.save.album]
        } else {
            TRACKS[self.save.planet.saturating_sub(1)]
        }
    }
    fn go(&mut self, s: Screen) {
        if matches!(self.screen, Screen::Home | Screen::Songs)
            && !matches!(s, Screen::Songs | Screen::Warp)
        {
            self.auto_listen = false;
            self.audio.audition(None);
            self.repeat = 0.;
        }
        if s == Screen::Guide {
            self.guide_form = None;
        }
        if self.screen == Screen::Guide || s == Screen::Guide {
            self.practice = Practice::default();
        }
        self.screen = s;
        self.age = 0.;
        self.choice = 0;
    }
    // Water leads because the first gates use the slide. Manual selection
    // pins the preview for this guide visit, without changing the run.
    fn guide_selection(&self) -> GuideForm {
        self.guide_form
            .unwrap_or_else(|| GuideForm::cycle(self.age))
    }

    pub(crate) fn matter_preview(&self) -> (usize, usize, f32) {
        let selection = self.guide_selection();
        let u = selection.progress(self.age);
        (selection.form, selection.previous, u * u * (3. - 2. * u))
    }

    fn listen(&mut self) {
        self.auto_listen = false;
        self.audio.audition(Some(self.save.album));
    }
    pub fn preview_time(&self) -> f32 {
        self.audio
            .auditioning()
            .map_or(0., |(index, p)| p * catalog().tracks[index].seconds)
    }
    fn home(&mut self) {
        if self.journey {
            self.save.choose_planet(self.prior_planet);
        }
        self.journey = false;
        self.extra = None;
        self.drag = 0.;
        self.sorted = false;
        self.audio.stop(true);
        self.audio.sfx(13);
        self.go(Screen::Home);
    }
    fn song_screen(&mut self) {
        if self.journey {
            self.home();
            return;
        }
        self.extra = None;
        self.audio.stop(true);
        self.go(Screen::Songs);
        self.auto_listen = true;
        self.drag = 0.;
        self.repeat = 0.;
    }
    fn preview_input(&mut self, p: &Pad, dt: f32) {
        if self.auto_listen && self.age >= 0.25 && !self.save.mute {
            self.listen();
        }
        self.audio.pump_preview(dt);
        #[cfg(target_os = "emscripten")]
        if self.audio.auditioning().is_some() {
            unsafe extern "C" {
                fn pulse_audio_ready(zh: i32) -> i32;
            }
            unsafe {
                pulse_audio_ready(self.save.zh as i32);
            }
        }
        if p.hit(Key::X) {
            if self.audio.auditioning().is_some() {
                self.audio.toggle_preview();
            } else if !self.save.mute {
                self.listen();
            } else {
                self.go(Screen::Settings);
                self.choice = 1;
            }
        }
    }
    fn select_step(&mut self, p: &Pad, dt: f32, keys: [Key; 2]) -> isize {
        let [a, b] = keys;
        let edge = p.hit(b) as isize - p.hit(a) as isize;
        let hold = p.down(b) as isize - p.down(a) as isize;
        if edge != 0 {
            self.repeat = 0.52;
            return edge;
        }
        if hold == 0 {
            self.repeat = 0.;
            return 0;
        }
        if self.repeat > 0. {
            self.repeat -= dt;
            if self.repeat <= 0. {
                self.repeat = 0.14;
                return hold;
            }
        }
        0
    }
    fn selection_changed(&mut self) {
        self.audio.audition(None);
        self.auto_listen = true;
        self.audio.sfx(13);
        self.age = 0.;
    }
    fn play(&mut self, demo: bool) {
        self.assisted = false;
        let id = self.id();
        let index = self.save.album;
        let mode = self.save.planet;
        let audio = if self.journey || mode == index + 1 {
            self.extra = None;
            self.session = Session::new(id, &self.songs[index], demo);
            if self.journey {
                self.session.join_story();
            }
            self.audio.start(id)
        } else {
            let prepared = self.audio.take_chart(index).map(|mut song| {
                library::adapt(mode, index, &mut song);
                song
            });
            let Ok(song) = prepared.map_or_else(|| library::arrangement(mode, index), Ok) else {
                self.go(Screen::Error);
                return;
            };
            self.session = if mode == 0 {
                Session::duel(&song, index, demo)
            } else {
                Session::new(id, &song, demo)
            };
            self.extra = Some(song);
            self.audio.start_extra(index)
        };
        if let Err(e) = audio {
            eprintln!("Local music: {e}");
            self.go(Screen::Error);
            return;
        }
        self.go(Screen::Play);
    }
    fn interlude(&mut self, scene: Scene) {
        self.audio.stop(false);
        self.scene = scene;
        self.sent = None;
        if self.audio.cue_scene(scene.name()).is_err() {
            self.go(Screen::Error);
            return;
        }
        self.go(Screen::Film);
    }
    fn start_story(&mut self) {
        if !self.journey {
            self.prior_planet = self.save.planet;
        }
        self.journey = true;
        self.extra = None;
        self.save.album = 0;
        self.journey_score = 0;
        self.interlude(Scene::Pier);
    }
    fn next_act(&mut self) {
        if self.scene == Scene::Dawn {
            self.audio.stop(true);
            self.save.journey_best = self.save.journey_best.max(self.journey_score);
            self.save.write();
            self.go(Screen::Results);
        } else {
            self.save.album = self.scene as usize;
            self.play(false);
        }
    }
    fn finish(&mut self) {
        if self.journey {
            self.journey_score += self.session.run.score;
            self.interlude(REEL[self.save.album + 1]);
            return;
        }
        let run = &self.session.run;
        self.audio.stop(false);
        self.audio.sfx(if self.session.victory() { 14 } else { 8 });
        if !self.session.demo {
            self.save.high_score(run.score);
            self.save.write();
        }
        self.go(Screen::Results);
    }
    fn cycle(&mut self, count: usize, step: isize) {
        if step != 0 {
            self.choice = (self.choice as isize + step).rem_euclid(count as isize) as usize;
            self.audio.sfx(13);
        }
    }
    pub fn tick(&mut self, p: &Pad, dt: f32, focused: bool) {
        self.time += dt;
        self.age += dt;
        if !focused && self.screen == Screen::Film {
            self.audio.pause(true);
            self.go(Screen::Hold);
            return;
        }
        if !focused && self.screen == Screen::Play {
            self.audio.pause(true);
            self.go(Screen::Pause);
            return;
        }
        if !focused {
            return;
        }
        if matches!(
            self.screen,
            Screen::Home | Screen::Songs | Screen::Settings | Screen::Guide
        ) && (self.time * 4.).floor() != ((self.time - dt) * 4.).floor()
        {
            self.audio.update_menu();
        }
        let a = p.hit(Key::A);
        let b = p.hit(Key::B);
        let start = p.hit(Key::Start);
        match self.screen {
            Screen::Home => {
                self.drag *= (-10.8 * dt).exp();
                self.preview_input(p, dt);
                if p.hit(Key::Select) {
                    self.save.zh = !self.save.zh;
                    self.save.write();
                    self.audio.sfx(13);
                }
                if b {
                    self.go(Screen::Quit);
                } else if p.hit(Key::Y) {
                    self.go(Screen::Settings);
                } else if start {
                    self.start_story();
                } else if a {
                    // Commit the selection on leaving Songs, never block the flight on SD writes.
                    self.audio.sfx(13);
                    self.go(Screen::Warp);
                    self.repeat = 0.;
                } else {
                    let step = dir(p) + p.hit(Key::R1) as isize - p.hit(Key::L1) as isize;
                    if step != 0 {
                        let dir = step.signum();
                        self.save.choose_planet((self.save.planet as isize+dir).rem_euclid(4)as usize);
                        self.drag = (self.drag + dir as f32).clamp(-1.08, 1.08);
                        self.selection_changed();
                    }
                }
            }
            Screen::Warp => {
                if b {
                    self.home();
                } else if self.age >= 0.66 {
                    self.go(Screen::Songs);
                    self.drag = 0.;
                    // A slow SD read may finish during the flight. Preserve
                    // that request instead of starting the song a second time.
                    self.auto_listen =
                        !self.audio.preview_loading() && self.audio.auditioning().is_none();
                } else {
                    self.audio.pump_preview(dt);
                }
            }
            Screen::Songs => {
                self.drag *= (-16. * dt).exp();
                self.preview_input(p, dt);
                if b {
                    self.save.write();
                    self.home();
                } else if a || start {
                    self.save.write();
                    self.audio.sfx(13);
                    if start {
                        self.play(false)
                    } else {
                        self.go(Screen::Guide)
                    }
                } else if p.hit(Key::Y) {
                    self.sorted = !self.sorted;
                    self.drag = 0.;
                    self.audio.sfx(13);
                } else {
                    let jump = (p.hit(Key::Right) || p.hit(Key::R1)) as isize
                        - (p.hit(Key::Left) || p.hit(Key::L1)) as isize;
                    let step = self.select_step(p, dt, [Key::Up, Key::Down]);
                    if jump != 0 {
                        self.sorted = false;
                        let all = &catalog().systems;
                        let system = 1
                            + (self.save.system as isize - 1 + jump)
                                .rem_euclid(all.len() as isize - 1)
                                as usize;
                        self.save.remember(all[system].tracks[0]);
                        self.drag = 0.;
                        self.selection_changed();
                    } else if step != 0 {
                        let list =
                            library::playlist(self.save.planet, self.save.system, self.sorted);
                        self.save
                            .remember(library::step_song(list, self.save.album, step));
                        self.drag = step as f32;
                        self.selection_changed();
                    }
                }
            }
            Screen::Guide => {
                let mode = self.save.planet;
                if b {
                    self.song_screen();
                } else if start || p.hit(Key::Y) || (a && !self.practice.active) {
                    self.play(p.hit(Key::Y));
                } else if mode == 1 {
                    let keys = [Key::Left, Key::Down, Key::Up, Key::Right];
                    if let Some(form) = keys.iter().rposition(|&key| p.hit(key)) {
                        self.guide_form = Some(self.guide_selection().select(form, self.age));
                        self.audio.sfx(9 + form as u8);
                    }
                } else if mode == 2 {
                    if self.practice.steer(p, self.age, dt) {
                        self.audio.sfx(11);
                    }
                } else if p.hit(Key::X) {
                    self.practice = Practice {
                        active: !self.practice.active,
                        ..Practice::default()
                    };
                    self.audio
                        .audition(self.practice.active.then_some(self.save.album));
                    self.audio.sfx(13);
                } else if self.practice.active {
                    self.audio.pump_preview(dt);
                    for (lane, key) in [Key::L1, Key::Left, Key::A, Key::R1].iter().enumerate() {
                        if p.hit(*key) {
                            self.practice.hits[lane] = self.age;
                            self.audio.guide_hit(
                                if mode == 3 {
                                    Track::Penguin
                                } else {
                                    Track::Matter
                                },
                                lane,
                            );
                        }
                    }
                }
            }
            Screen::Film => {
                if b {
                    self.home();
                    return;
                }
                if start {
                    self.next_act();
                    return;
                }
                if a && self.scene == Scene::Dawn
                    && (3.2..7.8).contains(&self.audio.t)
                    && self.sent.is_none()
                {
                    self.sent = Some(self.audio.t);
                    self.audio.sfx(13);
                }
                #[cfg(target_os = "emscripten")]
                {
                    unsafe extern "C" {
                        fn pulse_audio_ready(zh: i32) -> i32;
                    }
                    if unsafe { pulse_audio_ready(self.save.zh as i32) } == 0 {
                        return;
                    }
                }
                match self.audio.step(dt) {
                    Ok(_) if self.audio.interrupted() => self.go(Screen::Hold),
                    Ok(t) if t >= self.scene.duration() - 0.001 => self.next_act(),
                    Err(_) => self.go(Screen::Error),
                    _ => {}
                }
            }
            Screen::Hold => {
                if b {
                    self.home()
                } else if a || start {
                    self.audio.pause(false);
                    self.go(Screen::Film)
                }
            }
            Screen::Play => {
                if b || start {
                    self.audio.pause(true);
                    self.go(Screen::Pause);
                    return;
                }
                #[cfg(target_os = "emscripten")]
                {
                    unsafe extern "C" {
                        fn pulse_audio_ready(zh: i32) -> i32;
                    }
                    if unsafe { pulse_audio_ready(self.save.zh as i32) } == 0 {
                        return;
                    }
                }
                let song = self
                    .extra
                    .as_ref()
                    .unwrap_or_else(|| &self.songs[self.save.album]);
                let Ok(pos) = self.audio.step(dt) else {
                    self.audio.stop(false);
                    self.go(Screen::Error);
                    return;
                };
                if self.audio.interrupted() {
                    self.go(Screen::Pause);
                    return;
                }
                let t = (pos - self.save.offset as f32 * 0.001).max(0.);
                self.session.advance(t, song, p, self.save.zh);
                if let Some(id) = self.session.run.sound {
                    self.audio.sfx(id)
                }
                if self.journey && self.session.run.energy <= 0. {
                    self.session.run.energy = 0.55;
                    self.assisted = true;
                }
                if self.session.run.energy <= 0. || pos >= song.duration - 0.001 {
                    self.finish();
                }
            }
            Screen::Pause => {
                self.cycle(3, dir(p));
                if start || b || (a && self.choice == 0) {
                    self.audio.pause(false);
                    self.go(Screen::Play);
                } else if a && self.choice == 1 {
                    self.play(self.session.demo)
                } else if a {
                    self.song_screen()
                }
            }
            Screen::Results => {
                if b {
                    self.song_screen();
                } else if a || start {
                    if self.journey {
                        self.start_story();
                    } else {
                        self.play(false);
                    }
                }
            }
            Screen::Settings => {
                self.cycle(4, p.hit(Key::Down) as isize - p.hit(Key::Up) as isize);
                let alt = p.hit(Key::Right) as i32 - p.hit(Key::Left) as i32;
                if b || start || (a && self.choice == 3) {
                    self.save.write();
                    self.home();
                } else if a || alt != 0 {
                    match self.choice {
                        0 => {
                            self.save.offset = if a {
                                0
                            } else {
                                (self.save.offset + alt * 10).clamp(-200, 200)
                            };
                        }
                        1 => {
                            self.save.mute = !self.save.mute;
                            self.audio.mute(self.save.mute);
                        }
                        2 => self.save.zh = !self.save.zh,
                        _ => {}
                    }
                    self.audio.sfx(13);
                }
            }
            Screen::Quit => {
                self.cycle(2, dir(p));
                if b || (a && self.choice == 0) {
                    self.home();
                } else if a {
                    self.save.write();
                    self.quit = true;
                }
            }
            Screen::Error => {
                if a {
                    if self.journey {
                        self.start_story();
                    } else {
                        self.play(self.session.demo)
                    }
                } else if b {
                    self.home()
                }
            }
        }
    }
    pub fn draw(&self, ui: &Ui, b: &mut Batch) -> usize {
        let id = self.id();
        let i = self.save.album;
        let zh = self.save.zh;
        let best = self.save.record(self.save.planet, i);
        let pick = |en, cn| if zh { cn } else { en };
        let mut tris = 0;
        match self.screen {
            Screen::Film | Screen::Hold => {
                film::draw(b, ui, self.scene, self.audio.t, zh, self.sent);
                if self.screen == Screen::Hold {
                    lobby::dialog(
                        ui,
                        pick("PAUSED", "暂停"),
                        &[pick("A  Resume    B  Back", "A  继续    B  返回")],
                        0,
                        id.color(),
                    );
                }
            }
            Screen::Play | Screen::Pause => {
                tris = self.session.render(
                    self.extra.as_ref().unwrap_or_else(|| &self.songs[i]),
                    zh,
                    b,
                    ui,
                );
                if self.journey && self.screen == Screen::Play {
                    if self.session.t < 2.55 {
                        let line = match id {
                            Track::Matter => {
                                pick("D-pad to change   /   A to act", "方向键变身   按 A 踩拍")
                            }
                            Track::Spectrum => pick(
                                "Left and right   /   Catch the light",
                                "左右滑行   收集星光",
                            ),
                            Track::Penguin => pick(
                                "L1   Left   A   R1    /   Dance",
                                "L1   左   A   R1    跟着跳舞",
                            ),
                        };
                        ui.panel(102., 74., 436., 42., 14., INK, 213);
                        ui.text(320., 83., 23., line, MILK);
                    } else if self.session.t < crate::arcade::closing(id)
                        && !(id == Track::Penguin && (95.4..100.38).contains(&self.session.t))
                    {
                        let sign = if self.assisted {
                            pick("REKINDLED", "重新点亮")
                        } else {
                            pick("STORY", "旅程")
                        };
                        ui.panel(275., 46., 90., 15., 5., INK, 192);
                        ui.text(320., 46., 14., sign, GOLD);
                    }
                    let left = self.songs[i].duration - self.session.t;
                    let w = (1. - (left / 0.82).clamp(0., 1.))
                        .max((1. - self.session.t / 0.75).max(0.));
                    ui.tint(0x060916, (w * w * 255.) as u8);
                }
                if self.screen == Screen::Pause {
                    lobby::dialog(
                        ui,
                        if self.audio.interrupted() {
                            pick("AUDIO PAUSED", "声音中断")
                        } else {
                            pick("PAUSED", "暂停")
                        },
                        &[
                            pick("Resume", "继续"),
                            pick("Restart", "重新开始"),
                            pick("Track select", "返回选曲"),
                        ],
                        self.choice,
                        id.color(),
                    );
                } else if self.session.demo || self.audio.silent {
                    let msg = if self.session.demo {
                        pick("DEMO", "演示")
                    } else {
                        pick("NO AUDIO", "无音频")
                    };
                    let w = ui.width(13., msg) + 15.;
                    ui.rect(320. - w * 0.5, 45., w, 15., 6., GOLD);
                    ui.text(320., 45., 13., msg, INK);
                }
            }
            Screen::Songs => atlas::songs(self, ui, b),
            Screen::Guide => lobby::guide(self, ui, b),
            Screen::Results if self.journey => lobby::story_end(
                ui,
                b,
                self.time,
                zh,
                self.journey_score,
                self.save.journey_best,
            ),
            Screen::Results if self.save.planet == 0 => atlas::outcome(self, ui, b),
            Screen::Results => lobby::results(
                ui,
                b,
                id,
                self.time,
                zh,
                &self.session.run,
                best,
                self.session.demo,
            ),
            _ => {
                atlas::map(self, ui, b);
                match self.screen {
                    Screen::Settings => {
                        let delay = format!(
                            "<   {}   {:+} ms   >",
                            pick("Timing", "延迟"),
                            self.save.offset
                        );
                        let sound = if self.save.mute {
                            pick("Sound off", "声音关")
                        } else {
                            pick("Sound on", "声音开")
                        };
                        lobby::dialog(
                            ui,
                            pick("SETTINGS", "设置"),
                            &[
                                &delay,
                                sound,
                                pick("Language   EN", "语言   中文"),
                                pick("Done", "完成"),
                            ],
                            self.choice,
                            MINT,
                        );
                        if self.choice == 0 {
                            ui.rect(87., 388., 466., 33., 10., INK);
                            ui.fit_text(
                                320.,
                                394.,
                                18.,
                                450.,
                                pick(
                                    "Left / Right   adjust chart delay     A   reset",
                                    "左右调节谱面延迟    A  恢复默认",
                                ),
                                MILK,
                            );
                        }
                    }
                    Screen::Quit => lobby::dialog(
                        ui,
                        pick("LEAVE THE SHOW?", "退出游戏？"),
                        &[pick("Keep playing", "继续玩"), pick("Quit", "退出")],
                        self.choice,
                        CORAL,
                    ),
                    Screen::Error => lobby::dialog(
                        ui,
                        pick("CHECK AUDIO FILES", "请检查本地音乐"),
                        &[pick("A  Retry    B  Back", "A  重试    B  返回")],
                        0,
                        CORAL,
                    ),
                    _ => {}
                }
            }
        }
        if !self.journey
            && self.save.planet != 0
            && self.screen == Screen::Play
            && self.session.t
                > crate::arcade::ending(id, self.extra.as_ref().unwrap_or_else(|| &self.songs[i]))
        {
            let out = ((self.session.t
                - self
                    .extra
                    .as_ref()
                    .unwrap_or_else(|| &self.songs[i])
                    .duration
                + 0.60)
                / 0.60)
                .clamp(0., 1.);
            ui.tint(0xffe4b9, (232. * out * out) as u8);
        }
        if matches!(self.screen, Screen::Guide | Screen::Results | Screen::Play) && self.age < 0.32
        {
            let d = (1. - self.age / 0.32).powi(3);
            let clear = self.screen == Screen::Results && !self.journey && self.session.victory();
            ui.tint(
                if clear { 0xffe4b9 } else { 0x070a21 },
                (if clear { 238. } else { 180. } * d) as u8,
            );
        }
        tris
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn matter_guide_cycles_then_pins_until_reopened() {
        let mut app = App::new(true);
        app.save.choose_planet(1);
        app.save.remember(27);
        app.go(Screen::Songs);
        let tap = |a: &mut App, key| a.tick(&Pad::press(&[key]), 0.02, true);
        tap(&mut app, Key::A);
        let profile = serde_json::to_vec(&app.save).unwrap();
        assert_eq!(app.screen, Screen::Guide);
        app.tick(&Pad::default(), 0.4, true);
        for form in [1, 2, 3, 0, 1] {
            assert_eq!(app.matter_preview().0, form);
            app.tick(&Pad::default(), 2.6, true);
        }
        for (i, key) in [Key::Left, Key::Down, Key::Up, Key::Right]
            .into_iter()
            .enumerate()
        {
            let previous = app.matter_preview().0;
            tap(&mut app, key);
            assert_eq!(app.matter_preview(), (i, previous, 0.0));
            app.tick(&Pad::default(), 0.12, true);
            assert!((app.matter_preview().2 - 0.5).abs() < 0.001);
            app.tick(&Pad::default(), 3.0, true);
            assert_eq!(app.matter_preview(), (i, previous, 1.0));
            assert_eq!(app.screen, Screen::Guide);
        }
        assert_eq!(serde_json::to_vec(&app.save).unwrap(), profile);
        tap(&mut app, Key::B);
        assert_eq!(app.screen, Screen::Songs);
        tap(&mut app, Key::A);
        assert_eq!(app.matter_preview(), (1, 1, 1.));
        assert_eq!(app.save.album, 27);
    }

    #[test]
    fn guide_reversals_keep_the_visible_shape() {
        let mut app = App::new(true);
        app.save.choose_planet(1);
        app.go(Screen::Guide);
        app.tick(&Pad::default(), 2.68, true);
        let (form, previous, blend) = app.matter_preview();
        assert_eq!((form, previous), (2, 1));
        assert!(blend > 0. && blend < 0.5);
        app.tick(&Pad::press(&[Key::Down]), 0., true);
        let (form, previous, reversed) = app.matter_preview();
        assert_eq!((form, previous), (1, 2));
        assert!((blend + reversed - 1.).abs() < 0.001);
        app.tick(&Pad::default(), 0.1, true);
        assert_eq!(app.matter_preview(), (1, 2, 1.));
    }

    #[test]
    fn guide_directions_only_affect_matter_and_preserve_launch_controls() {
        let mut app = App::new(true);
        for mode in [0, 2, 3] {
            app.save.choose_planet(mode);
            app.go(Screen::Guide);
            app.tick(&Pad::press(&[Key::Right]), 0.02, true);
            assert_eq!(app.guide_form, None);
            assert_eq!(app.screen, Screen::Guide);
        }
        app.save.choose_planet(1);
        for key in [Key::A, Key::Start, Key::Y] {
            app.go(Screen::Guide);
            app.tick(&Pad::press(&[Key::Up]), 0.02, true);
            app.tick(&Pad::press(&[key]), 0.02, true);
            assert_eq!(app.screen, Screen::Play);
            assert_eq!(app.session.id, Track::Matter);
            assert_eq!(app.session.demo, key == Key::Y);
        }
    }

    #[test]
    fn rehearsal_has_real_inputs_but_cannot_score_or_change_the_saved_song() {
        let mut app = App::new(true);
        for mode in [0, 3] {
            app.save.choose_planet(mode);
            let saved = serde_json::to_vec(&app.save).unwrap();
            app.go(Screen::Guide);
            app.tick(&Pad::press(&[Key::X]), 0.02, true);
            assert!(app.practice.active);
            for (a, b) in [(Key::L1, Key::R1), (Key::Left, Key::A)] {
                app.tick(&Pad::press(&[a, b]), 0.53, true);
                assert_eq!(app.screen, Screen::Guide);
                assert_eq!(
                    app.practice
                        .lights(app.age)
                        .iter()
                        .filter(|p| **p > 0.99)
                        .count(),
                    2
                );
            }
            assert_eq!(saved, serde_json::to_vec(&app.save).unwrap());
            app.tick(&Pad::press(&[Key::Start]), 0.02, true);
            assert_eq!(app.screen, Screen::Play);
            assert_eq!(app.session.run.score, 0);
            assert!(!app.practice.active);
            app.go(Screen::Guide);
            app.tick(&Pad::press(&[Key::X]), 0.02, true);
            app.tick(&Pad::press(&[Key::B]), 0.02, true);
            assert_eq!(app.screen, Screen::Songs);
            assert!(!app.practice.active);
        }
    }
    #[test]
    fn glider_banks_then_levels_and_starts_on_the_original_lane() {
        let mut app = App::new(true);
        app.save.choose_planet(2);
        app.go(Screen::Guide);
        for key in [Key::Left, Key::Right] {
            app.tick(&Pad::press(&[key]), 0.06, true);
            let bank = app.practice.bank;
            assert!(if key == Key::Left {
                bank < -0.5
            } else {
                bank > 0.5
            });
            app.tick(&Pad::default(), 0.55, true);
            assert!(app.practice.bank.abs() < 0.01);
        }
        app.tick(&Pad::press(&[Key::A]), 0.02, true);
        assert_eq!(app.screen, Screen::Play);
        assert_eq!(app.session.id, Track::Spectrum);
    }

    #[test]
    fn chosen_mode_stays_when_changing_songs() {
        let mut a = App::new(true);
        let tap = |a: &mut App, k| a.tick(&Pad::press(&[k]), 0.015, true);
        tap(&mut a, Key::Right);
        assert_eq!((a.save.planet, a.save.album), (1, 0));
        tap(&mut a, Key::A);
        a.tick(&Pad::default(), 0.74, true);
        assert_eq!(a.screen, Screen::Songs);
        tap(&mut a, Key::Right);
        tap(&mut a, Key::Down);
        assert_eq!((a.save.planet, a.save.album), (1, 27));
        tap(&mut a, Key::Y);
        assert_eq!(a.save.album, 27);
        tap(&mut a, Key::A);
        tap(&mut a, Key::A);
        assert_eq!(a.screen, Screen::Play);
        assert_eq!(a.session.id, Track::Matter);
        assert!(a.extra.is_some());
        tap(&mut a, Key::Start);
        tap(&mut a, Key::Up);
        tap(&mut a, Key::A);
        assert_eq!(a.screen, Screen::Songs);
        tap(&mut a, Key::B);
        tap(&mut a, Key::Left);
        tap(&mut a, Key::Right);
        assert_eq!((a.save.planet, a.save.album), (1, 27));
    }
    #[test]
    fn held_inputs_never_skip_planets_but_scroll_song_lists() {
        let mut a = App::new(true);
        let mut pad = Pad::default();
        for idx in 0..12 {
            let mut k = gizlet_device_input::Frame::default();
            k.mapped.buttons[Key::Right as usize] = true;
            k.presses[Key::Right as usize] = idx == 0;
            pad.poll(k);
            a.tick(&pad, 0.1, true);
        }
        assert_eq!(a.save.planet, 1);
        a.tick(&Pad::press(&[Key::A]), 0.02, true);
        a.tick(&Pad::default(), 0.75, true);
        for idx in 0..7 {
            let mut k = gizlet_device_input::Frame::default();
            k.mapped.buttons[Key::Up as usize] = true;
            k.presses[Key::Up as usize] = idx == 0;
            pad.poll(k);
            a.tick(&pad, 0.1, true);
        }
        assert_eq!(a.save.album, 24);
    }
    #[test]
    fn legacy_scores_follow_the_original_pair() {
        let mut a: Save = serde_json::from_str(
            r#"{"album":1,"system":0,"best":[13,1000,22],"duel_best":[456,789]}"#,
        )
        .unwrap();
        a.restore();
        assert_eq!((a.planet, a.album), (2, 1));
        assert_eq!(a.record(2, 1), 1000);
        assert_eq!(a.record(0, 1), 789);
        a.remember(17);
        a.high_score(2300);
        assert_eq!(a.record(2, 17), 2300);
        assert_eq!(a.record(1, 17), 0);
    }
    #[test]
    fn lanterns_play_to_dawn_and_never_replace_a_solo_score() {
        let mut app = App::new(true);
        let blank = Pad::default();
        let start = Pad::press(&[Key::Start]);
        app.save.best = [800, 200, 900];
        app.tick(&start, 0.016, true);
        assert_eq!(app.screen, Screen::Film);
        app.tick(&blank, 0.01, false);
        assert_eq!(app.screen, Screen::Hold);
        app.tick(&Pad::press(&[Key::A]), 0.01, true);
        let mut chapters = vec![];
        let mut songs = vec![];
        let mut sent = false;
        for _ in 0..30000 {
            match app.screen {
                Screen::Film => {
                    if chapters.last() != Some(&app.scene) {
                        chapters.push(app.scene);
                    }
                    if app.scene == Scene::Dawn && app.audio.t > 4.2 && !sent {
                        app.tick(&Pad::press(&[Key::A]), 0.016, true);
                        assert!(app.sent.is_some());
                        sent = true;
                    }
                }
                Screen::Play => {
                    if songs.last() != Some(&app.id()) {
                        songs.push(app.id());
                    }
                }
                Screen::Results => break,
                _ => panic!("Unexpected state {:?}", app.screen),
            }
            app.tick(&blank, 1. / 60., true);
        }
        assert!(sent);
        assert_eq!(app.screen, Screen::Results);
        assert_eq!(chapters, REEL);
        assert_eq!(songs, TRACKS);
        assert_eq!(app.save.best, [800, 200, 900]);
        app.tick(&start, 0.016, true);
        app.tick(&start, 0.016, true);
        assert_eq!(app.screen, Screen::Play);
        app.tick(&start, 0.016, true);
        app.tick(&Pad::press(&[Key::Up]), 0.016, true);
        app.tick(&Pad::press(&[Key::A]), 0.016, true);
        assert!(!app.journey);
        assert_eq!(app.screen, Screen::Home);
    }
}
