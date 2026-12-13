use crate::film::{self, Scene, REEL};
use crate::{arcade::Session, game::*, lobby, sound::Audio, stage::Batch, ui::*};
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
    pub journey_best: u32,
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
        s.album = s.album.min(2);
        s.offset = s.offset.clamp(-200, 200);
        s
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
    Play,
    Pause,
    Results,
    Film,
    Hold,
    Settings,
    Quit,
    Error,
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
        let save = if capture {
            Save::default()
        } else {
            Save::load()
        };
        let session = Session::new(TRACKS[save.album], &songs[save.album], false);
        let audio = Audio::new(capture);
        audio.mute(save.mute);
        Self {
            songs,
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
        TRACKS[self.save.album]
    }
    fn go(&mut self, s: Screen) {
        self.screen = s;
        self.age = 0.;
        self.choice = 0;
    }
    fn home(&mut self) {
        self.journey = false;
        self.audio.stop(true);
        self.audio.sfx(13);
        self.go(Screen::Home);
    }
    fn play(&mut self, demo: bool) {
        self.assisted = false;
        let id = self.id();
        self.session = Session::new(id, &self.songs[self.save.album], demo);
        if let Err(e) = self.audio.start(id) {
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
        self.journey = true;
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
        self.audio.sfx(if run.energy > 0. { 14 } else { 8 });
        if !self.session.demo {
            let slot = &mut self.save.best[self.save.album];
            *slot = (*slot).max(run.score);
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
        if matches!(self.screen, Screen::Home | Screen::Settings | Screen::Guide)
            && (self.time * 4.).floor() != ((self.time - dt) * 4.).floor()
        {
            self.audio.update_menu();
        }
        let a = p.hit(Key::A);
        let b = p.hit(Key::B);
        let start = p.hit(Key::Start);
        match self.screen {
            Screen::Home => {
                if p.hit(Key::Select) {
                    self.save.zh = !self.save.zh;
                    self.audio.sfx(13);
                    self.save.write();
                }
                if b {
                    self.go(Screen::Quit);
                } else if p.hit(Key::X) {
                    self.go(Screen::Settings);
                } else if start {
                    self.start_story();
                } else if a {
                    self.save.write();
                    self.audio.sfx(13);
                    self.go(Screen::Guide);
                } else {
                    let step = if p.hit(Key::L1) {
                        -1
                    } else if p.hit(Key::R1) {
                        1
                    } else {
                        dir(p)
                    };
                    if step != 0 {
                        self.save.album = (self.save.album as isize + step).rem_euclid(3) as usize;
                        self.age = 0.;
                        self.audio.sfx(13);
                    }
                }
            }
            Screen::Guide => {
                if b {
                    self.home();
                } else if a || start || p.hit(Key::Y) {
                    self.play(p.hit(Key::Y));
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
                let song = &self.songs[self.save.album];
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
                    self.home()
                }
            }
            Screen::Results => {
                if b {
                    self.home();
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
        let best = self.save.best[i];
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
                tris = self.session.render(&self.songs[i], zh, b, ui);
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
            Screen::Guide => lobby::guide(ui, b, id, self.time, zh),
            Screen::Results if self.journey => lobby::story_end(
                ui,
                b,
                self.time,
                zh,
                self.journey_score,
                self.save.journey_best,
            ),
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
                lobby::home(
                    ui,
                    b,
                    id,
                    self.time,
                    self.age,
                    zh,
                    best,
                    self.songs[i].duration,
                );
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
            && self.screen == Screen::Play
            && self.session.t > crate::arcade::closing(id)
        {
            let out = ((self.session.t - self.songs[i].duration + 0.60) / 0.60).clamp(0., 1.);
            ui.tint(0xffe4b9, (232. * out * out) as u8);
        }
        if matches!(
            self.screen,
            Screen::Home | Screen::Guide | Screen::Results | Screen::Play
        ) && self.age < 0.32
        {
            let d = (1. - self.age / 0.32).powi(3);
            let clear =
                self.screen == Screen::Results && !self.journey && self.session.run.energy > 0.;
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
