//! Window, pad and speaker through the system's own SDL2, loaded while running so
//! the same program works on desktops and on handheld firmwares without extras.
use crate::audio::Mixer;
use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const UP: u32 = 1;
pub const RIGHT: u32 = 2;
pub const DOWN: u32 = 4;
pub const LEFT: u32 = 8;
pub const OK: u32 = 16;
pub const BACK: u32 = 32;
pub const MENU: u32 = 64;
pub const AUTO: u32 = 128;
pub const MAP: u32 = 256;
pub const PGUP: u32 = 512;
pub const PGDN: u32 = 1024;
pub const DIRS: u32 = 15;
/// Small map on or off, the pause menu, and the two quick settings.
pub const MINI: u32 = 2048;
pub const PAUSE: u32 = 4096;
pub const WALKRUN: u32 = 8192;
pub const FIGHTS: u32 = 16384;

#[cfg(not(windows))]
#[cfg_attr(not(target_os = "macos"), link(name = "dl"))]
extern "C" {
    fn dlopen(n: *const c_char, f: c_int) -> *mut c_void;
    fn dlsym(h: *mut c_void, n: *const c_char) -> *mut c_void;
    fn dlerror() -> *const c_char;
}
#[cfg(windows)]
#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryA(n: *const c_char) -> *mut c_void;
    fn GetProcAddress(h: *mut c_void, n: *const c_char) -> *mut c_void;
}
/// SDL2's file names on this system.
#[cfg(not(windows))]
const SDL_NAMES: [&str; 3] = ["libSDL2-2.0.so.0", "libSDL2-2.0.so", "libSDL2.so"];
#[cfg(windows)]
const SDL_NAMES: [&str; 1] = ["SDL2.dll"];
#[cfg(not(windows))]
const NO_SDL: &str = "SDL2 isn't installed on this device (libSDL2-2.0.so.0)";
#[cfg(windows)]
const NO_SDL: &str = "SDL2.dll is missing: put it next to the program";
/// Opens a shared library by name (null if it isn't there).
unsafe fn open_lib(n: *const c_char) -> *mut c_void {
    #[cfg(not(windows))]
    return dlopen(n, 2);
    #[cfg(windows)]
    return LoadLibraryA(n);
}
/// One of its functions (null if it hasn't it).
unsafe fn lib_fn(h: *mut c_void, n: *const c_char) -> *mut c_void {
    #[cfg(not(windows))]
    {
        let p = dlsym(h, n);
        if p.is_null() {
            let _ = dlerror();
        }
        p
    }
    #[cfg(windows)]
    return GetProcAddress(h, n);
}

macro_rules! api { ($($n:ident: fn($($a:ty),*) $(-> $r:ty)?;)*) => {
    #[allow(non_snake_case)]
    struct Api { $($n: unsafe extern "C" fn($($a),*) $(-> $r)?,)* }
    impl Api {
        fn load() -> Result<Api, String> {
            let mut h = std::ptr::null_mut();
            for n in SDL_NAMES {
                let c = CString::new(n).unwrap();
                // SAFETY: loading the system's SDL2 by its usual name
                h = unsafe { open_lib(c.as_ptr()) };
                if !h.is_null() { break; }
            }
            if h.is_null() {
                return Err(NO_SDL.into());
            }
            $(
                // SAFETY: the name and signature come from the SDL2 headers
                let $n = unsafe {
                    let p = lib_fn(h, concat!("SDL_", stringify!($n), "\0").as_ptr().cast());
                    if p.is_null() { return Err(concat!("SDL2 is too old: no ", stringify!($n)).into()); }
                    std::mem::transmute::<*mut c_void, unsafe extern "C" fn($($a),*) $(-> $r)?>(p)
                };
            )*
            Ok(Api { $($n,)* })
        }
    }
} }

type P = *mut c_void;
#[repr(C)]
#[derive(Clone, Copy)]
struct Spec {
    freq: c_int,
    format: u16,
    channels: u8,
    silence: u8,
    samples: u16,
    pad: u16,
    size: u32,
    cb: unsafe extern "C" fn(P, *mut u8, c_int),
    user: P,
}

api! {
    Init: fn(u32) -> c_int;
    InitSubSystem: fn(u32) -> c_int;
    GetError: fn() -> *const c_char;
    SetHint: fn(*const c_char, *const c_char) -> c_int;
    CreateWindow: fn(*const c_char, c_int, c_int, c_int, c_int, u32) -> P;
    SetWindowFullscreen: fn(P, u32) -> c_int;
    SetWindowBordered: fn(P, c_int);
    SetWindowSize: fn(P, c_int, c_int);
    GetWindowSize: fn(P, *mut c_int, *mut c_int);
    SetWindowPosition: fn(P, c_int, c_int);
    DestroyTexture: fn(P);
    CreateRenderer: fn(P, c_int, u32) -> P;
    RenderSetLogicalSize: fn(P, c_int, c_int) -> c_int;
    CreateTexture: fn(P, u32, c_int, c_int, c_int) -> P;
    UpdateTexture: fn(P, P, *const c_void, c_int) -> c_int;
    RenderClear: fn(P) -> c_int;
    RenderCopy: fn(P, P, P, P) -> c_int;
    RenderPresent: fn(P);
    PollEvent: fn(*mut u8) -> c_int;
    ShowCursor: fn(c_int) -> c_int;
    OpenAudioDevice: fn(*const c_char, c_int, *const Spec, *mut Spec, c_int) -> u32;
    PauseAudioDevice: fn(u32, c_int);
    NumJoysticks: fn() -> c_int;
    IsGameController: fn(c_int) -> c_int;
    GameControllerOpen: fn(c_int) -> P;
    JoystickOpen: fn(c_int) -> P;
    Quit: fn();
}

struct Screen {
    win: P,
    ren: P,
    tex: P,
    full: bool,
    /// The picture buffer's width.
    tex_w: i32,
}

/// The screen widths offered, all 480 dots high: 4:3, 3:2 and 16:9.
pub const WIDTHS: [i32; 3] = [640, 720, 854];
/// How the window is shown on a desktop.
pub const WINDOWED: u8 = 0;
pub const BORDERLESS: u8 = 1;
pub const FULLSCREEN: u8 = 2;

/// The screen settings, kept for every game in `saves/display.json`.
#[derive(Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize, Debug)]
#[serde(default)]
pub struct Display {
    /// 0..=2, an index into `WIDTHS`.
    pub size: u8,
    /// WINDOWED, BORDERLESS or FULLSCREEN.
    pub window: u8,
}
impl Default for Display {
    fn default() -> Self {
        Display { size: 0, window: WINDOWED }
    }
}
impl Display {
    pub fn width(&self) -> i32 {
        WIDTHS[(self.size as usize).min(WIDTHS.len() - 1)]
    }
}

pub struct Platform {
    api: Option<Api>,
    scr: Option<Screen>,
    pub held: u32,
    pub hit: u32,
    stick: u32,
    pub quit: bool,
    next: Instant,
    /// run as fast as possible (tests)
    pub unthrottled: bool,
    pub mixer: Arc<Mutex<Mixer>>,
    _mix: Box<Arc<Mutex<Mixer>>>,
    pub joy_only: bool,
    repeat: [u8; 4],
    shown: u64,
    /// The last button came from a pad, so the screens show pad buttons.
    pub pad_used: bool,
    /// Screen size and window kind.
    pub display: Display,
    /// Where the display settings are kept (none in test runs).
    pub display_file: Option<std::path::PathBuf>,
    /// Test runs only: the sound is written here (FF1_WAV), a frame's worth
    /// each frame, to measure how loud it is.
    wav: Option<(std::fs::File, u32)>,
}

unsafe extern "C" fn fill(user: P, out: *mut u8, len: c_int) {
    // SAFETY: SDL hands back the pointer given at opening, and `len` writable bytes
    let (m, o) = unsafe { (&*(user as *const Arc<Mutex<Mixer>>), std::slice::from_raw_parts_mut(out as *mut i16, len as usize / 2)) };
    if let Ok(mut m) = m.lock() {
        m.mix(o);
    } else {
        o.fill(0);
    }
}

impl Platform {
    pub fn headless() -> Platform {
        let mixer = Arc::new(Mutex::new(Mixer::new(44100)));
        Platform { api: None, scr: None, held: 0, hit: 0, stick: 0, quit: false, next: Instant::now(), unthrottled: true, _mix: Box::new(mixer.clone()), mixer, joy_only: false, repeat: [0; 4], shown: 0, pad_used: cfg!(target_arch = "aarch64"), display: Display::default(), display_file: None, wav: std::env::var_os("FF1_WAV").and_then(|f| std::fs::File::create(f).ok()).map(|f| (f, 0)) }
    }

    /// The width pictures are drawn at.
    pub fn width(&self) -> i32 {
        self.display.width()
    }
    /// Changes the screen settings, now and for next time.
    pub fn set_display(&mut self, d: Display) {
        let was = self.display;
        self.display = d;
        if let Some(f) = &self.display_file {
            if let Ok(t) = serde_json::to_vec_pretty(&d) {
                let _ = std::fs::write(f, t);
            }
        }
        if d.window != was.window {
            self.apply_window();
        }
    }
    /// Shows the window as the settings say: framed, borderless or full screen.
    fn apply_window(&mut self) {
        let (Some(api), Some(s)) = (&self.api, &mut self.scr) else { return };
        s.full = self.display.window == FULLSCREEN;
        // SAFETY: the window is alive
        unsafe {
            (api.SetWindowFullscreen)(s.win, if s.full { 0x1001 } else { 0 });
            (api.SetWindowBordered)(s.win, (self.display.window == WINDOWED) as c_int);
        }
    }
    /// Makes the picture buffer `w` wide; a framed window keeps its height and
    /// takes the new shape.
    fn resize(api: &Api, s: &mut Screen, w: i32) {
        // SAFETY: renderer and window are alive; the old texture is not used again
        unsafe {
            let tex = (api.CreateTexture)(s.ren, 0x16362004, 1, w, 480);
            if tex.is_null() {
                return;
            }
            (api.DestroyTexture)(s.tex);
            s.tex = tex;
            s.tex_w = w;
            (api.RenderSetLogicalSize)(s.ren, w, 480);
            if !s.full {
                let (mut ww, mut wh) = (0, 0);
                (api.GetWindowSize)(s.win, &mut ww, &mut wh);
                let nw = wh.max(240) * w / 480;
                (api.SetWindowSize)(s.win, nw, wh.max(240));
                (api.SetWindowPosition)(s.win, 0x2fff0000, 0x2fff0000);
            }
        }
    }

    pub fn open(full: bool, quiet: bool, display: Display) -> Result<Platform, String> {
        let api = Api::load()?;
        let mut p = Platform::headless();
        p.display = display;
        let full = full || display.window == FULLSCREEN;
        p.unthrottled = false;
        // SAFETY: plain SDL calls on the main thread, with checked results
        unsafe {
            let hint = |a: &str, b: &str| {
                let (a, b) = (CString::new(a).unwrap(), CString::new(b).unwrap());
                (api.SetHint)(a.as_ptr(), b.as_ptr());
            };
            hint("SDL_RENDER_SCALE_QUALITY", "0");
            hint("SDL_JOYSTICK_ALLOW_BACKGROUND_EVENTS", "0");
            if quiet {
                hint("SDL_WINDOW_NO_ACTIVATION_WHEN_SHOWN", "1");
                hint("SDL_WINDOW_ACTIVATE_WHEN_SHOWN", "0");
            }
            let err = || CStr::from_ptr((api.GetError)()).to_string_lossy().into_owned();
            if (api.Init)(0x20) != 0 {
                return Err(format!("can't open a screen: {}", err()));
            }
            let t = CString::new("ff1").unwrap();
            // Full screen, or a window that can be resized (and borderless).
            let flags = if full { 0x1001 } else { 0x20 | if display.window == BORDERLESS { 0x10 } else { 0 } };
            let (w, h) = (display.width(), 480);
            let win = (api.CreateWindow)(t.as_ptr(), 0x2fff0000, 0x2fff0000, w, h, flags | 4);
            if win.is_null() {
                return Err(format!("can't open a window: {}", err()));
            }
            let mut ren = (api.CreateRenderer)(win, -1, 2 | 4);
            if ren.is_null() {
                ren = (api.CreateRenderer)(win, -1, 1);
            }
            if ren.is_null() {
                return Err(format!("can't draw to the window: {}", err()));
            }
            (api.RenderSetLogicalSize)(ren, w, h);
            let tex = (api.CreateTexture)(ren, 0x16362004, 1, w, h);
            if tex.is_null() {
                return Err(format!("can't make the picture buffer: {}", err()));
            }
            (api.ShowCursor)(0);
            p.scr = Some(Screen { win, ren, tex, full, tex_w: w });
            if !quiet {
                (api.InitSubSystem)(0x2000 | 0x200);
                for i in 0..(api.NumJoysticks)() {
                    p.open_pad(&api, i);
                }
                if (api.InitSubSystem)(0x10) == 0 {
                    let mut s = Spec { freq: 44100, format: 0x8010, channels: 2, silence: 0, samples: 1024, pad: 0, size: 0, cb: fill, user: &*p._mix as *const _ as P };
                    let mut got = s;
                    s.pad = 0;
                    let d = (api.OpenAudioDevice)(std::ptr::null(), 0, &s, &mut got, 0);
                    if d != 0 {
                        (api.PauseAudioDevice)(d, 0);
                    }
                }
            }
        }
        p.api = Some(api);
        p.next = Instant::now();
        Ok(p)
    }

    unsafe fn open_pad(&mut self, api: &Api, i: c_int) {
        // SAFETY: index comes from SDL itself
        unsafe {
            if (api.IsGameController)(i) != 0 {
                (api.GameControllerOpen)(i);
            } else {
                self.joy_only = true;
                (api.JoystickOpen)(i);
            }
        }
    }

    fn set(&mut self, b: u32, on: bool) {
        if on {
            self.hit |= b & !self.held;
            self.held |= b;
        } else {
            self.held &= !b;
        }
    }

    /// Shows the picture, waits for the next 60th of a second and reads the buttons.
    pub fn present(&mut self, px: &[u32]) {
        self.hit = 0;
        if let Some((f, n)) = &mut self.wav {
            use std::io::{Seek, SeekFrom, Write};
            let mut buf = [0i16; 735 * 2];
            self.mixer.lock().unwrap().mix(&mut buf);
            *n += buf.len() as u32 * 2;
            let mut head = Vec::with_capacity(44);
            for (tag, v) in [(b"RIFF", 36 + *n), (b"WAVE", 0)] {
                head.extend_from_slice(tag);
                if tag == b"RIFF" {
                    head.extend_from_slice(&v.to_le_bytes());
                }
            }
            head.extend_from_slice(b"fmt ");
            for v in [16u32, 0x0002_0001, 44100, 44100 * 4, 0x0010_0004] {
                head.extend_from_slice(&v.to_le_bytes());
            }
            head.extend_from_slice(b"data");
            head.extend_from_slice(&n.to_le_bytes());
            let body: Vec<u8> = buf.iter().flat_map(|v| v.to_le_bytes()).collect();
            let _ = f.seek(SeekFrom::Start(0)).and_then(|_| f.write_all(&head)).and_then(|_| f.seek(SeekFrom::End(0))).and_then(|_| f.write_all(&body));
        }
        let Some(api) = self.api.take() else { return };
        self.shown += 1;
        // Fast test runs only show every 30th picture, so the screen's refresh does not slow them.
        let show = !self.unthrottled || self.shown % 30 == 0;
        if let (Some(s), true) = (&mut self.scr, show) {
            let w = (px.len() / 480) as i32;
            if w != s.tex_w {
                Self::resize(&api, s, w);
            }
            // SAFETY: the texture is as wide as px, 480 rows of 32-bit pixels
            unsafe {
                debug_assert_eq!(px.len(), (s.tex_w * 480) as usize);
                (api.UpdateTexture)(s.tex, std::ptr::null_mut(), px.as_ptr().cast(), s.tex_w * 4);
                (api.RenderClear)(s.ren);
                (api.RenderCopy)(s.ren, s.tex, std::ptr::null_mut(), std::ptr::null_mut());
                (api.RenderPresent)(s.ren);
            }
        }
        if !self.unthrottled {
            let step = Duration::from_nanos(16_666_667);
            self.next += step;
            let now = Instant::now();
            if self.next > now {
                std::thread::sleep(self.next - now);
            } else if now - self.next > step * 4 {
                self.next = now;
            }
        }
        let mut e = [0u64; 16];
        // SAFETY: the event buffer is larger than SDL_Event (56 bytes)
        while unsafe { (api.PollEvent)(e.as_mut_ptr().cast()) } != 0 {
            let b = unsafe { std::slice::from_raw_parts(e.as_ptr() as *const u8, 128) };
            let u = |o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap());
            match u(0) {
                0x100 => self.quit = true,
                t @ (0x300 | 0x301) => {
                    let (sc, md) = (u(16), b[24] as u32 | (b[25] as u32) << 8);
                    let on = t == 0x300;
                    if on && b[13] == 0 && (sc == 68 || sc == 40 && md & 0x300 != 0) {
                        if let Some(s) = &mut self.scr {
                            s.full = !s.full;
                            // SAFETY: window is alive
                            unsafe { (api.SetWindowFullscreen)(s.win, if s.full { 0x1001 } else { 0 }) };
                        }
                        continue;
                    }
                    if let Some(k) = key(sc) {
                        self.pad_used = false;
                        self.set(k, on);
                    }
                }
                // A double click on a borderless window fills the screen, and
                // another gives the window back.
                0x401 if b[16] == 1 && b[18] == 2 && self.display.window == BORDERLESS => {
                    if let Some(s) = &mut self.scr {
                        s.full = !s.full;
                        // SAFETY: window is alive
                        unsafe { (api.SetWindowFullscreen)(s.win, if s.full { 0x1001 } else { 0 }) };
                    }
                }
                t @ (0x651 | 0x652) => {
                    let k = match b[12] {
                        0 => OK,
                        1 => BACK,
                        2 => AUTO | MAP,
                        3 | 6 => MENU,
                        4 => MINI,
                        9 => PGUP,
                        10 => PGDN,
                        11 => UP,
                        12 => DOWN,
                        13 => LEFT,
                        14 => RIGHT,
                        _ => 0,
                    };
                    self.pad_used = true;
                    self.set(k, t == 0x651);
                }
                t @ (0x603 | 0x604) if self.joy_only => {
                    let k = [OK, BACK, AUTO | MAP, MENU, PGUP, PGDN, MINI, MENU].get(b[12] as usize).copied().unwrap_or(0);
                    self.pad_used = true;
                    self.set(k, t == 0x603);
                }
                0x602 if self.joy_only => {
                    for d in [UP, RIGHT, DOWN, LEFT] {
                        self.set(d, b[13] as u32 & d != 0);
                    }
                }
                t @ (0x650 | 0x600) if t == 0x650 || self.joy_only => {
                    let (ax, v) = (b[12], i16::from_le_bytes([b[16], b[17]]));
                    if t == 0x650 && ax >= 4 {
                        // The triggers: left turns pages, right pauses.
                        self.set(if ax == 4 { PGUP } else { PAUSE | PGDN }, v > 14000);
                    }
                    if ax < 2 {
                        let (n, p) = if ax == 0 { (LEFT, RIGHT) } else { (UP, DOWN) };
                        for (d, on) in [(n, v < -14000), (p, v > 14000)] {
                            if on || self.stick & d != 0 {
                                self.set(d, on);
                                self.stick = if on { self.stick | d } else { self.stick & !d };
                            }
                        }
                    }
                }
                t @ (0x653 | 0x605) => {
                    let i = u(8) as c_int;
                    // SAFETY: index from SDL's own event
                    if unsafe { (api.IsGameController)(i) } != 0 || t == 0x605 {
                        unsafe { self.open_pad(&api, i) };
                    }
                }
                _ => {}
            }
        }
        self.api = Some(api);
    }

    /// Presses plus auto-repeat for held directions, for moving through lists.
    pub fn menu_hits(&mut self) -> u32 {
        let mut h = self.hit;
        for i in 0..4 {
            let d = 1 << i;
            if self.held & d != 0 {
                self.repeat[i] = self.repeat[i].saturating_add(1);
                if self.repeat[i] >= 22 {
                    self.repeat[i] = 17;
                    h |= d;
                }
            } else {
                self.repeat[i] = 0;
            }
        }
        h
    }
}

impl Drop for Platform {
    fn drop(&mut self) {
        if let Some(a) = &self.api {
            // SAFETY: last use of SDL; stops the sound thread before the mixer goes away
            unsafe { (a.Quit)() };
        }
    }
}

/// The original's default keyboard layout, plus Shift and Escape as extras.
fn key(sc: u32) -> Option<u32> {
    Some(match sc {
        26 | 82 => UP,
        22 | 81 => DOWN,
        4 | 80 => LEFT,
        7 | 79 => RIGHT,
        40 | 88 => OK,
        42 | 225 | 229 | 41 => BACK,
        43 => MENU,
        20 => AUTO | MAP,
        44 => MINI,
        29 | 75 | 31 => PGUP,
        32 | 78 => PGDN,
        27 => PGDN | PAUSE,
        58 => WALKRUN,
        60 => FIGHTS,
        _ => return None,
    })
}
