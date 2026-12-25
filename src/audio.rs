//! Mixes sound effects and music. Music comes from the player's own `music` folder
//! when a matching file is there, then from the game's music pulled out by the
//! extractor, otherwise from the small tunes written for this project.
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufReader, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub struct Clip {
    pub s: Vec<i16>,
    pub ch: usize,
    pub rate: u32,
    /// Where the sound loops (in frames), as its bank says; such a sound
    /// plays on until it is stopped.
    pub lp: Option<(usize, usize)>,
    /// How loud the bank plays it (1.0 = as recorded).
    pub vol: f32,
}

impl Clip {
    pub fn load(p: &Path) -> Option<Clip> {
        let p = crate::games::resolve(p);
        let b = std::fs::read(&p).ok()?;
        let (ch, rate, at, len) = wav_info(&b)?;
        let s: Vec<i16> = b[at..at + len].chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]])).collect();
        let (mut lp, mut vol) = (None, 1.0);
        if let (Some(dir), Some(stem)) = (p.parent(), p.file_stem().and_then(|s| s.to_str())) {
            if let Some(&(a, e, v)) = extras(dir).get(stem) {
                vol = v;
                let frames = s.len() / ch.max(1);
                if e > a && e <= frames {
                    lp = Some((a, e));
                }
            }
        }
        Some(Clip { s, ch, rate, lp, vol })
    }
}

/// `se/extras.csv`: each sound's loop points and volume, read once.
fn extras(dir: &Path) -> &'static HashMap<String, (usize, usize, f32)> {
    static ALL: std::sync::OnceLock<std::sync::Mutex<HashMap<PathBuf, &'static HashMap<String, (usize, usize, f32)>>>> = std::sync::OnceLock::new();
    let mut all = ALL.get_or_init(Default::default).lock().unwrap();
    all.entry(dir.to_path_buf()).or_insert_with(|| {
        let t = std::fs::read_to_string(dir.join("extras.csv")).unwrap_or_default();
        let m = crate::extract::csv(&t)
            .into_iter()
            .filter_map(|r| {
                let n = |k: &str| r.get(k).and_then(|v| v.parse::<f64>().ok());
                Some((r.get("sound")?.clone(), (n("loop_start")? as usize, n("loop_end")? as usize, n("volume").unwrap_or(1.0) as f32)))
            })
            .collect();
        Box::leak(Box::new(m))
    })
}

fn wav_info(b: &[u8]) -> Option<(usize, u32, usize, usize)> {
    if b.get(..4)? != b"RIFF" {
        return None;
    }
    let (mut p, mut f) = (12, None);
    while p + 8 <= b.len() {
        let n = u32::from_le_bytes(b[p + 4..p + 8].try_into().ok()?) as usize;
        match &b[p..p + 4] {
            b"fmt " => {
                let c = u16::from_le_bytes([b[p + 10], b[p + 11]]) as usize;
                let r = u32::from_le_bytes(b[p + 12..p + 16].try_into().ok()?);
                if u16::from_le_bytes([b[p + 22], b[p + 23]]) != 16 || c == 0 || c > 2 {
                    return None;
                }
                f = Some((c, r));
            }
            b"data" => return f.map(|(c, r)| (c, r, p + 8, n.min(b.len() - p - 8) & !1)),
            _ => {}
        }
        p += 8 + n + (n & 1);
    }
    None
}

struct Voice {
    clip: Arc<Clip>,
    pos: u64,
    step: u64,
    looped: bool,
    tag: i32,
    id: i32,
    fade: f32,
    gain: f32,
}

pub trait Source: Send {
    /// Next stereo sample, or None at the end.
    fn next(&mut self) -> Option<(f32, f32)>;
}

pub struct Mixer {
    pub rate: u32,
    voices: Vec<Voice>,
    music: Option<Box<dyn Source>>,
    pub music_id: i32,
    old: Option<(Box<dyn Source>, i32)>,
    gain: f32,
    target: f32,
    rate_g: f32,
    stop_at_zero: bool,
    pub paused: bool,
    pub vol_bgm: f32,
    pub vol_se: f32,
    /// Samples of the current tune heard so far (scenes timed to the music).
    pub played: u64,
    /// Sounds with this tag hold still (PauseEnvSe).
    pub hold: Option<i32>,
    /// The tune's speed (FFV's PitchBGM and BGMテンポアップ): samples are
    /// skipped or repeated, so it goes higher as it goes faster.
    pub music_pitch: f32,
    music_acc: f32,
    old_pitch: f32,
    music_last: (f32, f32),
}

impl Mixer {
    pub fn new(rate: u32) -> Mixer {
        Mixer { rate, voices: vec![], music: None, music_id: 0, old: None, gain: 1.0, target: 1.0, rate_g: 0.0, stop_at_zero: false, paused: false, vol_bgm: 0.5 * crate::game::BGM_FULL, vol_se: 0.5 * crate::game::SE_FULL, played: 0, hold: None, music_pitch: 1.0, music_acc: 0.0, old_pitch: 1.0, music_last: (0.0, 0.0) }
    }
    pub fn play(&mut self, clip: Arc<Clip>, id: i32, tag: i32, looped: bool) {
        let step = ((clip.rate as u64) << 16) / self.rate as u64;
        // Full: the oldest one-off sound gives way; sounds that go round
        // (a place's wind) keep playing.
        if self.voices.len() >= 12 {
            let k = self.voices.iter().position(|v| !v.looped).unwrap_or(0);
            self.voices.remove(k);
        }
        let (looped, gain) = (looped || clip.lp.is_some(), clip.vol);
        self.voices.push(Voice { clip, pos: 0, step, looped, tag, id, fade: 0.0, gain });
    }
    pub fn stop_se(&mut self, tag: i32, secs: f32) {
        let f = 1.0 / (secs.max(0.02) * self.rate as f32);
        self.voices.iter_mut().filter(|v| v.tag == tag).for_each(|v| v.fade = f);
    }
    /// Plays the sounds with this tag at a pitch (FFV's PitchEnvSe 0.5:
    /// the place's sound an octave lower).
    pub fn pitch_se(&mut self, tag: i32, pitch: f32) {
        let rate = self.rate as u64;
        for v in self.voices.iter_mut().filter(|v| v.tag == tag) {
            v.step = ((((v.clip.rate as u64) << 16) / rate) as f32 * pitch.max(0.05)) as u64;
        }
    }
    pub fn se_busy(&self, id: i32) -> bool {
        self.voices.iter().any(|v| !v.looped && (id == 0 || v.id == id))
    }
    pub fn start_music(&mut self, src: Option<Box<dyn Source>>, id: i32, fade: f32) {
        self.music = src;
        self.music_id = id;
        self.played = 0;
        self.paused = false;
        self.music_pitch = 1.0;
        self.stop_at_zero = false;
        self.gain = if fade > 0.0 { 0.0 } else { 1.0 };
        self.fade_to(1.0, fade);
    }
    /// Keeps the current tune's place so it can carry on after a battle.
    pub fn push(&mut self) {
        if let Some(m) = self.music.take() {
            self.old = Some((m, self.music_id));
            self.old_pitch = self.music_pitch;
        }
        self.music_id = 0;
    }
    pub fn pop(&mut self) -> bool {
        let Some((m, id)) = self.old.take() else { return false };
        self.start_music(Some(m), id, 0.6);
        self.music_pitch = self.old_pitch;
        true
    }
    pub fn fade_to(&mut self, v: f32, secs: f32) {
        self.target = v;
        self.rate_g = 1.0 / (secs.max(0.01) * self.rate as f32);
    }
    pub fn stop_music(&mut self, secs: f32) {
        self.fade_to(0.0, secs);
        self.stop_at_zero = true;
        self.music_id = 0;
    }
    pub fn music_done(&self) -> bool {
        self.music.is_none()
    }
    pub fn mix(&mut self, out: &mut [i16]) {
        for f in out.chunks_exact_mut(2) {
            let (mut l, mut r) = (0.0, 0.0);
            if self.gain != self.target {
                let d = self.target - self.gain;
                self.gain += d.clamp(-self.rate_g, self.rate_g);
                if self.gain <= 0.0 && self.stop_at_zero {
                    self.music = None;
                }
            }
            if !self.paused {
                if self.music_id != 0 {
                    self.played += 1;
                }
                if let Some(m) = &mut self.music {
                    // At a speed other than 1, as many of the tune's samples
                    // go by as the speed says, the last one heard.
                    self.music_acc += self.music_pitch.clamp(0.1, 4.0);
                    let mut end = false;
                    while self.music_acc >= 1.0 {
                        self.music_acc -= 1.0;
                        match m.next() {
                            Some(x) => self.music_last = x,
                            None => {
                                end = true;
                                break;
                            }
                        }
                    }
                    if end {
                        self.music = None;
                    } else {
                        let g = self.gain * self.vol_bgm;
                        l = self.music_last.0 * g;
                        r = self.music_last.1 * g;
                    }
                }
            }
            for v in self.voices.iter_mut() {
                if Some(v.tag) == self.hold {
                    continue;
                }
                if let (true, Some((a, e))) = (v.looped, v.clip.lp) {
                    if (v.pos >> 16) as usize >= e {
                        v.pos = (a as u64) << 16 | (v.pos & 0xffff);
                    }
                }
                let i = (v.pos >> 16) as usize * v.clip.ch;
                if i + v.clip.ch > v.clip.s.len() {
                    if v.looped && !v.clip.s.is_empty() {
                        v.pos = 0;
                    } else {
                        v.gain = -1.0;
                    }
                    continue;
                }
                let g = v.gain * self.vol_se;
                l += v.clip.s[i] as f32 * g;
                r += v.clip.s[i + v.clip.ch - 1] as f32 * g;
                v.pos += v.step;
                v.gain -= v.fade;
            }
            self.voices.retain(|v| v.gain > 0.0);
            f[0] = l.clamp(-32768.0, 32767.0) as i16;
            f[1] = r.clamp(-32768.0, 32767.0) as i16;
        }
    }
}

// ---- the player's own files

/// Finds a file for a track: the full name (BGM_FF1_07), or a name that begins or
/// ends with the track number (07 - Town.ogg, ff1-7.pcm).
pub fn own_file(dir: &Path, track: u32) -> Option<PathBuf> {
    let mut best = None;
    for e in std::fs::read_dir(dir).ok()?.flatten() {
        let p = e.path();
        let ext = p.extension()?.to_string_lossy().to_lowercase();
        if !["ogg", "wav", "pcm"].contains(&ext.as_str()) {
            continue;
        }
        let s = p.file_stem()?.to_string_lossy().to_lowercase();
        if s == format!("bgm_ff1_{track:02}") || s == format!("swav_bgm_ff1_{track:02}") {
            return Some(p);
        }
        let lead: String = s.chars().take_while(|c| c.is_ascii_digit()).collect();
        let tail: String = s.chars().rev().take_while(|c| c.is_ascii_digit()).collect::<Vec<_>>().into_iter().rev().collect();
        if lead.parse() == Ok(track) || lead.is_empty() && tail.parse() == Ok(track) {
            best = Some(p);
        }
    }
    best
}

pub fn open_file(p: &Path, rate: u32, looped: bool) -> Option<Box<dyn Source>> {
    let ext = p.extension()?.to_string_lossy().to_lowercase();
    if ext == "ogg" {
        let r = lewton::inside_ogg::OggStreamReader::new(BufReader::new(File::open(p).ok()?)).ok()?;
        let step = r.ident_hdr.audio_sample_rate as f32 / rate as f32;
        return Some(Box::new(Ogg { ch: r.ident_hdr.audio_channels as usize, r, buf: vec![], i: 0.0, step, looped }));
    }
    let mut f = BufReader::with_capacity(1 << 16, File::open(p).ok()?);
    let mut head = vec![0; 4096];
    let n = f.read(&mut head).ok()?;
    head.truncate(n);
    let size = f.get_ref().metadata().ok()?.len();
    // MSU-1 tracks: "MSU1", the loop point in samples, then 44.1 kHz stereo
    let (ch, sr, at, end, lp) = if head.get(..4)? == b"MSU1" {
        (2, 44100, 8u64, size, u32::from_le_bytes(head.get(4..8)?.try_into().ok()?) as u64 * 4)
    } else {
        let mut h2 = head.clone();
        h2.resize(size.min(1 << 20) as usize, 0);
        let (c, r, a, _) = wav_info(&head).or_else(|| wav_info(&h2))?;
        (c, r, a as u64, size, 0)
    };
    f.seek(SeekFrom::Start(at)).ok()?;
    Some(Box::new(Raw { f, ch, at, end, pos: at, lp, step: sr as f32 / rate as f32, t: 1.0, cur: (0.0, 0.0), looped }))
}

struct Raw {
    f: BufReader<File>,
    ch: usize,
    at: u64,
    end: u64,
    pos: u64,
    lp: u64,
    step: f32,
    t: f32,
    cur: (f32, f32),
    looped: bool,
}
impl Source for Raw {
    fn next(&mut self) -> Option<(f32, f32)> {
        while self.t >= 1.0 {
            self.t -= 1.0;
            let n = self.ch as u64 * 2;
            if self.pos + n > self.end {
                if !self.looped || self.end < self.at + n {
                    return None;
                }
                self.pos = if self.at + self.lp + n < self.end { self.at + self.lp } else { self.at };
                self.f.seek(SeekFrom::Start(self.pos)).ok()?;
            }
            let mut b = [0u8; 4];
            self.f.read_exact(&mut b[..n as usize]).ok()?;
            self.pos += n;
            let a = i16::from_le_bytes([b[0], b[1]]) as f32;
            self.cur = (a, if self.ch == 2 { i16::from_le_bytes([b[2], b[3]]) as f32 } else { a });
        }
        self.t += self.step;
        Some(self.cur)
    }
}

struct Ogg {
    r: lewton::inside_ogg::OggStreamReader<BufReader<File>>,
    ch: usize,
    buf: Vec<i16>,
    i: f32,
    step: f32,
    looped: bool,
}
impl Source for Ogg {
    fn next(&mut self) -> Option<(f32, f32)> {
        while (self.i as usize + 1) * self.ch > self.buf.len() {
            self.i -= (self.buf.len() / self.ch) as f32;
            match self.r.read_dec_packet_itl().ok()? {
                Some(b) => self.buf = b,
                None if self.looped => {
                    self.r.seek_absgp_pg(0).ok()?;
                    self.buf.clear();
                    self.i = 0.0;
                }
                None => return None,
            }
        }
        let k = self.i as usize * self.ch;
        self.i += self.step;
        Some((self.buf[k] as f32, self.buf[k + (self.ch > 1) as usize] as f32))
    }
}

// ---- the game's own music, extracted from the player's copy

/// Opens `bgm/NN.hca` from the extracted data, looping as the game does.
pub fn game_track(data: &Path, track: &str, rate: u32, looped: bool) -> Option<Box<dyn Source>> {
    if track.is_empty() {
        return None;
    }
    let d = std::fs::read(data.join(format!("bgm/{track}.hca"))).ok()?;
    // Numbered rows may be written without the leading zero.
    let same = |v: &str| v == track || v.parse::<u32>().ok().zip(track.parse::<u32>().ok()).is_some_and(|(a, b)| a == b);
    let dec = crate::hca::Decoder::new(&d).ok()?;
    let (mut ls, mut le) = (0u64, 0u64);
    if let Ok(t) = std::fs::read_to_string(data.join("bgm/loops.csv")) {
        for r in crate::extract::csv(&t) {
            if r.get("track").is_some_and(|v| same(v)) {
                ls = r.get("loop_start").and_then(|v| v.parse().ok()).unwrap_or(0);
                le = r.get("loop_end").and_then(|v| v.parse().ok()).unwrap_or(0);
            }
        }
    }
    // A track without loop points plays once and ends (the FFVI prologue,
    // FFI's fanfares): the originals' own files carry no loop for them.
    let looped = looped && le > ls;
    let (delay, ch) = (dec.delay as u64, dec.ch);
    let end = (dec.frames as u64 * 1024).saturating_sub(dec.pad as u64);
    let (lp, end) = if looped && le > ls && delay + le <= end { (delay + ls, delay + le) } else { (delay, end) };
    let step = dec.rate as f64 / rate as f64;
    Some(Box::new(HcaMusic { d, dec, buf: vec![0.0; 1024 * ch], old: vec![0.0; 1024 * ch], have: usize::MAX, pos: delay as f64, start: delay, lp, end, step, looped }))
}

struct HcaMusic {
    d: Vec<u8>,
    dec: crate::hca::Decoder,
    buf: Vec<f32>,
    /// the frame before it
    old: Vec<f32>,
    /// which frame is in `buf`
    have: usize,
    /// read position, in source samples from the start of the stream
    pos: f64,
    start: u64,
    lp: u64,
    end: u64,
    step: f64,
    looped: bool,
}
impl HcaMusic {
    fn sample(&mut self, at: u64) -> Option<(f32, f32)> {
        let f = (at / 1024) as usize;
        let ch = self.dec.ch;
        let k = (at as usize % 1024) * ch;
        if f.wrapping_add(1) == self.have {
            return Some((self.old[k], self.old[k + ch - 1]));
        }
        if f != self.have {
            std::mem::swap(&mut self.buf, &mut self.old);
            if f != self.have.wrapping_add(1) {
                // a jump: run the frame before once so the overlap is right
                self.dec.reset();
                if f > 0 {
                    self.dec.frame(&self.d, f - 1, &mut self.old).ok()?;
                }
            }
            self.dec.frame(&self.d, f, &mut self.buf).ok()?;
            self.have = f;
        }
        Some((self.buf[k], self.buf[k + ch - 1]))
    }
}
impl Source for HcaMusic {
    fn next(&mut self) -> Option<(f32, f32)> {
        if self.pos + 1.0 >= self.end as f64 {
            if !self.looped || self.end <= self.lp + 1 {
                return None;
            }
            self.pos -= (self.end - self.lp) as f64;
            self.pos = self.pos.max(self.start as f64);
        }
        let i = self.pos as u64;
        let t = (self.pos - i as f64) as f32;
        let a = self.sample(i)?;
        let b = if i + 1 < self.end { self.sample(i + 1)? } else { self.sample(self.lp)? };
        self.pos += self.step;
        Some(((a.0 + (b.0 - a.0) * t) * 32767.0, (a.1 + (b.1 - a.1) * t) * 32767.0))
    }
}

// ---- tunes written for this project

struct Part {
    notes: Vec<(u32, u32, f32)>,
    i: usize,
    ph: f32,
    kind: u8,
}
struct Synth {
    parts: Vec<Part>,
    t: u32,
    len: u32,
    looped: bool,
    rate: f32,
    noise: u32,
}

fn parse(s: &str, tempo: f32, rate: f32) -> (Vec<(u32, u32, f32)>, u32) {
    let whole = 240.0 / tempo * rate;
    let b: Vec<char> = s.chars().collect();
    let (mut i, mut oct, mut len, mut t) = (0, 4i32, 8.0f32, 0.0f32);
    let mut v = vec![];
    let num = |i: &mut usize| {
        let mut n = 0;
        while *i < b.len() && b[*i].is_ascii_digit() {
            n = n * 10 + b[*i] as u32 - 48;
            *i += 1;
        }
        n
    };
    while i < b.len() {
        let c = b[i];
        i += 1;
        match c {
            'o' => oct = num(&mut i) as i32,
            'l' => len = num(&mut i) as f32,
            '<' => oct -= 1,
            '>' => oct += 1,
            'a'..='g' | 'r' | 'x' | 'y' | 'z' => {
                let mut k = match c {
                    'c' => 0,
                    'd' => 2,
                    'e' => 4,
                    'f' => 5,
                    'g' => 7,
                    'a' => 9,
                    _ => 11,
                };
                if i < b.len() && (b[i] == '+' || b[i] == '-') {
                    k += if b[i] == '+' { 1 } else { -1 };
                    i += 1;
                }
                let n = num(&mut i);
                let mut d = 1.0 / if n > 0 { n as f32 } else { len };
                if i < b.len() && b[i] == '.' {
                    d *= 1.5;
                    i += 1;
                }
                let f = match c {
                    'r' => 0.0,
                    'x' => 1.0, // drum
                    'y' => 2.0, // snare
                    'z' => 3.0, // hat
                    _ => 440.0 * 2f32.powf((oct * 12 + k - 57) as f32 / 12.0),
                };
                let e = t + d * whole;
                if f > 0.0 {
                    v.push((t as u32, e as u32, f));
                }
                t = e;
            }
            _ => {}
        }
    }
    (v, t as u32)
}

pub fn tune(track: u32, rate: u32, looped: bool) -> Option<Box<dyn Source>> {
    let name = match track {
        1 | 2 => "title",
        3 | 30 => "castle",
        4 => "world",
        5 | 8 | 29 => "calm",
        7 => "town",
        6 | 10 => "cave",
        9 => "sail",
        11 | 14 | 15 => "deep",
        12 => "calm",
        13 => "sky",
        16 => "battle",
        17 => "win",
        18 => "sad",
        19 => "rest",
        20..=28 => "gain",
        31..=33 => "boss",
        34 => "deep",
        _ => return None,
    };
    let (_, tempo, ps) = TUNES.iter().find(|t| t.0 == name)?;
    let mut parts = vec![];
    let mut len = 0;
    for (k, p) in ps.iter().enumerate() {
        let (one, n) = parse(p, *tempo, rate as f32);
        len = len.max(n);
        parts.push((one, n, k as u8));
    }
    let parts = parts
        .into_iter()
        .filter(|p| p.1 > 0)
        .map(|(one, n, kind)| {
            // short patterns repeat under the long ones
            let notes = (0..len.div_ceil(n)).flat_map(|r| one.iter().map(move |x| (x.0 + r * n, x.1 + r * n, x.2))).filter(|x| x.0 < len).collect();
            Part { notes, i: 0, ph: 0.0, kind }
        })
        .collect();
    let once = matches!(name, "rest" | "gain");
    Some(Box::new(Synth { parts, t: 0, len, looped: looped && !once, rate: rate as f32, noise: 1 }))
}

impl Source for Synth {
    fn next(&mut self) -> Option<(f32, f32)> {
        if self.t >= self.len {
            if !self.looped {
                return None;
            }
            self.t = 0;
            self.parts.iter_mut().for_each(|p| p.i = 0);
        }
        self.noise ^= self.noise << 13;
        self.noise ^= self.noise >> 17;
        self.noise ^= self.noise << 5;
        let nz = (self.noise & 0xffff) as f32 / 32768.0 - 1.0;
        let (mut l, mut r) = (0.0, 0.0);
        for p in self.parts.iter_mut() {
            while p.i < p.notes.len() && p.notes[p.i].1 <= self.t {
                p.i += 1;
            }
            let Some(&(a, b, f)) = p.notes.get(p.i) else { continue };
            if self.t < a {
                continue;
            }
            let age = (self.t - a) as f32 / self.rate;
            let left = (b - self.t) as f32 / self.rate;
            let edge = (age * 200.0).min(1.0) * (left * 80.0).min(1.0);
            if p.kind == 3 {
                let v = match f as i32 {
                    1 => (age * (90.0 - age * 200.0).max(30.0) * std::f32::consts::TAU).sin() * (-age * 18.0).exp() * 5200.0,
                    2 => nz * (-age * 22.0).exp() * 2600.0,
                    _ => nz * (-age * 70.0).exp() * 1100.0,
                };
                l += v;
                r += v;
                continue;
            }
            p.ph = (p.ph + f / self.rate).fract();
            let (w, g, pan) = match p.kind {
                0 => (if p.ph < 0.25 { 1.0 } else { -0.33 }, 3300.0 * (0.55 + 0.45 * (-age * 3.0).exp()), 0.56),
                1 => (if p.ph < 0.5 { 0.6 } else { -0.6 }, 2300.0 * (0.4 + 0.6 * (-age * 5.0).exp()), 0.36),
                _ => (4.0 * (p.ph - 0.5).abs() - 1.0, 5200.0, 0.5),
            };
            let v = w * g * edge;
            l += v * (1.0 - pan) * 2.0;
            r += v * pan * 2.0;
        }
        self.t += 1;
        Some((l, r))
    }
}

type Tune = (&'static str, f32, [&'static str; 4]);
#[rustfmt::skip]
const TUNES: [Tune; 15] = [
    ("title", 72.0, [
        "o5 l4 e-2 f g a-2 g f e-2 c d e-1 f2 g a- b-2 a- g f2 e- d c1",
        "o4 l8 c g > c < g a- > c e- c < f > c < a- f g > d < b g e- b- g e- f a- > c < a- g b > d < b c e- g e-",
        "o2 l2 c c f f g g c c e- e- a- a- g g < a- b-", ""]),
    ("castle", 104.0, [
        "o5 l8 g4. a b4 > d4 < c4. < b a2 > b4. > c d4 < b4 a4 g a g2 e4. f+ g4 b4 a4. g f+4 d4 e4 f+ g a4 c+4 d2. r4",
        "o4 l8 d g b g d g b g c e a e d f+ a f+ < b > e g e < b > e g e < a > c+ e c+ < a > d f+ d",
        "o2 l4 g g > d d < a a > d d < e e b b a a > d d", "l8 x z y z x z y z"]),
    ("world", 126.0, [
        "o5 l8 d4. a g4 f4 e4 f g a2 b-4. a g4 e4 f2 d4 r4 d4. f a4 > d4 c4 < b- a g2 a4. g f4 e4 d2. r4",
        "o4 l8 d a f a d a f a c g e g c g e g < b- > f d f < b- > f d f < a > e c+ e < a > e c+ e",
        "o2 l8 d4 d d a4 d4 c4 c c g4 c4 < b-4 b- b- > f4 < b-4 a4 a a > e4 < a4", "l8 x z z z y z z z x z x z y z z z"]),
    ("town", 92.0, [
        "o5 l8 e g4 e c4 d e f a4 f d2 e g4 > c < b4 a g a4 g f e2 c e4 g a4 g e d f4 a g2 f4 e d c4 e g > c2. r4",
        "o4 l8 c g e g d a f a < b > g d g c g e g < a > e c e < f > c < a > c < g > d < b > d c e g e",
        "o2 l4 c g d a < g > d c g < a > e < f > c < g > d c c", ""]),
    ("calm", 84.0, [
        "o5 l8 a4. f+ d4 e f+ g4. e c+2 f+4. a b4 a f+ e2. r4 d4. f+ a4 g f+ e4. g b2 a4 f+ d e4 c+4 d2. r4",
        "o4 l8 d f+ a f+ d f+ a f+ < a > c+ e c+ < a > c+ e c+ < b > d f+ d < b > d f+ d < g b > d < b a > c+ e c+",
        "o2 l2 d d < a a b b g a", ""]),
    ("cave", 96.0, [
        "o4 l8 e4 r g b-4 a4 r2 e4 r g+ b4 a+4 r2 > c4 < b a g4 e-4 f4 e r e-2 e1",
        "o3 l8 e b- e b- e b- e b- e b e b e a+ e a+ c g c g e- b- e- b- d- a- d- a- e b- e b-",
        "o2 l4 e r e r < b- r b- r > c r e- r d- r e r", "l8 x r z r r z y r"]),
    ("sail", 132.0, [
        "o5 l8 c4 e g4 e a4 g e2 d4 f a4 f g4 e c2 c4 e g4 > c < b4 a g4 f e4 f d4 e c2. r4",
        "o4 l8 c e g e c e g e d f a f < g b > d < b a > c e c < f a > c < a g b > d < b c e g e",
        "o2 l4 c g c g d a < g > d < a > e < f > c < g > d c g", "l8 x z y z x x y z"]),
    ("sky", 148.0, [
        "o5 l8 a > c+ e4 c+ < b a4 b > c+ d4 < b4 a4 f+ a > c+4 < a f+ e2. r4 a b > c+4 e c+ d4 < b a g+4 a b > c+4 < b4 a2. r4",
        "o4 l16 a e c+ e a e c+ e b f+ d f+ b f+ d f+ a f+ c+ f+ a f+ c+ f+ g+ e < b > e g+ e < b > e",
        "o2 l8 a a > e < a b b > f+ < b f+ f+ > c+ < f+ e e b e", "l8 x z y z x z y x"]),
    ("deep", 88.0, [
        "o4 l8 c4 d- r f+2 e4 e- r c2 c4 d- r g2 f+4 e- d- c2 > c4 < b r a-2 g4 f+ r e-2 d-4 e- f+ a2 g1",
        "o3 l8 c g- c g- c g- c g- c e- c e- c e- c e- c g c g d- a- d- a- < b > f < b > f c g c g",
        "o2 l2 c f+ c e- c g d- < b", "l8 x r r z r x r z y r r z r r z r"]),
    ("battle", 168.0, [
        "o5 l8 a a4 g a > c4 < a g4 e g a2 a a4 b > c d4 c < b4 g b a2 > e e4 d c d4 < b > c4 < a f e2 f f4 g a g4 f e4 g+ b a2",
        "o4 l8 a e c e a e c e g d < b > d g d < b > d f c < a > c f c < a > c g d < b > d e < b g+ b >",
        "o2 l8 a a > a < a a a > a < a g g > g < g g g > g < g f f > f < f f f > f < f g g > g < g e e > e < e", "l8 x z y z x x y z"]),
    ("boss", 176.0, [
        "o5 l8 d d r d e- r d4 f f r f f+ r f4 a- a- g f e-4 d- c d2 < b- > c d- d- r d- d r d-4 f+ f+ f e- d-4 c < b > c4 e- g- a2",
        "o4 l16 d a- d a- e- a- d a- d a- d a- e- a- d a- d- g d- g d g d- g d- g d- g d g d- g",
        "o2 l8 d d > d < d d d > d- < d d- d- > d- < d- d- d- > c < d-", "l8 x x y z x x y y"]),
    ("win", 138.0, [
        "o5 l8 g g g4 b4 > d4 < a4 b > c d2 < g g a b > c4 e4 d4 < b a g2 e4 g a b4 a g a4 f+ d e f+4. g2. r4",
        "o4 l8 b > d < b > d c e c e < b > d < b > d < a > d < a > d c e c e < b > d < b > d < a > c < a > c < b > d < b > d",
        "o2 l4 g > d c c < g > d d < a > c c < g g > d d < g g", "l8 x z y z"]),
    ("sad", 60.0, [
        "o5 l4 c < b- a- g a-2 g f g2 e- d c1", "o4 l2 e- d c < b- > c c < b b > c1", "o2 l2 a- g f e- f g g g c1", ""]),
    ("gain", 150.0, ["o5 l8 c e g > c4 < b- > c d2", "o4 l8 e g > c < g4 f a b2", "o3 l4 c c f f g2", ""]),
    ("rest", 80.0, ["o5 l8 e f g4 > c4 < b g a4 g1", "o4 l4 c e f e c1", "o3 l4 c c d d c1", ""]),
];

/// Tiny cache of sound effects.
#[derive(Default)]
pub struct Sounds {
    map: HashMap<i32, Option<Arc<Clip>>>,
}
impl Sounds {
    /// The sound with this id; `file` is where it is stored.
    pub fn get(&mut self, file: &Path, id: i32) -> Option<Arc<Clip>> {
        if self.map.len() > 48 {
            self.map.clear();
        }
        self.map.entry(id).or_insert_with(|| Clip::load(file).map(Arc::new)).clone()
    }
}

#[cfg(test)]
mod tests {
    /// Needs `gamedata/` from a real copy; skipped otherwise.
    #[test]
    fn extracted_music_decodes_and_loops() {
        let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("gamedata");
        let Ok(dir) = std::fs::read_dir(data.join("bgm")) else { return };
        let mut n = 0;
        for e in dir.flatten() {
            let p = e.path();
            if p.extension().is_none_or(|x| x != "hca") {
                continue;
            }
            let d = std::fs::read(&p).unwrap();
            let pcm = crate::hca::decode(&d).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
            let peak = pcm.s.iter().fold(0f32, |m, v| m.max(v.abs()));
            assert!(peak > 0.05 && peak < 1.5, "{}: peak {peak}", p.display());
            if let Ok(out) = std::env::var("BGM_DUMP") {
                if p.file_stem().unwrap() == "03" {
                    std::fs::write(out, crate::extract::wav_bytes(&pcm)).unwrap();
                }
            }
            let track = p.file_stem().unwrap().to_string_lossy().to_string();
            let mut s = super::game_track(&data, &track, 48000, true).unwrap();
            let secs = pcm.s.len() / pcm.ch / pcm.rate as usize + 5;
            for _ in 0..secs * 48000 {
                s.next().expect("looped music ended");
            }
            n += 1;
        }
        eprintln!("{n} tracks ok");
    }
}
