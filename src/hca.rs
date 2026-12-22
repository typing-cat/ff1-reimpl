//! Decoder for the HCA streams used by the game's sound effects and music.

struct Bits<'a> {
    d: &'a [u8],
    p: usize,
}
impl Bits<'_> {
    fn read(&mut self, n: usize) -> u32 {
        let mut v = 0;
        for _ in 0..n {
            let b = self.d.get(self.p >> 3).map_or(0, |b| b >> (7 - (self.p & 7)) & 1);
            v = v << 1 | b as u32;
            self.p += 1;
        }
        v
    }
}

pub struct Pcm {
    pub rate: u32,
    pub ch: usize,
    /// interleaved, -1..1
    pub s: Vec<f32>,
}

const CURVE: [u8; 66] = [
    14, 14, 14, 14, 14, 14, 13, 13, 13, 13, 13, 13, 12, 12, 12, 12, 12, 12, 11, 11, 11, 11, 11, 11, 10, 10, 10, 10, 10, 10, 10, 9, 9, 9, 9, 9, 9, 8, 8, 8, 8,
    8, 8, 7, 6, 6, 5, 4, 4, 4, 3, 3, 3, 2, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1,
];
const MAX_BITS: [usize; 16] = [0, 2, 3, 3, 4, 4, 4, 4, 5, 6, 7, 8, 9, 10, 11, 12];

/// Short codes: (length, value) for resolutions 1-7. Level r has 2r+1 values,
/// zero and small values get the shorter codes.
fn short_code(res: usize, code: u32) -> (usize, i32) {
    let bits = MAX_BITS[res];
    let total = 1u32 << bits;
    let values = 2 * res as u32 + 1;
    let short = total - values; // how many values use one bit less
    if code < short * 2 {
        let v = code / 2;
        (bits - 1, zig(v))
    } else {
        (bits, zig(code - short))
    }
}
fn zig(v: u32) -> i32 {
    if v == 0 {
        0
    } else if v & 1 == 1 {
        (v as i32 + 1) / 2
    } else {
        -(v as i32) / 2
    }
}

#[derive(Clone)]
struct Chan {
    sf: [u8; 128],
    res: [u8; 128],
    gain: [f32; 128],
    hfr: [u8; 128],
    inten: [u8; 8],
    spec: [[f32; 128]; 8],
    prev: [f32; 128],
    coded: usize,
    second: bool,
}

pub struct Dct(Vec<f32>);
impl Dct {
    fn new() -> Dct {
        let mut t = vec![0f32; 128 * 128];
        let k = (2.0f64 / 128.0).sqrt();
        for i in 0..128 {
            for j in 0..128 {
                t[i * 128 + j] = (k * (std::f64::consts::PI / 128.0 * (i as f64 + 0.5) * (j as f64 + 0.5)).cos()) as f32;
            }
        }
        Dct(t)
    }
    fn run(&self, s: &[f32; 128]) -> [f32; 128] {
        let mut o = [0f32; 128];
        for (j, v) in s.iter().enumerate() {
            if *v != 0.0 {
                let row = &self.0[j * 128..j * 128 + 128];
                for i in 0..128 {
                    o[i] += row[i] * v;
                }
            }
        }
        o
    }
}

/// Decodes a whole stream at once (sound effects).
pub fn decode(d: &[u8]) -> Result<Pcm, String> {
    let mut dec = Decoder::new(d)?;
    let ch = dec.ch;
    let mut out = vec![0f32; dec.frames * 1024 * ch];
    for n in 0..dec.frames {
        dec.frame(d, n, &mut out[n * 1024 * ch..(n + 1) * 1024 * ch])?;
    }
    let (delay, pad) = (dec.delay * ch, dec.pad * ch);
    let end = out.len().saturating_sub(pad).max(delay.min(out.len()));
    let s = out[delay.min(out.len())..end].to_vec();
    Ok(Pcm { rate: dec.rate, ch, s })
}

/// Frame-by-frame decoder, so long pieces of music can be streamed.
pub struct Decoder {
    pub ch: usize,
    pub rate: u32,
    pub frames: usize,
    /// encoder delay and end padding, in samples
    pub delay: usize,
    pub pad: usize,
    hs: usize,
    fsize: usize,
    rmin: u8,
    rmax: u8,
    total: usize,
    base: usize,
    stereo: usize,
    bph: usize,
    ms: u8,
    groups: usize,
    joint: bool,
    scale: Vec<f32>,
    range: Vec<f32>,
    step: f64,
    dct: Dct,
    cs: Vec<Chan>,
}

impl Decoder {
    pub fn new(d: &[u8]) -> Result<Decoder, String> {
        let be16 = |p: usize| d.get(p..p + 2).map(|b| (b[0] as usize) << 8 | b[1] as usize).ok_or("short sound");
        if !d.starts_with(b"HCA\0") {
            return Err("not a plain sound stream".into());
        }
        let hs = be16(6)?;
        let find = |tag: &[u8]| (8..hs.min(d.len()).saturating_sub(4)).find(|&p| &d[p..p + 4] == tag);
        if let Some(p) = find(b"ciph") {
            if be16(p + 4)? != 0 {
                return Err("this sound uses HCA-level encryption, which isn't supported".into());
            }
        }
        let f = find(b"fmt\0").ok_or("no format")?;
        let ch = d[f + 4] as usize;
        let rate = (d[f + 5] as u32) << 16 | be16(f + 6)? as u32;
        let frames = be16(f + 8)? << 16 | be16(f + 10)?;
        let frames = frames.min(d.len().saturating_sub(hs) / be16(find(b"comp").ok_or("no codec settings")? + 4)?.max(1));
        let (delay, pad) = (be16(f + 12)?, be16(f + 14)?);
        let c = find(b"comp").ok_or("no codec settings")?;
        let fsize = be16(c + 4)?;
        let (rmin, rmax) = (d[c + 6], d[c + 7]);
        let (total, base, stereo, bph, ms) = (d[c + 10] as usize, d[c + 11] as usize, d[c + 12] as usize, d[c + 13] as usize, d[c + 14]);
        if ch == 0 || ch > 2 || total > 128 || base + stereo > 128 || fsize < 4 {
            return Err("unusual sound layout".into());
        }
        let groups = if bph > 0 { (total - base - stereo).div_ceil(bph) } else { 0 };
        let joint = ch == 2 && stereo > 0;
        let step = 2f64.powf(53.0 / 128.0);
        let scale: Vec<f32> = (0..64).map(|i| (128f64.sqrt() * step.powi(i - 63)) as f32).collect();
        let range: Vec<f32> = (0..16usize).map(|r| if r == 0 { 1.0 } else if r < 8 { 2.0 / (2 * r + 1) as f32 } else { 2.0 / ((1u32 << (r - 3)) - 1) as f32 }).collect();
        let mut cs = vec![
            Chan { sf: [0; 128], res: [0; 128], gain: [0.; 128], hfr: [0; 128], inten: [0; 8], spec: [[0.; 128]; 8], prev: [0.; 128], coded: base + stereo, second: false };
            ch
        ];
        if joint {
            cs[1].coded = base;
            cs[1].second = true;
        }
        Ok(Decoder { ch, rate, frames, delay, pad, hs, fsize, rmin, rmax, total, base, stereo, bph, ms, groups, joint, scale, range, step, dct: Dct::new(), cs })
    }

    /// Forgets the overlap carried from the previous frame (after a jump).
    pub fn reset(&mut self) {
        for c in self.cs.iter_mut() {
            c.prev = [0.0; 128];
        }
    }

    /// Decodes frame `n` of `d` into 1024 interleaved samples per channel.
    pub fn frame(&mut self, d: &[u8], n: usize, out: &mut [f32]) -> Result<(), String> {
        let win = &WINDOW;
        let ch = self.ch;
        let p = self.hs + n * self.fsize;
        let fr = d.get(p..p + self.fsize).ok_or("sound ends early")?;
        if fr[0] != 0xff || fr[1] != 0xff {
            return Err("sound frame is damaged or still scrambled".into());
        }
        let (rmin, rmax, total, base, stereo, bph, groups) = (self.rmin, self.rmax, self.total, self.base, self.stereo, self.bph, self.groups);
        let step = self.step;
        let conv = |i: i32| if i <= 0 || i >= 127 { 0.0 } else { step.powi(i - 63) as f32 };
        let mut b = Bits { d: fr, p: 16 };
        let noise = b.read(9) as i32;
        let eval = b.read(7) as i32;
        let packed = (noise << 8) - eval;
        for c in self.cs.iter_mut() {
            let db = b.read(3) as usize;
            c.sf = [0; 128];
            if db >= 6 {
                for i in 0..c.coded {
                    c.sf[i] = b.read(6) as u8;
                }
            } else if db > 0 {
                let mut v = b.read(6) as i32;
                c.sf[0] = v as u8;
                let esc = (1 << db) - 1;
                for i in 1..c.coded {
                    let x = b.read(db) as i32;
                    v = if x == esc { b.read(6) as i32 } else { v + x - (esc >> 1) };
                    c.sf[i] = (v & 63) as u8;
                }
            }
            if c.second {
                let v = b.read(4) as u8;
                c.inten[0] = v;
                if v < 15 {
                    for i in 1..8 {
                        c.inten[i] = b.read(4) as u8;
                    }
                }
            } else {
                for g in 0..groups {
                    c.hfr[g] = b.read(6) as u8;
                }
            }
            for i in 0..c.coded {
                let sf = c.sf[i] as i32;
                let mut r = 0;
                if sf > 0 {
                    let lvl = (packed + i as i32) >> 8;
                    let pos = lvl + 1 - ((5 * sf) >> 1);
                    r = if pos < 0 { 15 } else if pos <= 65 { CURVE[pos as usize] } else { 0 };
                    r = r.clamp(rmin, rmax);
                }
                c.res[i] = r;
                c.gain[i] = self.scale[sf as usize] * self.range[r as usize];
            }
        }
        for sub in 0..8 {
            for c in self.cs.iter_mut() {
                let s = &mut c.spec[sub];
                *s = [0.0; 128];
                for i in 0..c.coded {
                    let r = c.res[i] as usize;
                    if r == 0 {
                        continue;
                    }
                    let q;
                    if r < 8 {
                        let (n, v) = short_code(r, {
                            let save = b.p;
                            let x = b.read(MAX_BITS[r]);
                            b.p = save;
                            x
                        });
                        b.p += n;
                        q = v;
                    } else {
                        let x = b.read(MAX_BITS[r]);
                        q = if x & 1 == 1 { -((x >> 1) as i32) } else { (x >> 1) as i32 };
                        if q == 0 {
                            b.p -= 1;
                        }
                    }
                    s[i] = c.gain[i] * q as f32;
                }
            }
        }
        for sub in 0..8 {
            for c in self.cs.iter_mut().filter(|c| !c.second) {
                if bph == 0 {
                    continue;
                }
                let (mut hi, mut lo) = (base + stereo, base as i32 + stereo as i32 - 1);
                for g in 0..groups {
                    for _ in 0..bph {
                        if hi >= total || lo < 0 {
                            break;
                        }
                        let k = c.hfr[g] as i32 - c.sf[lo as usize] as i32 + 63;
                        c.spec[sub][hi] = conv(k) * c.spec[sub][lo as usize];
                        hi += 1;
                        lo -= 1;
                    }
                }
                if hi > 0 {
                    c.spec[sub][hi - 1] = 0.0;
                }
            }
            if self.joint {
                let (a, b2) = self.cs.split_at_mut(1);
                let rl = 2.0 - b2[0].inten[sub] as f32 * (2.0 / 14.0);
                let rr = 2.0 - rl;
                for i in base..total {
                    let v = a[0].spec[sub][i];
                    b2[0].spec[sub][i] = v * rr;
                    a[0].spec[sub][i] = v * rl;
                }
                if self.ms != 0 {
                    for i in base..total {
                        let (l, r) = (a[0].spec[sub][i], b2[0].spec[sub][i]);
                        a[0].spec[sub][i] = (l + r) * std::f32::consts::FRAC_1_SQRT_2;
                        b2[0].spec[sub][i] = (l - r) * std::f32::consts::FRAC_1_SQRT_2;
                    }
                }
            }
            let at = sub * 128 * ch;
            for (k, c) in self.cs.iter_mut().enumerate() {
                let t = self.dct.run(&c.spec[sub]);
                for i in 0..64 {
                    out[at + i * ch + k] = win[i] * t[i + 64] + c.prev[i];
                    out[at + (i + 64) * ch + k] = win[i + 64] * t[127 - i] - c.prev[i + 64];
                    c.prev[i] = win[127 - i] * t[63 - i];
                    c.prev[i + 64] = win[63 - i] * t[i];
                }
            }
        }
        Ok(())
    }
}

/// Pulls the sound stream out of a .sab container.
pub fn find_stream(d: &[u8]) -> Option<&[u8]> {
    (0..d.len().saturating_sub(4)).find(|&p| &d[p..p + 4] == b"HCA\0").map(|p| &d[p..])
}

/// Overlap window, measured by fitting this decoder's transform output against a reference decode.
#[rustfmt::skip]
pub const WINDOW: [f32; 128] = [
    -0.00069054, -0.00197622, -0.00367386, -0.00572425, -0.00809670, -0.01077321, -0.01374248, -0.01699788,
    -0.02053527, -0.02435286, -0.02845047, -0.03282905, -0.03749056, -0.04243784, -0.04767433, -0.05320423,
    -0.05903201, -0.06516280, -0.07160189, -0.07835510, -0.08542840, -0.09282789, -0.10055988, -0.10863088,
    -0.11704785, -0.12581683, -0.13494382, -0.14443682, -0.15429983, -0.16453880, -0.17516082, -0.18616880,
    -0.19756877, -0.20936276, -0.22155474, -0.23414473, -0.24713573, -0.26052571, -0.27431267, -0.28849269,
    -0.30306162, -0.31801163, -0.33333262, -0.34901461, -0.36504361, -0.38140261, -0.39807260, -0.41503356,
    -0.43225956, -0.44972450, -0.46739948, -0.48525047, -0.50324448, -0.52134347, -0.53950845, -0.55769739,
    -0.57586845, -0.59397741, -0.61198039, -0.62983037, -0.64748528, -0.66489938, -0.68203064, -0.69883763,
    0.71528070, 0.73132312, 0.74693172, 0.76207650, 0.77673150, 0.79087246, 0.80448045, 0.81754140,
    0.83004332, 0.84197939, 0.85334631, 0.86414328, 0.87437421, 0.88404522, 0.89316617, 0.90174815,
    0.90980509, 0.91735308, 0.92440800, 0.93098897, 0.93711594, 0.94280797, 0.94808591, 0.95296986,
    0.95748090, 0.96163989, 0.96546587, 0.96897987, 0.97220084, 0.97514683, 0.97783683, 0.98028778,
    0.98251686, 0.98453876, 0.98636980, 0.98802283, 0.98951281, 0.99085185, 0.99205185, 0.99312476,
    0.99408086, 0.99492984, 0.99568090, 0.99634289, 0.99692490, 0.99743192, 0.99787389, 0.99825500,
    0.99858293, 0.99886191, 0.99909796, 0.99929597, 0.99945993, 0.99959394, 0.99970194, 0.99978791,
    0.99985492, 0.99990496, 0.99994097, 0.99996592, 0.99998299, 0.99999195, 0.99999694, 0.99999892,
];
