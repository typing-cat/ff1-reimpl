//! A frame-by-frame record of what is drawn, in the same JSON-lines layout
//! as the original game's logger (tools/original), so the two can be laid
//! side by side by tools/compare.py. Started by the tour order `log FILE`.
//!
//! Lines: `f` (frame number, game time, screen, map, the script running and
//! the message key last opened), `spr` (one per figure drawn: id, part,
//! picture name, screen rectangle in our low-resolution dots, map position in
//! dots, alpha, draw order, layer), `fx` (an effect's start and end points in
//! battle) and `body` (a fighter's rectangle in battle).
use std::cell::RefCell;
use std::io::Write;

struct Sink {
    out: std::io::BufWriter<std::fs::File>,
    order: u32,
}

thread_local! {
    static SINK: RefCell<Option<Sink>> = const { RefCell::new(None) };
}

pub fn start(path: &str) {
    let f = std::fs::File::create(path).ok();
    SINK.with(|s| *s.borrow_mut() = f.map(|f| Sink { out: std::io::BufWriter::new(f), order: 0 }));
}
pub fn stop() {
    SINK.with(|s| {
        if let Some(mut k) = s.borrow_mut().take() {
            let _ = k.out.flush();
        }
    });
}
pub fn on() -> bool {
    SINK.with(|s| s.borrow().is_some())
}
fn put(line: &str, reset: bool) -> u32 {
    SINK.with(|s| {
        let mut b = s.borrow_mut();
        let Some(k) = b.as_mut() else { return 0 };
        let _ = writeln!(k.out, "{line}");
        if reset {
            k.order = 0;
        }
        k.order += 1;
        k.order
    })
}
fn q(s: &str) -> String {
    serde_json::Value::String(s.to_string()).to_string()
}
/// The start of a frame.
#[allow(clippy::too_many_arguments)]
pub fn frame(n: u64, t: f32, scene: &str, map: i32, script: &str, msg: &str, fade: (u32, f32), wash: (u32, f32)) {
    if on() {
        put(&format!("{{\"k\":\"f\",\"n\":{n},\"gt\":{t:.4},\"scene\":{},\"map\":{map},\"script\":{},\"msg\":{},\"fade\":[\"{:08x}\",{:.3}],\"wash\":[\"{:08x}\",{:.3}]}}", q(scene), q(script), q(msg), fade.0, fade.1, wash.0, wash.1), true);
    }
}
/// One figure (or one piece of one) drawn on the map.
#[allow(clippy::too_many_arguments)]
pub fn spr(id: i32, path: &str, sprite: &str, scr: (i32, i32, i32, i32), pos: (f32, f32), alpha: f32, layer: u8, flip: bool) {
    if !on() {
        return;
    }
    let order = SINK.with(|s| s.borrow().as_ref().map_or(0, |k| k.order));
    let a = (alpha.clamp(0.0, 1.0) * 255.0).round() as u32;
    put(
        &format!(
            "{{\"k\":\"spr\",\"id\":{id},\"path\":{},\"sprite\":{},\"scr\":[{},{},{},{}],\"pos\":[{:.2},{:.2}],\"col\":\"ffffff{a:02x}\",\"order\":{order},\"layer\":{layer},\"flip\":{flip}}}",
            q(path),
            q(sprite),
            scr.0,
            scr.1,
            scr.2,
            scr.3,
            pos.0,
            pos.1
        ),
        false,
    );
}
/// A fighter's place in battle (its picture's rectangle on screen).
pub fn body(side: &str, slot: usize, name: &str, scr: (i32, i32, i32, i32), alpha: f32, flying: bool) {
    if on() {
        put(&format!("{{\"k\":\"body\",\"side\":{},\"slot\":{slot},\"name\":{},\"scr\":[{},{},{},{}],\"alpha\":{alpha:.2},\"flying\":{flying}}}", q(side), q(name), scr.0, scr.1, scr.2, scr.3), false);
    }
}
/// An effect played in battle: where it starts and where it is aimed.
pub fn fx(name: &str, from: (f32, f32), to: (f32, f32), layer: usize) {
    if on() {
        put(&format!("{{\"k\":\"fx\",\"name\":{},\"from\":[{:.1},{:.1}],\"to\":[{:.1},{:.1}],\"layer\":{}}}", q(name), from.0, from.1, to.0, to.1, layer), false);
    }
}
/// Anything else worth lining up (a trigger tile firing, a message opening).
pub fn event(kind: &str, what: &str) {
    if on() {
        put(&format!("{{\"k\":\"ev\",\"kind\":{},\"what\":{}}}", q(kind), q(what)), false);
    }
}
