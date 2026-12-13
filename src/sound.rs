//! The game feeds a small PCM queue from the packaged Opus files. The audio
//! callback owns the cursor, so a late video frame cannot change the tempo.
#[cfg(not(target_os = "emscripten"))]
mod prefetch;
use crate::{
    game::{Song, Track, TRACKS},
    library::catalog,
};
use opus_pure::{OggOpusReader, OggPacket, OpusDecoder, Trim, MAX_PACKET_SAMPLES};
use raylib_sys as rl;
use std::{
    collections::VecDeque,
    f32::consts::TAU,
    fs::File,
    io::{BufReader, Cursor, Read},
    sync::{Arc, Mutex, OnceLock},
};

const RATE: usize = 48000;
const QUEUE: usize = RATE / 3;
type Clip = Arc<[u8]>;
struct Source {
    reader: OggOpusReader<BufReader<Box<dyn Read + Send>>>,
    decoder: OpusDecoder,
    trim: Trim,
    packet: OggPacket,
    buf: Vec<f32>,
    ended: bool,
    layers: Vec<Layer>,
    frame: usize,
}
impl Source {
    #[cfg(test)]
    fn open(id: Track) -> Result<Self, String> {
        Self::classic(id, None)
    }
    fn classic(id: Track, cached: Option<&Clip>) -> Result<Self, String> {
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
        if let Some(clip) = cached {
            Self::from_clip(clip, layers)
        } else {
            Self::file(&format!("audio/{}", id.id()), layers)
        }
    }
    // Auditions play the original recording without the cinematic stems.
    fn recording(index: usize) -> Result<Self, String> {
        Self::file(&Self::path(index), vec![])
    }
    fn path(index: usize) -> String {
        match TRACKS.get(index) {
            Some(track) => format!("audio/{}", track.id()),
            None => format!("tracks/{index:03}"),
        }
    }
    fn file(name: &str, layers: Vec<Layer>) -> Result<Self, String> {
        let file = File::open(format!("assets/{name}.ogg")).map_err(|e| e.to_string())?;
        Self::reader(Box::new(file), layers)
    }
    fn from_clip(clip: &Clip, layers: Vec<Layer>) -> Result<Self, String> {
        Self::reader(Box::new(Cursor::new(clip.clone())), layers)
    }
    fn reader(file: Box<dyn Read + Send>, layers: Vec<Layer>) -> Result<Self, String> {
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
// Only the selected song is decoded. The third value of a queued stereo
// frame is how much of the menu theme it replaces, so a second change in the
// middle of a crossfade also fades out the part of the first song still heard.
const CROSSFADE: usize = RATE / 8;
const FADE_OUT: usize = RATE / 2;

// Budget in stereo frames from one queue snapshot. The first draw needs
// only a crossfade of headroom. At 30–60 Hz, subsequent draws replenish
// normal consumption plus some spare capacity. Only a depleted queue can
// demand a longer burst. Never chase the callback while decoding.
fn refill_frames(queued: usize, elapsed: usize, limit: usize) -> usize {
    let elapsed = elapsed.min(RATE / 5);
    let budget = (elapsed + RATE / 100).clamp(RATE / 25, RATE / 12);
    let reserve = CROSSFADE.max(elapsed + RATE / 25);
    (queued + budget)
        .max(reserve)
        .min(limit)
        .saturating_sub(queued)
}

#[derive(Default)]
struct Preview {
    index: Option<usize>,
    frames: VecDeque<[f32; 3]>,
    played: usize,
    end: usize,
    paused: bool,
    eof: bool,
}

impl Preview {
    fn prepare(index: usize, src: &mut Source) -> Result<Self, String> {
        let song = catalog().tracks.get(index).ok_or("Unknown song")?;
        let mut preview = Self {
            index: Some(index),
            frames: VecDeque::with_capacity(QUEUE + MAX_PACKET_SAMPLES),
            // Catalog seconds are rounded. Use them for the progress bar and
            // fade, but let the decoder determine the exact last PCM frame.
            end: (song.seconds * RATE as f32).round() as usize,
            ..Self::default()
        };
        // Prime just enough for the crossfade, outside the mixer lock. The
        // previous audition or theme keeps playing during the first read.
        while !src.ended && preview.frames.len() < CROSSFADE {
            let pcm = src.next().map_err(|e| e.to_string())?;
            preview.append(pcm);
        }
        if preview.frames.is_empty() {
            return Err("Empty preview recording".into());
        }
        if src.ended {
            preview.finish_recording();
        }
        Ok(preview)
    }

    fn append(&mut self, pcm: &[f32]) {
        let first = self.played + self.frames.len();
        let stereo = pcm.as_chunks::<2>().0;
        // For most packets no gain calculation is needed. This producer
        // also runs under the mixer lock when extending an active preview.
        if first >= CROSSFADE && first + stereo.len() <= self.end.saturating_sub(FADE_OUT) {
            self.frames.extend(stereo.iter().map(|&[l, r]| [l, r, 1.]));
            return;
        }
        for (i, &[l, r]) in stereo.iter().enumerate() {
            let frame = first + i;
            let gain = (frame as f32 / CROSSFADE as f32)
                .min(self.end.saturating_sub(frame) as f32 / FADE_OUT as f32)
                .min(1.);
            self.frames.push_back([l * gain, r * gain, gain]);
        }
    }

    fn status(&self) -> Option<(usize, f32)> {
        Some((
            self.index?,
            (self.played as f32 / self.end.max(1) as f32).min(1.),
        ))
    }

    fn toggle(&mut self) {
        if self.index.is_none() {
            return;
        }
        self.paused = !self.paused;
        if !self.paused {
            // Resume from the same frame with a short ramp on both the
            // recording and any theme that was still audible when paused.
            let n = self.frames.len().min(RATE / 100);
            for (i, [l, r, gain]) in self.frames.iter_mut().take(n).enumerate() {
                let u = i as f32 / n as f32;
                *l *= u;
                *r *= u;
                *gain = 1. - (1. - *gain) * u;
            }
        }
    }

    // Cancelling or switching uses only the PCM already in the queue.
    fn release(&mut self) {
        if self.index.take().is_none() {
            return;
        }
        if self.paused {
            // Crossfade from silence. Never replay a paused song's tail.
            self.paused = false;
            self.frames.clear();
            self.frames.resize(CROSSFADE, [0., 0., 1.]);
        }
        self.frames.truncate(CROSSFADE);
        let n = self.frames.len();
        for (i, frame) in self.frames.iter_mut().enumerate() {
            let gain = (n - i) as f32 / n as f32;
            *frame = frame.map(|v| v * gain);
        }
        self.finish_recording();
    }

    fn finish_recording(&mut self) {
        self.end = self.played + self.frames.len();
        self.eof = true;
        if self.frames.is_empty() {
            self.index = None;
        }
    }

    fn replace(&mut self, mut incoming: Self) {
        self.release();
        for (new, old) in incoming.frames.iter_mut().zip(&self.frames) {
            for (value, prior) in new.iter_mut().zip(old) {
                *value += prior;
            }
        }
        *self = incoming;
    }

    fn clear(&mut self) {
        self.index = None;
        self.paused = false;
        self.frames.clear();
    }

    fn sample(&mut self, theme: f32) -> [f32; 2] {
        let Some([l, r, gain]) = self.frames.pop_front() else {
            // A late decoder frame must not bring the menu theme back.
            return if self.index.is_some() {
                [0.; 2]
            } else {
                [theme; 2]
            };
        };
        self.played += 1;
        if self.eof && self.frames.is_empty() {
            self.index = None;
        }
        let bed = theme * (1. - gain);
        [bed + l * 0.72, bed + r * 0.72]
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
    preview: Preview,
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
            preview: Preview::default(),
            underruns: 0,
            eof: false,
        }
    }
    fn fill(&mut self, buf: &mut [f32]) {
        if self.music && !self.paused {
            let n = (buf.len() / 2).min(self.data.len() / 2);
            self.cursor += n;
            if n < buf.len() / 2 && !self.eof {
                self.underruns += 1;
            }
            // Copy the two contiguous spans of the ring in bulk. Dropping
            // this drain advances the head without shifting the remainder.
            let samples = n * 2;
            let (a, b) = self.data.as_slices();
            let split = samples.min(a.len());
            buf[..split].copy_from_slice(&a[..split]);
            buf[split..samples].copy_from_slice(&b[..samples - split]);
            self.data.drain(..samples);
            for value in &mut buf[..samples] {
                *value *= 0.72;
            }
            buf[samples..].fill(0.);
        } else if self.menu && !self.preview.paused {
            for pair in buf.as_chunks_mut::<2>().0 {
                *pair = self.preview.sample(self.theme[self.theme_t]);
                self.theme_t += 1;
                if self.theme_t == self.theme.len() {
                    self.theme_t = 0;
                }
            }
        } else {
            buf.fill(0.);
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
struct Prepared {
    id: usize,
    source: Box<Source>,
    preview: Preview,
    chart: Option<Song>,
    clip: Option<Clip>,
}
impl Prepared {
    fn load(id: usize, cached: Option<Clip>, prefetch: bool) -> Result<Self, String> {
        // Keep only compressed bytes, never a whole song's decoded PCM.
        // Web assets already live in MEMFS and must not be copied again.
        let clip = if prefetch && cached.is_none() {
            let path = format!("assets/{}.ogg", Source::path(id));
            Some(Clip::from(std::fs::read(path).map_err(|e| e.to_string())?))
        } else {
            cached
        };
        let mut source = Box::new(match &clip {
            Some(bytes) => Source::from_clip(bytes, vec![])?,
            None => Source::recording(id)?,
        });
        let preview = Preview::prepare(id, &mut source)?;
        let chart = crate::library::chart(id).ok();
        Ok(Self {
            id,
            source,
            preview,
            chart,
            clip,
        })
    }
}
pub struct Audio {
    #[cfg(not(target_os = "emscripten"))]
    loader: Option<prefetch::Worker>,
    clip: Option<(usize, Clip)>,
    chart: Option<(usize, Song)>,
    stream: Option<rl::AudioStream>,
    src: Option<Box<Source>>,
    preview_source: Option<Box<Source>>,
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
            #[cfg(not(target_os = "emscripten"))]
            loader: if stream.is_some() {
                prefetch::Worker::new()
            } else {
                None
            },
            clip: None,
            chart: None,
            stream,
            src: None,
            preview_source: None,
            track: Track::Matter,
            t: 0.,
            stuck: 0.,
            previous: 0,
            silent: stream.is_none(),
        }
    }
    pub fn start(&mut self, track: Track) -> Result<(), String> {
        self.track = track;
        self.begin(Source::classic(track, self.cached(track as usize))?)
    }
    pub fn start_extra(&mut self, index: usize) -> Result<(), String> {
        if let Some(track) = TRACKS.get(index) {
            return self.start(*track);
        }
        self.track = Track::Matter;
        let source = match self.cached(index) {
            Some(bytes) => Source::from_clip(bytes, vec![])?,
            None => Source::recording(index)?,
        };
        self.begin(source)
    }
    fn cached(&self, id: usize) -> Option<&Clip> {
        self.clip
            .as_ref()
            .filter(|(i, _)| *i == id)
            .map(|(_, clip)| clip)
    }
    pub fn preview_beats(&self) -> &[f32] {
        self.chart.as_ref().map_or(&[], |(_, song)| &song.beats)
    }
    pub fn take_chart(&mut self, id: usize) -> Option<Song> {
        self.chart
            .take()
            .filter(|(i, _)| *i == id)
            .map(|(_, song)| song)
    }
    pub fn preview_loading(&self) -> bool {
        #[cfg(not(target_os = "emscripten"))]
        {
            self.loader.as_ref().is_some_and(prefetch::Worker::pending)
        }
        #[cfg(target_os = "emscripten")]
        {
            false
        }
    }
    fn cancel_loading(&mut self) {
        #[cfg(not(target_os = "emscripten"))]
        if let Some(worker) = &mut self.loader {
            worker.cancel();
        }
    }
    pub fn audition(&mut self, index: Option<usize>) {
        let Some(index) = index else {
            self.cancel_loading();
            self.preview_source = None;
            bus().preview.release();
            return;
        };
        if self.silent || other_audio() || bus().muted {
            self.cancel_loading();
            self.preview_source = None;
            bus().preview.clear();
            return;
        }
        #[cfg(not(target_os = "emscripten"))]
        {
            let clip = self.cached(index).cloned();
            if let Some(loader) = &mut self.loader {
                if loader.request(index, clip) {
                    return;
                }
                self.loader = None;
            }
        }
        self.install(Prepared::load(index, None, false));
    }
    fn install(&mut self, result: Result<Prepared, String>) {
        match result {
            Ok(track) => {
                if self.silent || other_audio() || bus().muted {
                    return;
                }
                self.clip = track.clip.map(|v| (track.id, v));
                self.chart = track.chart.map(|v| (track.id, v));
                self.preview_source = Some(track.source);
                let mut m = bus();
                m.menu = true;
                m.preview.replace(track.preview);
            }
            Err(err) => {
                eprintln!("Could not preview recording: {err}");
                self.audition(None);
            }
        }
    }
    pub fn auditioning(&self) -> Option<(usize, f32)> {
        self.preview_source.as_ref()?;
        bus().preview.status()
    }
    pub fn toggle_preview(&mut self) {
        if self.preview_source.is_some() {
            bus().preview.toggle();
        }
    }
    pub fn preview_paused(&self) -> bool {
        self.preview_source.is_some() && bus().preview.paused
    }
    pub fn pump_preview(&mut self, dt: f32) {
        #[cfg(not(target_os = "emscripten"))]
        if let Some(result) = self.loader.as_mut().and_then(prefetch::Worker::poll) {
            self.install(result);
        }
        let Some(src) = self.preview_source.as_mut() else {
            return;
        };
        let queued = {
            let m = bus();
            if m.preview.index.is_none() {
                drop(m);
                self.preview_source = None;
                return;
            }
            // prepare() already paid for the initial crossfade. Do not
            // decode another batch in that frame or while WebAudio waits.
            if m.preview.paused || m.preview.played == 0 || src.ended {
                return;
            }
            m.preview.frames.len()
        };
        let elapsed = (dt.clamp(0., 0.2) * RATE as f32) as usize;
        let ahead = (CROSSFADE + 3 * elapsed).min(QUEUE);
        let mut remaining = refill_frames(queued, elapsed, ahead);
        while !src.ended && remaining > 0 {
            let Ok(pcm) = src.next() else {
                eprintln!("Could not continue preview");
                self.audition(None);
                return;
            };
            remaining = remaining.saturating_sub(pcm.len() / 2);
            bus().preview.append(pcm);
        }
        if src.ended {
            bus().preview.finish_recording();
        }
    }
    pub fn cue_scene(&mut self, name: &str) -> Result<(), String> {
        self.begin(Source::file(&format!("score/{name}"), vec![])?)
    }
    fn begin(&mut self, source: Source) -> Result<(), String> {
        self.cancel_loading();
        self.preview_source = None;
        self.t = 0.;
        self.previous = 0;
        self.stuck = 0.;
        self.silent = self.stream.is_none();
        self.src = Some(Box::new(source));
        {
            let mut m = bus();
            m.music = false;
            m.preview.clear();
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
        self.cancel_loading();
        self.src = None;
        self.preview_source = None;
        let mut m = bus();
        m.preview.clear();
        m.music = false;
        m.menu = menu && !other_audio();
        m.data.clear();
        m.paused = false;
        m.sfx = [None; 8];
    }
    pub fn mute(&self, v: bool) {
        let mut m = bus();
        m.muted = v;
        if v {
            m.preview.clear();
        }
    }
    pub fn update_menu(&self) {
        if self.stream.is_some() {
            let enabled = !other_audio();
            let mut m = bus();
            m.menu = enabled;
            if !enabled {
                m.preview.clear();
            }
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
        self.play_voice(self.track, id);
    }
    pub fn guide_hit(&self, track: Track, lane: usize) {
        self.play_voice(track, lane as u8);
    }
    fn play_voice(&self, track: Track, id: u8) {
        let mut m = bus();
        let slot = m.slot;
        m.sfx[slot] = Some((track as usize * 15 + (id as usize).min(14), 0));
        m.slot = (slot + 1) % m.sfx.len();
    }
    fn pump(&mut self) -> Result<(), String> {
        let Some(src) = self.src.as_mut() else {
            return Ok(());
        };
        if src.ended {
            return Ok(());
        }
        let mut remaining = {
            let m = bus();
            refill_frames(
                m.data.len() / 2,
                m.cursor.saturating_sub(self.previous),
                QUEUE,
            )
        };
        while !src.ended && remaining > 0 {
            // Packet decoding and all file I/O happen outside the mixer lock.
            let pcm = src.next().map_err(|e| e.to_string())?;
            remaining = remaining.saturating_sub(pcm.len() / 2);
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
    #[ignore = "full library decode"]
    fn full_catalog_decode() {
        let count = catalog().tracks.len();
        assert_eq!(count - TRACKS.len(), 144);
        let workers = std::thread::available_parallelism().map_or(1, |n| n.get().min(4));
        std::thread::scope(|scope| {
            for worker in 0..workers {
                scope.spawn(move || {
                    for i in (TRACKS.len() + worker..count).step_by(workers) {
                        let path = format!("assets/tracks/{i:03}.json");
                        let file = File::open(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
                        let chart: serde_json::Value =
                            serde_json::from_reader(BufReader::new(file))
                                .unwrap_or_else(|e| panic!("{path}: {e}"));
                        let duration = chart["duration"].as_f64().expect("numeric chart duration");
                        let mut src =
                            Source::recording(i).unwrap_or_else(|e| panic!("track {i}: {e}"));
                        let mut energy = [0.0_f64; 2];
                        let mut frames = 0;
                        while !src.ended {
                            let pcm = src
                                .next()
                                .unwrap_or_else(|e| panic!("track {i} at frame {frames}: {e}"));
                            let (stereo, tail) = pcm.as_chunks::<2>();
                            assert!(tail.is_empty(), "track {i}: incomplete stereo frame");
                            frames += stereo.len();
                            for &[l, r] in stereo {
                                energy[0] += f64::from(l).powi(2);
                                energy[1] += f64::from(r).powi(2);
                            }
                        }
                        assert_eq!(frames, src.frame, "track {i}: PCM cursor drift");
                        let seconds = frames as f64 / RATE as f64;
                        assert!(
                            (seconds - duration).abs() < 0.0001,
                            "track {i}: decoded {seconds} s after trimming, chart {duration} s"
                        );
                        // Any non-finite sample propagates through the sum of squares.
                        for (channel, power) in energy.into_iter().enumerate() {
                            assert!(
                                power.is_finite() && power > frames as f64 * 1e-8,
                                "track {i}, channel {channel}: silent or non-finite PCM ({power})"
                            );
                        }
                    }
                });
            }
        });
    }

    #[test]
    fn every_catalog_recording_primes_a_stereo_preview() {
        let entries = &catalog().tracks;
        assert!(!entries.is_empty());
        for (i, entry) in entries.iter().enumerate() {
            let mut src = Source::recording(i).unwrap_or_else(|e| panic!("track {i}: {e}"));
            let p = Preview::prepare(i, &mut src).unwrap_or_else(|e| panic!("track {i}: {e}"));
            assert_eq!(p.index, Some(i));
            assert_eq!(p.end, (entry.seconds * RATE as f32).round() as usize);
            assert_eq!(p.frames.len(), src.frame);
            assert!((CROSSFADE..=CROSSFADE + MAX_PACKET_SAMPLES).contains(&src.frame));
        }
    }

    fn tone(index: usize, value: f32) -> Preview {
        let mut p = Preview {
            index: Some(index),
            end: RATE * 120,
            ..Preview::default()
        };
        p.append(&vec![value; CROSSFADE * 6]);
        p
    }

    #[test]
    fn switching_and_canceling_auditions_crossfade_without_moving_the_game_clock() {
        let mut m = Mixer::new();
        m.menu = true;
        m.theme = vec![0.125];
        m.preview.replace(tone(1, 0.5));
        let mut samples = vec![0.; CROSSFADE * 2];
        m.fill(&mut samples);
        assert_eq!(samples[0], 0.125);
        assert!((samples[CROSSFADE] - (0.125 + 0.36) * 0.5).abs() < 0.001);
        assert_eq!(m.preview.played, CROSSFADE);
        m.preview.replace(tone(2, -0.5));
        assert_eq!(m.preview.index, Some(2));
        assert_eq!(m.preview.played, 0);
        m.fill(&mut samples);
        assert!((samples[0] - 0.36).abs() < 0.001);
        assert!(samples[CROSSFADE].abs() < 0.001);
        let last = samples.last().copied().unwrap();
        assert!((last + 0.36).abs() < 0.001);
        m.preview.release();
        assert_eq!(m.preview.index, None);
        m.fill(&mut samples);
        assert!((samples[0] - last).abs() < 0.001);
        assert!((samples.last().unwrap() - 0.125).abs() < 0.001);
        assert_eq!(m.cursor, 0);
        assert_eq!(m.underruns, 0);
    }

    #[test]
    fn pausing_holds_both_clocks_and_resumes_from_the_same_pcm_frame() {
        let mut m = Mixer::new();
        m.menu = true;
        m.preview.replace(tone(3, 0.5));
        let mut block = vec![0.; CROSSFADE * 2];
        m.fill(&mut block);
        m.preview.toggle();
        let before = (m.preview.status(), m.preview.frames.len(), m.theme_t);
        assert!(before.0.is_some());
        assert!(m.preview.paused);
        m.fill(&mut block);
        assert!(block.iter().all(|x| *x == 0.));
        assert_eq!(
            before,
            (m.preview.status(), m.preview.frames.len(), m.theme_t)
        );
        m.preview.toggle();
        assert!(!m.preview.paused);
        m.fill(&mut block);
        assert_eq!(block[0], 0.);
        assert!((block[CROSSFADE] - 0.36).abs() < 0.001);
        assert_eq!(m.preview.played, 2 * CROSSFADE);
    }

    #[test]
    fn replacing_a_paused_planet_starts_audibly_from_silence() {
        let mut p = tone(1, 0.6);
        for _ in 0..CROSSFADE {
            p.sample(0.1);
        }
        p.toggle();
        p.replace(tone(2, -0.6));
        assert!(!p.paused);
        assert_eq!(p.status(), Some((2, 0.)));
        assert_eq!(p.sample(0.1), [0.; 2]);
        for _ in 1..CROSSFADE {
            assert!(p.sample(0.1)[0] < 0.);
        }
        assert!((p.sample(0.1)[0] + 0.432).abs() < 0.001);
    }

    #[test]
    fn planet_music_uses_the_whole_trimmed_recording_then_returns_to_theme() {
        let mut src = Source::recording(3).unwrap();
        let mut p = Preview::prepare(3, &mut src).unwrap();
        while !src.ended {
            if p.frames.len() < CROSSFADE {
                p.append(src.next().unwrap());
            } else {
                for _ in 0..1024 {
                    p.sample(0.1);
                }
            }
        }
        p.finish_recording();
        assert!(p.played > 14 * RATE);
        assert_eq!(p.status().unwrap().0, 3);
        assert_eq!(p.end, src.frame);
        let mut last = [0.; 2];
        while p.index.is_some() {
            last = p.sample(0.1);
        }
        assert_eq!(p.played, src.frame);
        assert!((last[0] - 0.1).abs() < 0.001);
        assert_eq!(p.sample(0.1), [0.1; 2]);
        p.toggle();
        assert!(!p.paused);
    }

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
    fn short_prime_recovers_full_headroom_between_irregular_callbacks() {
        let mut src = Source::recording(3).unwrap();
        let mut queued = 0;
        let mut played = 0;
        let mut packets = 0;
        // A callback may not run during a draw, or it may run several
        // times. Include a 192 ms stall after the queue reaches full size.
        for draw in 0..120 {
            let consumed = if draw == 50 {
                9216
            } else {
                [0, 1024, 1024, 2048, 1024, 4096][draw % 6]
            };
            assert!(queued >= consumed, "underrun at draw {draw}");
            played += consumed;
            queued -= consumed;
            let mut wanted = refill_frames(queued, consumed, QUEUE);
            while wanted > 0 {
                let n = src.next().unwrap().len() / 2;
                assert!(!src.ended);
                packets += 1;
                queued += n;
                wanted = wanted.saturating_sub(n);
            }
            assert_eq!(src.frame, played + queued);
            assert!((CROSSFADE..QUEUE + MAX_PACKET_SAMPLES).contains(&queued));
            if draw == 0 {
                assert!(queued < QUEUE / 2);
                println!("initial buffer: {packets} packets, {queued} stereo frames");
            }
            if draw == 49 || draw == 119 {
                assert!(queued >= QUEUE);
            }
        }
    }

    #[test]
    fn wrapped_stereo_queue_counts_only_consumed_pcm() {
        let mut m = Mixer::new();
        m.music = true;
        m.menu = false;
        m.data = VecDeque::with_capacity(8);
        m.data.extend([0., 0., 0., 0., 0.1, 0.2]);
        m.data.drain(..4);
        m.data.extend([0.3, 0.4, 0.5, 0.6, 0.7, 0.8]);
        assert!(!m.data.as_slices().1.is_empty());
        let mut out = [1.; 10];
        m.fill(&mut out);
        for (i, sample) in out[..8].iter().enumerate() {
            assert!((*sample - 0.072 * (i + 1) as f32).abs() < 0.00001);
        }
        assert_eq!(&out[8..], &[0., 0.]);
        assert_eq!((m.cursor, m.underruns), (4, 1));
        m.eof = true;
        m.fill(&mut out);
        assert_eq!((m.cursor, m.underruns), (4, 1));
        assert_eq!(out, [0.; 10]);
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
