//! The game feeds a small PCM queue from the packaged Opus files. The audio
//! callback owns the cursor, so a late video frame cannot change the tempo.
use crate::game::Track;
use opus_pure::{OggOpusReader, OggPacket, OpusDecoder, Trim, MAX_PACKET_SAMPLES};
use raylib_sys as rl;
use std::{
    collections::VecDeque,
    f32::consts::TAU,
    fs::File,
    io::BufReader,
    sync::{Mutex, OnceLock},
};

const RATE: usize = 48000;
const QUEUE: usize = RATE / 3;
struct Source {
    reader: OggOpusReader<BufReader<File>>,
    decoder: OpusDecoder,
    trim: Trim,
    packet: OggPacket,
    buf: Vec<f32>,
    ended: bool,
    layers: Vec<Layer>,
    frame: usize,
}
impl Source {
    fn open(id: Track) -> Result<Self, String> {
        let (start, impact, tail) = match id {
            Track::Matter => (71., 15.55, 113.64),
            Track::Spectrum => (123., 17.85, 147.4),
            Track::Penguin => (94., 12.8, 129.73),
        };
        let layers = vec![
            Layer::new(
                id.id(),
                start,
                impact,
                if id == Track::Penguin { 0.51 } else { 0.29 },
            )?,
            Layer::new(&format!("{}-sky", id.id()), tail, 1.38, 0.36)?,
        ];
        Self::file(&format!("audio/{}", id.id()), layers)
    }
    fn file(name: &str, layers: Vec<Layer>) -> Result<Self, String> {
        let file = File::open(format!("assets/{name}.ogg")).map_err(|e| e.to_string())?;
        let reader =
            OggOpusReader::new(BufReader::with_capacity(65536, file)).map_err(|e| e.to_string())?;
        if reader.head().channel_count != 2 {
            return Err("Stereo required".into());
        }
        let decoder = reader
            .head()
            .decoder(RATE as i32)
            .map_err(|e| e.to_string())?;
        let trim = Trim::new(reader.head(), RATE as i32, 2).map_err(|e| e.to_string())?;
        Ok(Self {
            reader,
            decoder,
            trim,
            packet: OggPacket::default(),
            buf: vec![0.; 2 * MAX_PACKET_SAMPLES],
            ended: false,
            layers,
            frame: 0,
        })
    }
    fn next(&mut self) -> opus_pure::Result<&[f32]> {
        if !self.reader.read_packet_into(&mut self.packet)? {
            self.ended = true;
            return Ok(&[]);
        }
        let n = self
            .decoder
            .decode(&self.packet.data, MAX_PACKET_SAMPLES, &mut self.buf)?;
        let range = self.trim.keep_range(&self.packet, n * 2);
        let out = &mut self.buf[range];
        for layer in &self.layers {
            layer.mix(self.frame, out);
        }
        self.frame += out.len() / 2;
        Ok(out)
    }
}

// The front edge is a short, filtered click. A falling fundamental gives
// weight to a landing, a quieter fifth and octave carry the pitched tail.
fn voice(kind: usize, bank: usize) -> Vec<f32> {
    let timbre = [0.7937005, 1.3348398, 0.6674199][bank];
    let pitch = [293.665, 369.994, 440., 587.33][kind % 4] * timbre;
    let mut seed = 43137u32;
    let mut last = 0.;
    let length = match kind {
        4..=7 => 0.39,
        8 => 0.28,
        9..=12 => 0.12,
        14 => 0.72,
        _ => 0.22,
    };
    (0..(RATE as f32 * length) as usize)
        .map(|i| {
            let t = i as f32 / RATE as f32;
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let noise = seed as f32 / 2147483648. - 1.;
            let snap = noise - last;
            last = noise;
            let tone = |f: f32, decay: f32| (TAU * f * t).sin() * (-decay * t).exp();
            let thump =
                |f: f32| (TAU * (f * t + 1.7 * (1. - (-60. * t).exp()))).sin() * (-27. * t).exp();
            let s = match kind {
                8 => {
                    0.26 * thump(61.)
                        + 0.095 * noise * (-27. * t).exp()
                        + 0.13 * tone(138. - t * 125., 12.)
                }
                9..=12 => {
                    0.1 * tone(pitch * 1.5, 34.)
                        + 0.06 * tone(pitch * 2.25, 40.)
                        + 0.03 * noise * (-88. * t).exp()
                }
                13 => 0.12 * tone(659., 25.) + 0.05 * tone(987.77, 25.),
                14 => [293.66, 369.99, 440., 587.33, 880.]
                    .iter()
                    .enumerate()
                    .map(|(j, hz)| {
                        let x = t - j as f32 * 0.064;
                        if x < 0. {
                            0.
                        } else {
                            (TAU * hz * x).sin() * 0.13 * (-7. * x).exp()
                        }
                    })
                    .sum(),
                _ => {
                    let body = match bank {
                        0 => {
                            0.32 * thump(if kind.is_multiple_of(4) { 82. } else { 100. })
                                + 0.11 * tone(pitch * 0.5, 20.)
                        }
                        1 => 0.17 * thump(128.) + 0.12 * tone(pitch * 1.5, 20.),
                        _ => {
                            if kind % 4 == 2 {
                                0.23 * noise * (-38. * t).exp() + 0.18 * thump(169.)
                            } else {
                                0.30 * thump(82.)
                            }
                        }
                    };
                    body + 0.09 * snap * (-90. * t).exp()
                        + 0.13 * tone(pitch, 18.)
                        + if kind >= 4 {
                            0.09 * tone(2. * pitch, 10.) + 0.06 * tone(3. * pitch, 14.)
                        } else {
                            0.
                        }
                }
            };
            s * (t * 1900.).min(1.) * ((length - t) * 32.).min(1.)
        })
        .collect()
}
// Write compact mono stems at half the output rate. Resample in the
// producer so the audio callback does no file or decoder work.
fn pcm(name: &str) -> Result<Vec<f32>, String> {
    let bytes = std::fs::read(format!("assets/score/{name}.pcm")).map_err(|e| e.to_string())?;
    let mut v = Vec::with_capacity(bytes.len());
    let mut prev = 0.;
    for pair in bytes.as_chunks::<2>().0 {
        let x = i16::from_le_bytes(*pair) as f32 / 32768.;
        v.push((prev + x) * 0.5);
        v.push(x);
        prev = x;
    }
    Ok(v)
}
struct Layer {
    start: usize,
    data: Vec<f32>,
    impact: f32,
    duck: f32,
}
impl Layer {
    fn new(name: &str, start: f32, impact: f32, duck: f32) -> Result<Self, String> {
        Ok(Self {
            start: (start * RATE as f32) as usize,
            data: pcm(name)?,
            impact,
            duck,
        })
    }
    fn mix(&self, cursor: usize, out: &mut [f32]) {
        if cursor + out.len() / 2 <= self.start || cursor >= self.start + self.data.len() {
            return;
        }
        let start = self.start.saturating_sub(cursor);
        for (i, p) in out
            .as_chunks_mut::<2>()
            .0
            .iter_mut()
            .enumerate()
            .skip(start)
        {
            let j = cursor + i - self.start;
            let Some(&left) = self.data.get(j) else { break };
            let t = j as f32 / RATE as f32;
            let before = (t / 1.6).clamp(0., 1.) * ((self.impact - t) / 0.75).clamp(0., 1.);
            let swell = 1. - self.duck * before;
            let tail = self.data[j.saturating_sub(503)];
            p[0] = p[0] * swell + left + tail * 0.12;
            p[1] = p[1] * swell + left - tail * 0.12;
        }
    }
}
struct Mixer {
    data: VecDeque<f32>,
    cursor: usize,
    paused: bool,
    music: bool,
    menu: bool,
    muted: bool,
    sounds: Vec<Vec<f32>>,
    sfx: [Option<(usize, usize)>; 8],
    slot: usize,
    theme: Vec<f32>,
    theme_t: usize,
    underruns: usize,
    eof: bool,
}
impl Mixer {
    fn new() -> Self {
        Self {
            data: VecDeque::with_capacity((QUEUE + MAX_PACKET_SAMPLES) * 2),
            cursor: 0,
            paused: false,
            music: false,
            menu: !other_audio(),
            muted: false,
            sounds: (0..45).map(|i| voice(i % 15, i / 15)).collect(),
            sfx: [None; 8],
            slot: 0,
            theme: pcm("theme").expect("packaged theme"),
            theme_t: 0,
            underruns: 0,
            eof: false,
        }
    }
    fn fill(&mut self, buf: &mut [f32]) {
        let play = self.music && !self.paused;
        let n = (buf.len() / 2).min(self.data.len() / 2);
        if play {
            self.cursor += n;
            if n < buf.len() / 2 && !self.eof {
                self.underruns += 1;
            }
        }
        for pair in buf.as_chunks_mut::<2>().0 {
            if play {
                pair[0] = self.data.pop_front().unwrap_or(0.) * 0.72;
                pair[1] = self.data.pop_front().unwrap_or(0.) * 0.72;
            } else if self.menu {
                pair.fill(self.theme[self.theme_t]);
                self.theme_t = (self.theme_t + 1) % self.theme.len();
            } else {
                pair.fill(0.);
            }
        }
        for v in &mut self.sfx {
            if let Some((bank, start)) = *v {
                let src = &self.sounds[bank][start..];
                let count = (buf.len() / 2).min(src.len());
                for (pair, x) in buf.as_chunks_mut::<2>().0.iter_mut().zip(src) {
                    pair[0] += x;
                    pair[1] += x;
                }
                *v = (count < src.len()).then_some((bank, start + count));
            }
        }
        if self.muted {
            buf.fill(0.);
        } else {
            for x in buf {
                *x = x.clamp(-0.995, 0.995);
            }
        }
    }
}
// Newer Gizlet OS images expose media focus on raylib. Resolve the symbol
// once at runtime to stay compatible with the original Runtime 1 library.
#[cfg(all(feature = "gizlet-os", target_os = "linux"))]
fn other_audio() -> bool {
    type Check = unsafe extern "C" fn() -> bool;
    static QUERY: OnceLock<Option<Check>> = OnceLock::new();
    let check = QUERY.get_or_init(|| unsafe {
        unsafe extern "C" {
            fn dlsym(
                handle: *mut std::ffi::c_void,
                symbol: *const std::ffi::c_char,
            ) -> *mut std::ffi::c_void;
        }
        let ptr = dlsym(std::ptr::null_mut(), c"GizletIsOtherAudioPlaying".as_ptr());
        if ptr.is_null() {
            None
        } else {
            Some(std::mem::transmute::<*mut std::ffi::c_void, Check>(ptr))
        }
    });
    check.is_some_and(|f| unsafe { f() })
}
#[cfg(not(all(feature = "gizlet-os", target_os = "linux")))]
fn other_audio() -> bool {
    false
}
static MIX: OnceLock<Mutex<Mixer>> = OnceLock::new();
fn bus() -> std::sync::MutexGuard<'static, Mixer> {
    MIX.get_or_init(|| Mutex::new(Mixer::new())).lock().unwrap()
}
unsafe extern "C" fn render_audio(raw: *mut std::ffi::c_void, n: u32) {
    let out = std::slice::from_raw_parts_mut(raw.cast::<f32>(), n as usize * 2);
    bus().fill(out);
}
pub struct Audio {
    stream: Option<rl::AudioStream>,
    src: Option<Box<Source>>,
    track: Track,
    pub t: f32,
    stuck: f32,
    previous: usize,
    pub silent: bool,
}
impl Audio {
    pub fn new(mute_device: bool) -> Self {
        let mut stream = None;
        if !mute_device {
            unsafe {
                drop(bus());
                rl::InitAudioDevice();
                if rl::IsAudioDeviceReady() {
                    rl::SetAudioStreamBufferSizeDefault(1024);
                    let s = rl::LoadAudioStream(RATE as u32, 32, 2);
                    if rl::IsAudioStreamValid(s) {
                        rl::SetAudioStreamCallback(s, Some(render_audio));
                        rl::PlayAudioStream(s);
                        stream = Some(s);
                    }
                }
            }
        }
        Self {
            stream,
            src: None,
            track: Track::Matter,
            t: 0.,
            stuck: 0.,
            previous: 0,
            silent: stream.is_none(),
        }
    }
    pub fn start(&mut self, track: Track) -> Result<(), String> {
        self.track = track;
        self.begin(Source::open(track)?)
    }
    pub fn cue_scene(&mut self, name: &str) -> Result<(), String> {
        self.begin(Source::file(&format!("score/{name}"), vec![])?)
    }
    fn begin(&mut self, source: Source) -> Result<(), String> {
        self.t = 0.;
        self.previous = 0;
        self.stuck = 0.;
        self.silent = self.stream.is_none();
        self.src = Some(Box::new(source));
        {
            let mut m = bus();
            m.music = false;
            m.menu = false;
            m.paused = false;
            m.cursor = 0;
            m.data.clear();
            m.underruns = 0;
            m.eof = false;
            m.sfx = [None; 8];
        }
        self.pump()?;
        bus().music = !self.silent;
        Ok(())
    }
    pub fn stop(&mut self, menu: bool) {
        self.src = None;
        let mut m = bus();
        m.music = false;
        m.menu = menu && !other_audio();
        m.data.clear();
        m.paused = false;
        m.sfx = [None; 8];
    }
    pub fn mute(&self, v: bool) {
        bus().muted = v;
    }
    pub fn update_menu(&self) {
        if self.stream.is_some() {
            let enabled = !other_audio();
            bus().menu = enabled;
        }
    }
    pub fn interrupted(&self) -> bool {
        self.stuck > 1.5
    }
    pub fn pause(&mut self, v: bool) {
        if !v {
            self.stuck = 0.;
            if let Some(s) = self.stream {
                unsafe {
                    if !rl::IsAudioStreamPlaying(s) {
                        rl::PlayAudioStream(s);
                    }
                }
            }
        }
        let mut m = bus();
        m.paused = v;
        if v {
            m.sfx = [None; 8];
        }
    }
    pub fn sfx(&self, id: u8) {
        let mut m = bus();
        let slot = m.slot;
        m.sfx[slot] = Some((self.track as usize * 15 + (id as usize).min(14), 0));
        m.slot = (slot + 1) % m.sfx.len();
    }
    fn pump(&mut self) -> Result<(), String> {
        let Some(src) = self.src.as_mut() else {
            return Ok(());
        };
        while !src.ended && bus().data.len() < QUEUE * 2 {
            // Packet decoding and all file I/O happen outside the mixer lock.
            let pcm = src.next().map_err(|e| e.to_string())?;
            bus().data.extend(pcm.iter().copied());
        }
        if src.ended {
            bus().eof = true;
        }
        Ok(())
    }
    pub fn step(&mut self, dt: f32) -> Result<f32, String> {
        if !self.silent {
            self.pump()?;
            let (cursor, ended) = {
                let m = bus();
                (m.cursor, m.eof && m.data.is_empty())
            };
            if self.previous != cursor {
                self.stuck = 0.;
            } else {
                self.stuck += dt;
            }
            self.previous = cursor;
            let pos = cursor as f32 / RATE as f32;
            if ended {
                self.t = pos + 0.05;
            } else if self.stuck > 1.5 {
                // A suspended device should not play out an inaudible song.
                // Keep the PCM queue intact until the player resumes.
                self.pause(true);
            } else {
                // Interpolate callbacks without ever pulling the chart far ahead of the speakers.
                let next = self.t + dt;
                self.t = if (next - pos).abs() > 0.052 {
                    pos
                } else {
                    next * 0.86 + pos * 0.14
                };
            }
        }
        if self.silent {
            self.t += dt;
        }
        Ok(self.t)
    }
    pub fn stats(&self) -> (usize, usize) {
        let m = bus();
        (m.cursor, m.underruns)
    }
}
impl Drop for Audio {
    fn drop(&mut self) {
        if let Some(s) = self.stream {
            unsafe {
                rl::StopAudioStream(s);
                rl::UnloadAudioStream(s);
                rl::CloseAudioDevice();
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_local_songs_decode_and_match() {
        for id in crate::game::TRACKS {
            let mut src = Source::open(id).unwrap();
            let (mut n, mut power) = (0, 0.);
            while !src.ended {
                let pcm = src.next().unwrap();
                n += pcm.len();
                power += pcm.iter().step_by(257).map(|x| x * x).sum::<f32>();
            }
            assert!(power > 1.);
            assert!((n as f32 / (2 * RATE) as f32 - id.load().duration).abs() < 0.0001);
        }
    }
    #[test]
    fn interludes_are_synchronized() {
        for (name, duration) in [("pier", 12), ("night", 10), ("snow", 12), ("dawn", 21)] {
            let mut src = Source::file(&format!("score/{name}"), vec![]).unwrap();
            while !src.ended {
                src.next().unwrap();
            }
            assert_eq!(src.frame, RATE * duration);
        }
    }
    #[test]
    fn mixer_pause_preserves_samples() {
        let mut m = Mixer::new();
        m.music = true;
        m.menu = false;
        m.data.extend([0.2, 0.3, 0.4, 0.5]);
        m.paused = true;
        let mut out = [0.; 2];
        m.fill(&mut out);
        assert_eq!(m.cursor, 0);
        assert_eq!(out, [0.; 2]);
        m.paused = false;
        m.fill(&mut out);
        assert_eq!(m.cursor, 1);
        assert!(out[0] > 0.1);
        assert!(out[1] > out[0]);
    }
}
