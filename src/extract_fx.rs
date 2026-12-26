//! Copies the battle effects: their pictures, shapes and the numbers that
//! drive them, written as one small file per effect.
use crate::unity::{Bundle, Obj, Val};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, HashMap};

/// Bumped whenever what is written here changes.
pub const FORMAT: &str = "10";

const OBJECT: i32 = 1;
const CAMERA: i32 = 20;
const PLACE: i32 = 4;
const MATERIAL: i32 = 21;
const MESH_DRAW: i32 = 23;
const MESH_OF: i32 = 33;
const MESH: i32 = 43;
const CLIP: i32 = 74;
const CONTROL: i32 = 91;
const ANIMATOR: i32 = 95;
const RIBBON: i32 = 96;
const SCRIPTED: i32 = 114;
const SCRIPT: i32 = 115;
const SYSTEM: i32 = 198;
const SYSTEM_DRAW: i32 = 199;
const TEXTURE: i32 = 28;
const SHADER: i32 = 48;
const SPRITE_DRAW: i32 = 212;
const SPRITE: i32 = 213;

fn num(f: f32) -> Value {
    if !f.is_finite() || f.abs() > 1e8 {
        return json!(if f < 0.0 { -1e9 } else { 1e9 });
    }
    // five decimals are plenty and keep the files small
    let r = (f as f64 * 1e5).round() / 1e5;
    if r == r.trunc() {
        json!(r as i64)
    } else {
        json!(r)
    }
}
fn xyz(v: &Val) -> Value {
    json!([num(v.at("x").f()), num(v.at("y").f()), num(v.at("z").f())])
}
fn rgba(v: &Val) -> Value {
    json!([num(v.at("r").f()), num(v.at("g").f()), num(v.at("b").f()), num(v.at("a").f())])
}
fn keys(c: &Val) -> Value {
    c.at("m_Curve")
        .list()
        .iter()
        .map(|k| {
            let mut v = vec![num(k.at("time").f()), num(k.at("value").f()), num(k.at("inSlope").f()), num(k.at("outSlope").f())];
            if k.at("weightedMode").i() != 0 {
                v.extend([json!(k.at("weightedMode").i()), num(k.at("inWeight").f()), num(k.at("outWeight").f())]);
            }
            Value::Array(v)
        })
        .collect()
}
/// A number, `{r:[low,high]}`, or a curve `{s,k}` with an optional lower curve `{s2,m}`.
fn curve(v: &Val) -> Value {
    let (hi, lo) = (num(v.at("scalar").f()), num(v.at("minScalar").f()));
    match v.at("minMaxState").i() {
        1 => json!({"s": hi, "k": keys(v.at("maxCurve"))}),
        2 => json!({"s": hi, "k": keys(v.at("maxCurve")), "s2": lo, "m": keys(v.at("minCurve"))}),
        3 => json!({ "r": [lo, hi] }),
        _ => hi,
    }
}
fn shades(g: &Val) -> Value {
    let (nc, na) = (g.at("m_NumColorKeys").i(), g.at("m_NumAlphaKeys").i());
    let c: Vec<Value> = (0..nc)
        .map(|i| {
            let k = g.at(&format!("key{i}"));
            json!([num(g.at(&format!("ctime{i}")).f() / 65535.0), num(k.at("r").f()), num(k.at("g").f()), num(k.at("b").f())])
        })
        .collect();
    let a: Vec<Value> = (0..na).map(|i| json!([num(g.at(&format!("atime{i}")).f() / 65535.0), num(g.at(&format!("key{i}")).at("a").f())])).collect();
    json!({"c": c, "a": a, "step": g.at("m_Mode").i()})
}
/// A colour `[r,g,b,a]`, two colours, or one or two runs of colours.
fn colour(v: &Val) -> Value {
    match v.at("minMaxState").i() {
        1 => json!({ "g": shades(v.at("maxGradient")) }),
        2 => json!({"c": [rgba(v.at("minColor")), rgba(v.at("maxColor"))]}),
        3 => json!({"g": shades(v.at("maxGradient")), "g2": shades(v.at("minGradient"))}),
        4 => json!({"any": shades(v.at("maxGradient"))}),
        _ => rgba(v.at("maxColor")),
    }
}

/// The parts of a particle system that are switched on.
fn system(v: &Val, meshes: &mut Meshes) -> Value {
    let mut o = Map::new();
    let set = |o: &mut Map<String, Value>, k: &str, v: Value| {
        o.insert(k.into(), v);
    };
    set(&mut o, "len", num(v.at("lengthInSec").f()));
    set(&mut o, "speed", num(v.at("simulationSpeed").f()));
    set(&mut o, "loop", json!(v.at("looping").i()));
    set(&mut o, "prewarm", json!(v.at("prewarm").i()));
    set(&mut o, "auto", json!(v.at("playOnAwake").i()));
    set(&mut o, "delay", curve(v.at("startDelay")));
    set(&mut o, "world", json!(v.at("moveWithTransform").i()));
    set(&mut o, "scaling", json!(v.at("scalingMode").i()));
    let m = v.at("InitialModule");
    for (k, f) in [("life", "startLifetime"), ("vel", "startSpeed"), ("size", "startSize"), ("rot", "startRotation"), ("grav", "gravityModifier")] {
        set(&mut o, k, curve(m.at(f)));
    }
    set(&mut o, "col", colour(m.at("startColor")));
    set(&mut o, "max", json!(m.at("maxNumParticles").i()));
    set(&mut o, "turn", num(m.at("randomizeRotationDirection").f()));
    if m.at("size3D").yes() {
        set(&mut o, "size3", json!([curve(m.at("startSizeY")), curve(m.at("startSizeZ"))]));
    }
    if m.at("rotation3D").yes() {
        set(&mut o, "rot3", json!([curve(m.at("startRotationX")), curve(m.at("startRotationY"))]));
    }
    let on = |k: &str| Some(v.at(k)).filter(|m| m.at("enabled").yes());
    if let Some(m) = on("EmissionModule") {
        let b: Value = m
            .at("m_Bursts")
            .list()
            .iter()
            .map(|b| json!([num(b.at("time").f()), curve(b.at("countCurve")), b.at("cycleCount").i(), num(b.at("repeatInterval").f()), num(b.at("probability").f())]))
            .collect();
        set(&mut o, "emit", json!({"rate": curve(m.at("rateOverTime")), "dist": curve(m.at("rateOverDistance")), "bursts": b}));
    }
    if let Some(m) = on("ShapeModule") {
        let a = m.at("arc");
        let mut s = json!({
            "type": m.at("type").i(), "angle": num(m.at("angle").f()), "length": num(m.at("length").f()), "box": xyz(m.at("boxThickness")),
            "thick": num(m.at("radiusThickness").f()), "donut": num(m.at("donutRadius").f()), "pos": xyz(m.at("m_Position")), "rot": xyz(m.at("m_Rotation")),
            "scale": xyz(m.at("m_Scale")), "align": m.at("alignToDirection").i(), "rdir": num(m.at("randomDirectionAmount").f()),
            "sdir": num(m.at("sphericalDirectionAmount").f()), "rpos": num(m.at("randomPositionAmount").f()), "radius": num(m.at("radius").at("value").f()),
            "arc": [num(a.at("value").f()), a.at("mode").i(), num(a.at("spread").f()), curve(a.at("speed"))],
        });
        if m.at("type").i() == 6 {
            s["mesh"] = json!(meshes.name(m.at("m_Mesh")));
            s["on"] = json!(m.at("placementMode").i());
            s["off"] = num(m.at("m_MeshNormalOffset").f());
        }
        set(&mut o, "shape", s);
    }
    if let Some(m) = on("SizeModule") {
        let c = if m.at("separateAxes").yes() { json!([curve(m.at("curve")), curve(m.at("y")), curve(m.at("z"))]) } else { json!([curve(m.at("curve"))]) };
        set(&mut o, "sizes", c);
    }
    if let Some(m) = on("RotationModule") {
        let c = if m.at("separateAxes").yes() { json!([curve(m.at("curve")), curve(m.at("x")), curve(m.at("y"))]) } else { json!([curve(m.at("curve"))]) };
        set(&mut o, "rots", c);
    }
    if let Some(m) = on("ColorModule") {
        set(&mut o, "cols", colour(m.at("gradient")));
    }
    if let Some(m) = on("UVModule") {
        set(
            &mut o,
            "tiles",
            json!({"x": m.at("tilesX").i(), "y": m.at("tilesY").i(), "row": m.at("animationType").i(), "any": m.at("rowMode").i(), "index": m.at("rowIndex").i(),
                "frame": curve(m.at("frameOverTime")), "start": curve(m.at("startFrame")), "cycles": num(m.at("cycles").f()), "time": m.at("timeMode").i(), "fps": num(m.at("fps").f())}),
        );
    }
    if let Some(m) = on("VelocityModule") {
        let mut s = json!({"v": [curve(m.at("x")), curve(m.at("y")), curve(m.at("z"))], "world": m.at("inWorldSpace").i()});
        s["orbit"] = json!([curve(m.at("orbitalX")), curve(m.at("orbitalY")), curve(m.at("orbitalZ"))]);
        s["off"] = json!([curve(m.at("orbitalOffsetX")), curve(m.at("orbitalOffsetY")), curve(m.at("orbitalOffsetZ"))]);
        s["out"] = curve(m.at("radial"));
        s["times"] = curve(m.at("speedModifier"));
        set(&mut o, "move", s);
    }
    if let Some(m) = on("InheritVelocityModule") {
        set(&mut o, "inherit", json!([m.at("m_Mode").i(), curve(m.at("m_Curve"))]));
    }
    if let Some(m) = on("ForceModule") {
        set(&mut o, "force", json!({"v": [curve(m.at("x")), curve(m.at("y")), curve(m.at("z"))], "world": m.at("inWorldSpace").i(), "any": m.at("randomizePerFrame").i()}));
    }
    if let Some(m) = on("ClampVelocityModule") {
        set(
            &mut o,
            "limit",
            json!({"to": curve(m.at("magnitude")), "dampen": num(m.at("dampen").f()), "drag": curve(m.at("drag")),
                "bysize": m.at("multiplyDragByParticleSize").i(), "byvel": m.at("multiplyDragByParticleVelocity").i()}),
        );
    }
    if let Some(m) = on("NoiseModule") {
        let s = if m.at("separateAxes").yes() { json!([curve(m.at("strength")), curve(m.at("strengthY")), curve(m.at("strengthZ"))]) } else { json!([curve(m.at("strength"))]) };
        set(
            &mut o,
            "noise",
            json!({"by": s, "freq": num(m.at("frequency").f()), "damp": m.at("damping").i(), "octaves": m.at("octaves").i(), "mul": num(m.at("octaveMultiplier").f()),
                "scale": num(m.at("octaveScale").f()), "scroll": curve(m.at("scrollSpeed")), "amount": curve(m.at("positionAmount"))}),
        );
    }
    if let Some(m) = on("TrailModule") {
        set(
            &mut o,
            "trail",
            json!({"mode": m.at("mode").i(), "ratio": num(m.at("ratio").f()), "life": curve(m.at("lifetime")), "gap": num(m.at("minVertexDistance").f()), "world": m.at("worldSpace").i(),
                "die": m.at("dieWithParticles").i(), "bysize": m.at("sizeAffectsWidth").i(), "bylife": m.at("sizeAffectsLifetime").i(), "tint": m.at("inheritParticleColor").i(),
                "cols": colour(m.at("colorOverLifetime")), "along": colour(m.at("colorOverTrail")), "width": curve(m.at("widthOverTrail"))}),
        );
    }
    Value::Object(o)
}

/// Shapes the effects refer to, by record number in the shapes bundle.
#[derive(Default)]
struct Meshes {
    want: BTreeMap<String, i64>,
}
impl Meshes {
    fn name(&mut self, link: &Val) -> String {
        let id = link.link().0;
        let n = if id > 0 && id < 100_000 { format!("std{id}") } else { format!("{:016x}", id as u64) };
        if id != 0 {
            self.want.insert(n.clone(), id);
        }
        n
    }
}

/// Points, picture places and triangles of a shape.
fn mesh(v: &Val) -> Result<Value, String> {
    let d = v.at("m_VertexData");
    let n = d.at("m_VertexCount").i() as usize;
    let raw = d.at("m_DataSize").bytes();
    let ch = d.at("m_Channels").list();
    let size = |c: &Val| (c.at("dimension").i() & 15) as usize * if c.at("format").i() == 1 { 2 } else { 4 };
    let stride = ch.iter().filter(|c| c.at("dimension").i() & 15 > 0).map(|c| c.at("offset").i() as usize + size(c)).max().unwrap_or(0).div_ceil(4) * 4;
    let grab = |k: usize, want: usize| -> Vec<Value> {
        let Some(c) = ch.get(k).filter(|c| c.at("dimension").i() & 15 >= want as i64) else { return vec![] };
        let (off, half) = (c.at("offset").i() as usize, c.at("format").i() == 1);
        let mut o = vec![];
        for i in 0..n {
            for j in 0..want {
                let p = i * stride + off;
                let f = if half {
                    raw.get(p + j * 2..p + j * 2 + 2).map_or(0.0, |b| from_half(u16::from_le_bytes([b[0], b[1]])))
                } else {
                    raw.get(p + j * 4..p + j * 4 + 4).map_or(0.0, |b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
                };
                o.push(num(f));
            }
        }
        o
    };
    let ix = v.at("m_IndexBuffer").bytes();
    let tri: Vec<u32> = if v.at("m_IndexFormat").i() == 0 {
        ix.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]]) as u32).collect()
    } else {
        ix.chunks_exact(4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect()
    };
    if n == 0 || raw.len() < n * stride || tri.iter().any(|&i| i as usize >= n) {
        return Err(format!("{}: shape layout not understood", v.at("m_Name").s()));
    }
    Ok(json!({"v": grab(0, 3), "n": grab(1, 3), "uv": grab(4, 2), "i": tri}))
}
fn from_half(h: u16) -> f32 {
    let (s, e, m) = (h >> 15, (h >> 10 & 31) as i32, (h & 1023) as f32);
    let v = if e == 0 { m / 1024.0 * 2f32.powi(-14) } else { (1.0 + m / 1024.0) * 2f32.powi(e - 15) };
    if s == 1 { -v } else { v }
}

pub fn crc(s: &str) -> u32 {
    let mut c = !0u32;
    for b in s.bytes() {
        c ^= b as u32;
        for _ in 0..8 {
            c = c >> 1 ^ (0xedb8_8320 & (c & 1).wrapping_neg());
        }
    }
    !c
}

/// A clip as tracks: which part, which property, and pieces `[start, a, b, c, d]`
/// of the curve `((a*t + b)*t + c)*t + d` counted from each start.
fn clip(v: &Val, paths: &HashMap<u32, usize>, floats: &[&str]) -> Value {
    let m = v.at("m_MuscleClip");
    let c = m.at("m_Clip").at("data");
    let s = c.at("m_StreamedClip");
    let count = s.at("curveCount").i() as usize;
    let fixed: Vec<f32> = c.at("m_ConstantClip").at("data").list().iter().map(|v| v.f()).collect();
    let mut curves: Vec<Vec<Value>> = vec![vec![]; count + fixed.len()];
    let w: Vec<u32> = s.at("data").list().iter().map(|v| v.i() as u32).collect();
    let mut p = 0;
    while p + 1 < w.len() {
        let (t, n) = (f32::from_bits(w[p]), w[p + 1] as usize);
        p += 2;
        for _ in 0..n {
            if p + 5 > w.len() {
                break;
            }
            let k = w[p] as usize;
            let q: Vec<Value> = w[p + 1..p + 5].iter().map(|b| num(f32::from_bits(*b))).collect();
            p += 5;
            if let Some(c) = curves.get_mut(k) {
                let mut piece = vec![num(t)];
                piece.extend(q);
                c.push(Value::Array(piece));
            }
        }
    }
    for (i, f) in fixed.iter().enumerate() {
        curves[count + i] = vec![json!([0, 0, 0, 0, num(*f)])];
    }
    let mut tracks = vec![];
    let mut at = 0;
    for b in v.at("m_ClipBindingConstant").at("genericBindings").list() {
        let (class, attr, custom) = (b.at("typeID").i(), b.at("attribute").i() as u32, b.at("customType").i());
        let n = match (class, attr) {
            (4, 1 | 3 | 4) => 3,
            (4, 2) => 4,
            _ => 1,
        };
        let what = match (class, attr) {
            (4, 1) => "pos".to_string(),
            (4, 2) => "rot".to_string(),
            (4, 3) => "scale".to_string(),
            (4, 4) => "euler".to_string(),
            (1, a) if a == crc("m_IsActive") => "on".to_string(),
            (198, a) if a == crc("simulationSpeed") => "speed".to_string(),
            (212, a) if custom == 0 => ["r", "g", "b", "a"].iter().find(|c| crc(&format!("m_Color.{c}")) == a).map_or(String::new(), |c| format!("col.{c}")),
            (114, a) => [("backgroundScale", "back.size"), ("backgroundAlpha", "back.cover")].iter().find(|n| crc(n.0) == a).map_or(String::new(), |n| n.1.to_string()),
            (_, a) if custom == 22 => floats.iter().find(|f| crc(f) & 0x0fff_ffff == a & 0x0fff_ffff).map_or(String::new(), |f| f.to_string()),
            _ => String::new(),
        };
        if let (Some(&node), false) = (paths.get(&(b.at("path").i() as u32)), what.is_empty()) {
            tracks.push(json!({"node": node, "what": what, "c": curves.get(at..at + n).unwrap_or(&[])}));
        }
        at += n;
    }
    json!({"end": num(m.at("m_StopTime").f()), "loop": m.at("m_LoopTime").i(), "tracks": tracks})
}

const FLOATS: &[&str] = &[
    "_AEmission", "_AlphaEdgeMax", "_AlphaEdgeMin", "_AlphaMask", "_AlphaReductionLevel", "_BaseOffsetX", "_BaseOffsetY", "_BaseScrollX", "_BaseScrollY", "_BuiltInTime",
    "_CenterX", "_CenterY", "_ColorReductionLevel", "_Cull", "_CutOffThreshold", "_DissolveOffset", "_Dst", "_Edge", "_EffectAmount", "_ElapsedSec", "_Emission", "_MOffsetX", "_MOffsetY", "_MTileX", "_MTileY",
    "_MaskScrollX", "_MaskScrollY", "_NOffsetX", "_NOffsetY", "_NTileX", "_NTileY", "_NoiseScale", "_NoiseScrollX", "_NoiseScrollY", "_PixelScale", "_Src", "_TileX", "_TileY",
    "_Transparency", "_UVScale", "_Whiteness",
];

pub struct Pictures {
    pub names: HashMap<i64, String>,
    pub used: BTreeMap<String, i64>,
}

struct One<'a> {
    recs: HashMap<i64, (i32, Val)>,
    nodes: Vec<Value>,
    index: HashMap<i64, usize>,
    mats: Vec<Value>,
    mat_no: HashMap<i64, usize>,
    pics: &'a mut Pictures,
    meshes: Meshes,
    flying: Vec<(usize, i64)>,
    /// The part that shows the picture of the field, when a fight opens.
    /// The parts that show the field: the picture itself and its black sheet.
    shot: Vec<i64>,
}

impl One<'_> {
    fn rec(&self, id: i64) -> Option<&(i32, Val)> {
        self.recs.get(&id)
    }
    fn parts(&self, object: &Val) -> Vec<i64> {
        object.at("m_Component").list().iter().map(|c| c.at("component").link().0).collect()
    }
    fn material(&mut self, link: &Val) -> Value {
        let id = link.link().0;
        if let Some(n) = self.mat_no.get(&id) {
            return json!(n);
        }
        let Some((MATERIAL, m)) = self.rec(id).cloned() else { return Value::Null };
        let p = m.at("m_SavedProperties");
        let mut o = Map::new();
        // Drawn by a rule of its own instead of the common one, on the picture
        // of the field.
        let rule = m.at("m_Shader").link();
        if rule.1 {
            o.insert("own".into(), json!(self.rec(rule.0).map_or("", |s| s.1.at("m_ParsedForm").at("m_Name").s())));
        }
        for (k, f) in [("tex", "_MainTex"), ("mask", "_MaskTex"), ("noise", "_NoiseTex")].into_iter().filter(|_| !rule.1) {
            if let Some(t) = p.at("m_TexEnvs").list().iter().find(|t| t.at("first").s() == f) {
                let id = t.at("second").at("m_Texture").link().0;
                if let Some(n) = self.pics.names.get(&id).cloned() {
                    self.pics.used.insert(n.clone(), id);
                    let (s, f) = (t.at("second").at("m_Scale"), t.at("second").at("m_Offset"));
                    o.insert(k.into(), json!([n, num(s.at("x").f()), num(s.at("y").f()), num(f.at("x").f()), num(f.at("y").f())]));
                }
            }
        }
        o.insert("keys".into(), json!(m.at("m_ShaderKeywords").s().split_whitespace().map(|k| k.trim_end_matches("_ON")).collect::<Vec<_>>()));
        o.insert("queue".into(), json!(m.at("m_CustomRenderQueue").i()));
        for f in p.at("m_Floats").list() {
            if FLOATS.contains(&f.at("first").s()) {
                o.insert(f.at("first").s().into(), num(f.at("second").f()));
            }
        }
        for f in p.at("m_Colors").list() {
            if matches!(f.at("first").s(), "_GradientBlackColor" | "_GradientWhiteColor" | "_AlphaEdgeColor") {
                o.insert(f.at("first").s().into(), rgba(f.at("second")));
            }
        }
        self.mats.push(Value::Object(o));
        self.mat_no.insert(id, self.mats.len() - 1);
        json!(self.mats.len() - 1)
    }

    fn walk(&mut self, object: i64, parent: i64, path: &str, paths: &mut Vec<(usize, String)>) {
        let Some((OBJECT, o)) = self.rec(object).cloned() else { return };
        let me = self.nodes.len();
        let name = o.at("m_Name").s().to_string();
        let path = if parent < 0 { String::new() } else if path.is_empty() { name.clone() } else { format!("{path}/{name}") };
        paths.push((me, path.clone()));
        self.nodes.push(json!({"name": name, "up": parent, "on": o.at("m_IsActive").i()}));
        self.index.insert(object, me);
        let mut kids = vec![];
        let mut fx = vec![];
        for id in self.parts(&o) {
            let Some((class, v)) = self.rec(id).cloned() else { continue };
            self.index.insert(id, me);
            match class {
                PLACE => {
                    let q = v.at("m_LocalRotation");
                    self.nodes[me]["pos"] = xyz(v.at("m_LocalPosition"));
                    self.nodes[me]["rot"] = json!([num(q.at("x").f()), num(q.at("y").f()), num(q.at("z").f()), num(q.at("w").f())]);
                    self.nodes[me]["scale"] = xyz(v.at("m_LocalScale"));
                    kids = v.at("m_Children").list().iter().map(|c| c.link().0).collect();
                }
                // The camera a map effect is filmed with: how far it sees.
                CAMERA => self.nodes[me]["ortho"] = num(v.at("orthographic size").f().max(v.at("m_OrthographicSize").f())),
                SYSTEM => self.nodes[me]["ps"] = system(&v, &mut self.meshes),
                SYSTEM_DRAW => {
                    let mats: Vec<Value> = v.at("m_Materials").list().iter().map(|m| self.material(m)).collect();
                    let mode = v.at("m_RenderMode").i();
                    let mut d = json!({"on": v.at("m_Enabled").i(), "mode": mode, "mats": mats, "order": v.at("m_SortingOrder").i(), "layer": v.at("m_SortingLayer").i(),
                        "sort": v.at("m_SortMode").i(), "fudge": num(v.at("m_SortingFudge").f()), "vscale": num(v.at("m_VelocityScale").f()), "lscale": num(v.at("m_LengthScale").f()),
                        "align": v.at("m_RenderAlignment").i(), "pivot": xyz(v.at("m_Pivot")), "flip": xyz(v.at("m_Flip")), "maxsize": num(v.at("m_MaxParticleSize").f())});
                    if mode == 4 {
                        let l: Vec<Value> = ["m_Mesh", "m_Mesh1", "m_Mesh2", "m_Mesh3"].iter().filter(|k| v.at(k).link().0 != 0).map(|k| json!(self.meshes.name(v.at(k)))).collect();
                        d["meshes"] = json!(l);
                    }
                    self.nodes[me]["draw"] = d;
                }
                MESH_DRAW => {
                    let mats: Vec<Value> = v.at("m_Materials").list().iter().map(|m| self.material(m)).collect();
                    self.nodes[me]["solid"] = json!({"on": v.at("m_Enabled").i(), "mats": mats, "order": v.at("m_SortingOrder").i()});
                }
                SPRITE_DRAW => {
                    let mat = v.at("m_Materials").list().first().map_or(Value::Null, |m| self.material(m));
                    let mut d = json!({"on": v.at("m_Enabled").i(), "mat": mat, "order": v.at("m_SortingOrder").i(), "col": rgba(v.at("m_Color"))});
                    let pic = self.rec(v.at("m_Sprite").link().0).filter(|_| !self.shot.contains(&id)).cloned();
                    if let Some((SPRITE, p)) = pic {
                        let (r, k) = (p.at("m_Rect"), p.at("m_PixelsToUnits").f().max(1e-3));
                        let t = p.at("m_RD").at("texture").link().0;
                        if let Some(n) = self.pics.names.get(&t).cloned() {
                            self.pics.used.insert(n.clone(), t);
                            d["pic"] = json!([n, num(r.at("width").f() / k), num(r.at("height").f() / k)]);
                        }
                    }
                    self.nodes[me]["flat"] = d;
                }
                MESH_OF => self.nodes[me]["mesh"] = json!(self.meshes.name(v.at("m_Mesh"))),
                RIBBON => {
                    let mats: Vec<Value> = v.at("m_Materials").list().iter().map(|m| self.material(m)).collect();
                    let p = v.at("m_Parameters");
                    self.nodes[me]["ribbon"] = json!({"on": v.at("m_Enabled").i(), "mats": mats, "order": v.at("m_SortingOrder").i(), "life": num(v.at("m_Time").f()),
                        "gap": num(v.at("m_MinVertexDistance").f()), "width": {"s": num(p.at("widthMultiplier").f()), "k": keys(p.at("widthCurve"))}, "cols": {"g": shades(p.at("colorGradient"))}});
                }
                ANIMATOR => {
                    let c = v.at("m_Controller").link().0;
                    if let Some((CONTROL, c)) = self.rec(c) {
                        fx = c.at("m_AnimationClips").list().iter().map(|l| l.link().0).collect::<Vec<_>>();
                    }
                }
                SCRIPTED => {
                    let k = self.rec(v.at("m_Script").link().0).map_or("", |s| s.1.at("m_ClassName").s()).to_string();
                    if k == "EffectPositionInfo" {
                        self.nodes[me]["place"] = json!({"use": v.at("usageType").i(), "layer": v.at("selectedCameraType").i(), "at": v.at("positionType").i(),
                            "delay": num(v.at("delayViewTime").f()), "once": v.at("isUnique").i(), "big": v.at("isScaleUp").i()});
                    } else if k == "EffectReactionInspector" {
                        let e = v.at("effectProperty");
                        let (s, c, w) = (e.at("shaderProperty"), e.at("cameraProperty"), e.at("cruveProperty"));
                        let mut r = json!({"type": v.at("currentType").i(), "delay": num(e.at("delayTime").f()), "time": num(e.at("playTime").f()), "fade": keys(e.at("fade")),
                            "who": e.at("targetType").i(), "again": e.at("isRepert").i(), "tint": shades(s.at("TintColor")), "weight": num(s.at("TintWeight").f()),
                            "c1": rgba(s.at("DamageColor1")), "c2": rgba(s.at("DamageColor2")), "cweight": num(s.at("DamageWeight").f()), "cspeed": num(s.at("DamageSpeed").f()),
                            "shake": c.at("shakerType").i(), "each": num(c.at("Duration").f()), "over": rgba(s.at("OverrideTargetColor")),
                            "invert": num(e.at("backGroundProperty").at("NegaPosiWeight").f())});
                        // What it did stays when its time is over.
                        if e.at("isNotReset").i() == 1 {
                            r["keep"] = json!(1);
                        }
                        // Dissolve: a picture says which dots go first, a
                        // curve how much is left.
                        if v.at("currentType").i() == 36 {
                            let t = e.at("dissolveProperty").at("texture").link().0;
                            if let Some(n) = self.pics.names.get(&t).cloned() {
                                self.pics.used.insert(n.clone(), t);
                                r["melt"] = json!([n, keys(e.at("dissolveProperty").at("alpha"))]);
                            }
                        }
                        // MoveCharaProg: away from its place along curves.
                        if v.at("currentType").i() == 14 {
                            let m = e.at("moveProperty");
                            r["sway"] = json!({"x": keys(m.at("x")), "y": keys(m.at("y")), "far": [num(m.at("maxPosition").at("x").f()), num(m.at("maxPosition").at("y").f())],
                                "round": m.at("x").at("m_PostInfinity").i()});
                        }
                        if v.at("currentType").i() == 11 {
                            // something thrown from one side to the other
                            r["fly"] = json!({"x": keys(w.at("animationCurveX")), "y": keys(w.at("animationCurveY")), "from": w.at("startPositionType").i(),
                                "to": w.at("endPositionType").i(), "turn": w.at("isTurn").i()});
                            self.flying.push((me, w.at("curvePrefab").link().0));
                        }
                        // What a story fight has someone do: a pose, or a move
                        // from one place to another along curves.
                        let kind = v.at("currentType").i();
                        if matches!(kind, 16 | 32) {
                            r["pose"] = json!([e.at("motion").i(), e.at("isSpriteReverse").i(), e.at("isNotReset").i(), e.at("changeMotion").i()]);
                        }
                        let path = match kind {
                            24 | 35 => e.at("moveCharaV2Property"),
                            28 => e.at("targetMoveProperty"),
                            44 => e.at("moveCharaV2IgnoreSelfTargetProperty"),
                            _ => v.at("none"),
                        };
                        if matches!(kind, 24 | 28 | 35 | 44) {
                            let two = |k: &str| json!([num(path.at(k).at("x").f()), num(path.at(k).at("y").f())]);
                            r["go"] = json!({"x": keys(path.at("x")), "y": keys(path.at("y")), "from": path.at("startTargetType").i(), "to": path.at("endTargetType").i(),
                                "a": two("startDirectPosition"), "b": two("endDirectPosition"), "a2": two("startInjectionPosition"), "b2": two("endInjectionPosition"),
                                "high": num(path.at("parabolaValue").f()), "at": path.at("endPositionType").i(), "keep": e.at("isNotReset").i()});
                        }
                        let l = self.nodes[me].as_object_mut().unwrap().entry("react").or_insert(json!([]));
                        l.as_array_mut().unwrap().push(r);
                    }
                }
                _ => {}
            }
        }
        let first = paths.len() - 1;
        for k in kids {
            let next = self.rec(k).map_or(0, |v| v.1.at("m_GameObject").link().0);
            self.walk(next, me as i64, &path, paths);
        }
        if let Some((CLIP, c)) = fx.first().and_then(|c| self.rec(*c)).cloned() {
            // track names count from the animated part itself
            let skip = if path.is_empty() { 0 } else { path.len() + 1 };
            let under = paths[first..].iter().map(|(n, p)| (crc(p.get(skip..).unwrap_or("")), *n)).collect();
            self.nodes[me]["clip"] = clip(&c, &under, FLOATS);
        }
    }
}

/// One whole effect as text, or why it couldn't be read.
pub fn effect(b: &Bundle, pics: &mut Pictures, shapes: &mut BTreeMap<String, i64>) -> Result<String, String> {
    let mut recs = HashMap::new();
    for o in &b.objs {
        if [OBJECT, CAMERA, PLACE, MATERIAL, MESH_DRAW, MESH_OF, CLIP, CONTROL, ANIMATOR, RIBBON, SCRIPTED, SCRIPT, SYSTEM, SYSTEM_DRAW, SPRITE_DRAW, SPRITE, SHADER].contains(&o.class) {
            recs.insert(o.id, (o.class, b.record(o)?));
        }
    }
    let root = recs.iter().find(|(_, r)| r.0 == OBJECT && matches!(r.1.at("m_Name").s(), "EffectPrefab" | "EncountPrefab")).map(|r| *r.0).ok_or("no effect inside")?;
    let shot = recs.values().filter(|r| r.0 == SCRIPTED).flat_map(|r| ["screenshotRenderer", "blackfilterRenderer"].map(|n| r.1.at(n).link().0)).filter(|l| *l != 0).collect();
    let mut x = One { shot, recs, nodes: vec![], index: HashMap::new(), mats: vec![], mat_no: HashMap::new(), pics, meshes: Meshes::default(), flying: vec![] };
    x.walk(root, -1, "", &mut vec![]);
    for (n, id) in std::mem::take(&mut x.flying) {
        let at = x.nodes.len();
        x.walk(id, -1, "", &mut vec![]);
        for r in x.nodes[n]["react"].as_array_mut().into_iter().flatten().filter(|r| r["fly"].is_object()) {
            r["fly"]["node"] = json!(at);
        }
    }
    // Links between parts become places in the list.
    for (id, o) in &x.recs {
        let (SYSTEM, Some(&me)) = (o.0, x.index.get(id)) else { continue };
        let m = o.1.at("SubModule");
        if !m.at("enabled").yes() {
            continue;
        }
        let l: Vec<Value> = m
            .at("subEmitters")
            .list()
            .iter()
            .filter_map(|e| Some(json!([x.index.get(&e.at("emitter").link().0)?, e.at("type").i(), e.at("properties").i(), num(e.at("emitProbability").f())])))
            .collect();
        x.nodes[me]["ps"]["subs"] = json!(l);
    }
    // A few carry their shapes with them; the rest come from the common ones.
    let (own, common): (BTreeMap<String, i64>, BTreeMap<String, i64>) = std::mem::take(&mut x.meshes.want).into_iter().partition(|(_, id)| b.get(*id).is_some_and(|o| o.class == MESH));
    shapes.extend(common);
    let mut all = json!({"nodes": x.nodes, "mats": x.mats});
    if !own.is_empty() {
        all["shapes"] = own.iter().map(|(n, id)| Ok((n.clone(), shape(b, *id)?))).collect::<Result<Map<String, Value>, String>>()?.into();
    }
    serde_json::to_string(&all).map_err(|e| e.to_string())
}

pub fn pictures(b: &Bundle) -> Result<Pictures, String> {
    let mut names = HashMap::new();
    for o in b.objs.iter().filter(|o| o.class == TEXTURE) {
        names.insert(o.id, b.texture_name(o)?.to_lowercase());
    }
    Ok(Pictures { names, used: BTreeMap::new() })
}
/// How a picture is read beyond its edge and between its dots.
pub fn picture_mode(b: &Bundle, o: &Obj) -> Result<String, String> {
    let r = b.record(o)?;
    let s = r.at("m_TextureSettings");
    Ok(format!("{},{},{}", s.at("m_FilterMode").i(), s.at("m_WrapU").i(), s.at("m_WrapV").i()))
}

pub fn shape(b: &Bundle, id: i64) -> Result<Value, String> {
    let o = b.get(id).filter(|o| o.class == MESH).ok_or("shape missing")?;
    mesh(&b.record(o)?)
}
