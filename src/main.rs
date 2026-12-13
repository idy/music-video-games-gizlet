//! STEM Music Battle · 科学音乐对战
mod app;
mod arcade;
mod atlas;
mod battle;
mod film;
mod game;
mod hud;
mod library;
mod lobby;
mod matter;
mod penguin;
mod prelude;
mod sound;
mod spectrum;
mod stage;
mod ui;
use crate::{
    app::{App, Screen},
    arcade::Session,
    game::{Pad, TRACKS},
    stage::Batch,
    ui::Ui,
};
use raylib_sys as r;
use std::ffi::CString;
const DEVICE: bool = cfg!(all(target_os = "linux", feature = "gizlet-os"));
const WEB: bool = cfg!(target_os = "emscripten");

#[cfg(target_os = "emscripten")]
unsafe extern "C" {
    fn pulse_screen_pixels(axis: i32) -> i32;
    fn pulse_active() -> i32;
    fn pulse_state(
        name: *const std::ffi::c_char,
        t: f32,
        score: u32,
        cursor: usize,
        system: usize,
        album: usize,
        preview: i32,
        preview_track: i32,
        paused: i32,
        preview_time: f32,
        choice: usize,
        offset: i32,
        mode: usize,
        sorted: i32,
        stars: usize,
    );
}
fn viewport() -> (i32, i32) {
    #[cfg(target_os = "emscripten")]
    unsafe {
        return (pulse_screen_pixels(0), pulse_screen_pixels(1));
    }
    #[cfg(not(target_os = "emscripten"))]
    {
        if DEVICE {
            return (0, 0);
        }
        std::env::var("PULSE_SIZE")
            .ok()
            .and_then(|size| {
                let (w, h) = size.split_once('x')?;
                Some((w.parse().ok()?, h.parse().ok()?))
            })
            .unwrap_or((1024, 768))
    }
}
fn front() -> bool {
    #[cfg(target_os = "emscripten")]
    unsafe {
        return pulse_active() != 0;
    }
    #[cfg(not(target_os = "emscripten"))]
    unsafe {
        r::IsWindowFocused()
    }
}
fn snap(name: &str, target: r::RenderTexture2D) {
    unsafe {
        r::rlDrawRenderBatchActive();
        r::EndTextureMode();
        let mut img = r::LoadImageFromTexture(target.texture);
        r::ImageFlipVertical(&mut img);
        r::ImageFormat(
            &mut img,
            r::PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8 as i32,
        );
        let c = CString::new(name).unwrap();
        assert!(r::ExportImage(img, c.as_ptr()), "capture {name}");
        r::UnloadImage(img);
    }
}
fn captures(app: &mut App, b: &mut Batch, ui: &mut Ui, requests: &str) {
    let out = std::env::var("PULSE_OUT").unwrap_or_else(|_| "dist".to_string());
    std::fs::create_dir_all(&out).unwrap();
    // Render at the exact requested size even when it exceeds a laptop screen.
    let (w, h) = (ui.w as i32, ui.h as i32);
    let target = unsafe { r::LoadRenderTexture(w, h) };
    assert!(unsafe { r::IsRenderTextureValid(target) });
    for request in requests.split(',') {
        let mut parts = request.split('-');
        let mode = parts.next().unwrap();
        let step = parts
            .next()
            .and_then(|n| n.parse::<usize>().ok())
            .unwrap_or(0);
        let id = TRACKS.iter().position(|tr| tr.id() == mode);
        let custom = matches!(
            mode,
            "system"
                | "battle"
                | "battleintro"
                | "victory"
                | "approach"
                | "songs"
                | "easy"
                | "custom"
                | "how"
        );
        let planet = if custom {
            std::env::var("PULSE_PLANET")
                .ok()
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(0)
        } else if mode == "home" {
            step.min(3)
        } else {
            id.unwrap_or(step.min(2)) + 1
        };
        let index = if custom {
            std::env::var("PULSE_TRACK")
                .ok()
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(library::DEFAULT_PICKS[planet])
        } else {
            library::DEFAULT_PICKS[planet]
        };
        app.save.planet = planet;
        app.save.album = index;
        app.save.system = library::system_of(index);
        app.save.zh = request.ends_with("-zh");
        app.sorted = mode == "easy";
        app.time = 0.41;
        app.age = if mode == "how" && planet == 1 {
            // how-0..3 sample settled forms, how-4..7 their midpoints.
            let cycle = ((step % 4 + 3) % 4) as f32 * 2.6;
            cycle + if step >= 4 { 4. * 2.6 + 0.12 } else { 0.9 }
        } else if mode == "approach" {
            step as f32 / 60.
        } else {
            2.
        };
        let song = library::arrangement(planet, index).unwrap();
        app.session = if planet == 0 {
            Session::duel(&song, index, true)
        } else {
            Session::new(app.id(), &song, true)
        };
        app.extra = Some(song);
        let scene = film::REEL.into_iter().find(|s| s.name() == mode);
        app.screen = match mode {
            _ if scene.is_some() => Screen::Film,
            "home" | "system" => Screen::Home,
            "approach" => Screen::Warp,
            "battle" | "custom" => Screen::Play,
            "songs" | "easy" => Screen::Songs,
            "battleintro" | "how" => Screen::Guide,
            "victory" => Screen::Results,
            "guide" => Screen::Guide,
            "settings" => Screen::Settings,
            "pause" => Screen::Pause,
            "results" => Screen::Results,
            "icon" | "cover" => Screen::Home,
            _ if id.is_some() => Screen::Play,
            _ => panic!("Unknown capture: {mode}"),
        };
        let song = app
            .extra
            .as_ref()
            .unwrap_or_else(|| &app.songs[app.save.album]);
        if id.is_some()
            || matches!(mode, "battle" | "custom")
            || matches!(app.screen, Screen::Pause | Screen::Results)
        {
            let to = if id.is_some() || matches!(mode, "battle" | "custom") {
                step as f32 / 60.
            } else if app.screen == Screen::Pause {
                12.
            } else {
                song.duration
            };
            app.session.seek_replay(song, to, app.save.zh);
        }
        ui.begin(Some(target), None);
        if let Some(scene) = scene {
            film::draw(b, ui, scene, step as f32 / 60., app.save.zh, Some(6.7));
        } else if mode == "icon" || mode == "cover" {
            atlas::cover(b, ui, mode == "icon");
        } else if app.screen == Screen::Play {
            let n = app.session.render(song, app.save.zh, b, ui);
            println!(
                "{}   {} triangles   {} pts",
                request, n, app.session.run.score
            );
        } else {
            app.draw(ui, b);
        }
        snap(&format!("{out}/{request}.png"), target);
        unsafe {
            r::EndDrawing();
        }
    }
    unsafe {
        r::UnloadRenderTexture(target);
    }
}
fn main() {
    if let Some(path) = std::env::var_os("GIZLET_APP_DIR") {
        let _ = std::env::set_current_dir(path);
    }
    let handheld = DEVICE || (!WEB && std::env::var_os("PULSE_HANDHELD").is_some());
    let soak = std::env::var_os("PULSE_SOAK").is_some();
    let capture = std::env::var("PULSE_CAPTURE").ok();
    let bench = std::env::var("PULSE_BENCH")
        .ok()
        .and_then(|s| s.parse::<usize>().ok())
        .filter(|n| *n >= 30);
    let frames = std::env::var("PULSE_FRAMES")
        .ok()
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(usize::MAX);
    let mut batch = unsafe {
        r::SetTraceLogLevel(4);
        let mut flags = 0;
        if !DEVICE && !WEB {
            if capture.is_some() || bench.is_some() || soak {
                flags |= r::ConfigFlags::FLAG_WINDOW_HIDDEN as u32;
            } else {
                flags |= r::ConfigFlags::FLAG_WINDOW_RESIZABLE as u32
                    | r::ConfigFlags::FLAG_WINDOW_HIGHDPI as u32;
            }
            if !handheld && std::env::var_os("PULSE_NO_MSAA").is_none() {
                flags |= r::ConfigFlags::FLAG_MSAA_4X_HINT as u32;
            }
        }
        r::SetConfigFlags(flags);
        let (w, h) = if capture.is_some() && !DEVICE {
            (640, 480)
        } else {
            viewport()
        };
        r::InitWindow(w, h, c"STEM Music Battle".as_ptr());
        assert!(
            r::IsWindowReady() && r::rlGetShaderIdDefault() != 0,
            "Display unavailable"
        );
        r::SetExitKey(0);
        if flags & r::ConfigFlags::FLAG_WINDOW_RESIZABLE as u32 != 0 {
            r::SetWindowMinSize(320, 240);
        }
        let mut p = Box::new(if handheld {
            r::rlLoadRenderBatch(24, 4096)
        } else {
            r::rlLoadRenderBatch(10, 1024)
        });
        r::rlSetRenderBatchActive(p.as_mut());
        r::SetTargetFPS(if bench.is_some() || capture.is_some() {
            0
        } else {
            60
        });
        p
    };
    {
        let mut b = Batch::new();
        let mut ui = Ui::new(capture.as_ref().filter(|_| !DEVICE).map(|_| viewport()));
        if handheld {
            ui.handheld();
        }
        let mut app = App::new(capture.is_some());
        if let Some(list) = capture {
            captures(&mut app, &mut b, &mut ui, &list);
        } else if soak {
            full_set(&mut app, &mut b, &mut ui);
        } else if let Some(n) = bench {
            bench_run(n, &mut app, &mut b, &mut ui);
        } else {
            let mut pad = Pad::default();
            let mut input = gizlet_device_input::Input::default();
            #[cfg(target_os = "emscripten")]
            let mut size = viewport();
            let mut was_front = true;
            for _ in 0..frames {
                if app.quit || unsafe { r::WindowShouldClose() } {
                    break;
                }
                #[cfg(target_os = "emscripten")]
                {
                    let next = viewport();
                    if next != size {
                        unsafe { r::SetWindowSize(next.0, next.1) }
                        size = next;
                    }
                }
                ui.fit();
                let dt = unsafe { r::GetFrameTime() }.clamp(0.0001, 0.2);
                let focused = front();
                if focused != was_front {
                    app.audio.mute(!focused || app.save.mute);
                    was_front = focused;
                }
                pad.poll(input.read(unsafe { r::GetTime() }));
                app.tick(&pad, dt, focused);
                // Only the slow-spinning background of Songs is reusable.
                // Text, selection, playback, input and gameplay still tick every frame.
                let sky = (app.screen == Screen::Songs)
                    .then_some((app.save.planet, (app.time * 15.) as u32));
                ui.begin(None, sky);
                app.draw(&ui, &mut b);
                #[cfg(target_os = "emscripten")]
                unsafe {
                    let label = CString::new(format!("{:?}", app.screen)).unwrap();
                    pulse_state(
                        label.as_ptr(),
                        if matches!(app.screen, Screen::Film | Screen::Hold) {
                            app.audio.t
                        } else {
                            app.session.t
                        },
                        app.session.run.score,
                        app.audio.stats().0,
                        app.save.system,
                        app.save.album,
                        app.audio.auditioning().is_some() as i32,
                        app.audio.auditioning().map_or(-1, |(i, _)| i as i32),
                        app.audio.preview_paused() as i32,
                        app.preview_time(),
                        app.choice,
                        app.save.offset,
                        app.save.planet,
                        app.sorted as i32,
                        if matches!(app.screen, Screen::Songs | Screen::Guide) {
                            library::rating(app.save.planet, app.save.album).stars
                        } else {
                            0
                        },
                    );
                }
                unsafe {
                    r::EndDrawing();
                }
            }
        }
    }
    unsafe {
        r::rlSetRenderBatchActive(std::ptr::null_mut());
        r::rlUnloadRenderBatch(*batch.as_mut());
        r::CloseWindow();
    }
}
// Isolate frame submission cost. Use PULSE_SOAK for end-to-end measurements.
fn bench_run(n: usize, app: &mut App, b: &mut Batch, ui: &mut Ui) {
    app.audio.mute(true);
    for (i, id) in TRACKS.into_iter().enumerate() {
        let song = &app.songs[i];
        let mut sess = Session::new(id, song, true);
        let start = [60.0, 98.0, 106.5][i];
        sess.seek_replay(song, start, false);
        let mut times = vec![];
        let mut max = 0;
        app.audio.start(id).unwrap();
        for j in 0..n + 30 {
            let a = unsafe { r::GetTime() };
            sess.advance(start + j as f32 / 60., song, &Pad::default(), false);
            app.audio.step(1. / 60.).unwrap();
            if let Some(tone) = sess.run.sound {
                app.audio.sfx(tone);
            }
            ui.begin(None, None);
            max = max.max(sess.render(song, false, b, ui));
            unsafe {
                r::EndDrawing();
            }
            let elapsed = unsafe { r::GetTime() } - a;
            if j >= 30 {
                times.push(elapsed * 1000.);
            }
        }
        times.sort_by(f64::total_cmp);
        println!("{id:?} frames={n} p50={:.2}ms p95={:.2}ms p99={:.2}ms peak-tris={max} samples/underruns={:?}",times[n/2],times[n*95/100],times[n*99/100],app.audio.stats());
    }
}

// Exercise the real output callback, GPU and song clock together at normal
// speed. The music bus is silenced only after mixing, with no profile writes.
fn full_set(app: &mut App, b: &mut Batch, ui: &mut Ui) {
    app.audio.mute(true);
    for (i, id) in TRACKS.into_iter().enumerate() {
        let song = &app.songs[i];
        let mut sess = Session::new(id, song, true);
        let mut times = Vec::with_capacity(12000);
        let mut max = 0;
        app.audio.start(id).expect("soundtrack");
        let started = unsafe { r::GetTime() };
        let mut last = started;
        let mut errors = vec![];
        while sess.t < song.duration {
            let now = unsafe { r::GetTime() };
            let t = app.audio.step((now - last) as f32).unwrap();
            if t > 0.3 {
                errors.push(((now - started) - t as f64).abs() * 1000.);
            }
            last = now;
            sess.advance(t, song, &Pad::default(), false);
            if let Some(tone) = sess.run.sound {
                app.audio.sfx(tone);
            }
            ui.begin(None, None);
            max = max.max(sess.render(song, false, b, ui));
            unsafe {
                r::EndDrawing();
            }
            times.push((unsafe { r::GetTime() } - now) * 1000.);
            if times.len() % 1800 == 0 {
                println!(
                    "{id:?} t={:.2} hits={} misses={} callbacks={:?}",
                    sess.t,
                    sess.run.combo,
                    sess.run.misses,
                    app.audio.stats()
                );
            }
            assert!(now - started < song.duration as f64 + 15., "audio stalled");
        }
        times.sort_by(f64::total_cmp);
        errors.sort_by(f64::total_cmp);
        let n = times.len();
        let (cursor, drops) = app.audio.stats();
        println!("{id:?} frames={n} p50={:.2}ms p95={:.2}ms p99={:.2}ms peak-tris={max} samples={cursor} underruns={drops} drift-p95={:.2}ms perfect={} misses={}",times[n/2],times[n*95/100],times[n*99/100],errors[errors.len()*95/100],sess.run.perfect,sess.run.misses);
        assert!(!app.audio.silent && cursor > 0 && sess.run.energy > 0.);
        app.audio.stop(false);
    }
}
