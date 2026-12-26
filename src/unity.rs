//! Reader for the asset bundles of the installed game (UnityFS, 2019.4 layouts).
//! Only plain bundles are opened. Anything that isn't a plain bundle is refused.
use std::collections::HashMap;
use std::rc::Rc;

pub struct Rd<'a> {
    pub b: &'a [u8],
    pub p: usize,
    pub big: bool,
}

type R<T> = Result<T, String>;

impl<'a> Rd<'a> {
    pub fn new(b: &'a [u8], big: bool) -> Self {
        Rd { b, p: 0, big }
    }
    pub fn take(&mut self, n: usize) -> R<&'a [u8]> {
        let e = self.p.checked_add(n).ok_or("overflow")?;
        if e > self.b.len() {
            return Err(format!("read past end ({} + {} > {})", self.p, n, self.b.len()));
        }
        let s = &self.b[self.p..e];
        self.p = e;
        Ok(s)
    }
    pub fn u8(&mut self) -> R<u8> {
        Ok(self.take(1)?[0])
    }
    pub fn u16(&mut self) -> R<u16> {
        let a: [u8; 2] = self.take(2)?.try_into().unwrap();
        Ok(if self.big { u16::from_be_bytes(a) } else { u16::from_le_bytes(a) })
    }
    pub fn u32(&mut self) -> R<u32> {
        let a: [u8; 4] = self.take(4)?.try_into().unwrap();
        Ok(if self.big { u32::from_be_bytes(a) } else { u32::from_le_bytes(a) })
    }
    pub fn i32(&mut self) -> R<i32> {
        Ok(self.u32()? as i32)
    }
    pub fn u64(&mut self) -> R<u64> {
        let a: [u8; 8] = self.take(8)?.try_into().unwrap();
        Ok(if self.big { u64::from_be_bytes(a) } else { u64::from_le_bytes(a) })
    }
    pub fn i64(&mut self) -> R<i64> {
        Ok(self.u64()? as i64)
    }
    pub fn f32(&mut self) -> R<f32> {
        Ok(f32::from_bits(self.u32()?))
    }
    pub fn cstr(&mut self) -> R<String> {
        let s = self.p;
        while self.u8()? != 0 {}
        Ok(String::from_utf8_lossy(&self.b[s..self.p - 1]).into_owned())
    }
    pub fn align(&mut self, n: usize) {
        self.p = self.p.div_ceil(n) * n;
    }
    pub fn bytes(&mut self) -> R<&'a [u8]> {
        let n = self.u32()? as usize;
        let s = self.take(n)?;
        self.align(4);
        Ok(s)
    }
    pub fn string(&mut self) -> R<String> {
        Ok(String::from_utf8_lossy(self.bytes()?).into_owned())
    }
    fn pptr(&mut self) -> R<(i32, i64)> {
        Ok((self.i32()?, self.i64()?))
    }
}

pub fn lz4(src: &[u8], out_len: usize) -> R<Vec<u8>> {
    let mut o: Vec<u8> = Vec::with_capacity(out_len);
    let mut i = 0;
    let bad = || "damaged compressed block".to_string();
    while i < src.len() {
        let t = src[i];
        i += 1;
        let mut lit = (t >> 4) as usize;
        if lit == 15 {
            loop {
                let b = *src.get(i).ok_or_else(bad)?;
                i += 1;
                lit += b as usize;
                if b != 255 {
                    break;
                }
            }
        }
        o.extend_from_slice(src.get(i..i + lit).ok_or_else(bad)?);
        i += lit;
        if i >= src.len() {
            break;
        }
        let off = *src.get(i).ok_or_else(bad)? as usize | (*src.get(i + 1).ok_or_else(bad)? as usize) << 8;
        i += 2;
        let mut len = (t & 15) as usize;
        if len == 15 {
            loop {
                let b = *src.get(i).ok_or_else(bad)?;
                i += 1;
                len += b as usize;
                if b != 255 {
                    break;
                }
            }
        }
        len += 4;
        if off == 0 || off > o.len() {
            return Err(bad());
        }
        let s = o.len() - off;
        for k in 0..len {
            let v = o[s + k];
            o.push(v);
        }
    }
    if o.len() != out_len {
        return Err(bad());
    }
    Ok(o)
}

pub struct Obj {
    pub id: i64,
    pub class: i32,
    kind: usize,
    start: usize,
    size: usize,
}

pub struct Bundle {
    files: Vec<(String, Vec<u8>)>,
    main: usize,
    pub objs: Vec<Obj>,
    /// container path -> object ids
    pub container: Vec<(String, i64)>,
    /// Field layouts the bundle carries about its own records.
    layouts: Vec<Option<Node>>,
}

/// One field of a record's layout.
struct Node {
    kind: String,
    name: Rc<str>,
    align: bool,
    kids: Vec<Node>,
}

/// A record read with the layout stored beside it.
#[derive(Clone, Debug)]
pub enum Val {
    I(i64),
    F(f32),
    S(String),
    B(Vec<u8>),
    L(Vec<Val>),
    O(Vec<(Rc<str>, Val)>),
}
const NONE: &Val = &Val::I(0);

impl Val {
    /// A field; one that isn't there reads as 0.
    pub fn at(&self, k: &str) -> &Val {
        match self {
            Val::O(v) => v.iter().find(|f| &*f.0 == k).map_or(NONE, |f| &f.1),
            _ => NONE,
        }
    }
    pub fn list(&self) -> &[Val] {
        match self {
            Val::L(v) => v,
            _ => &[],
        }
    }
    pub fn i(&self) -> i64 {
        match self {
            Val::I(v) => *v,
            Val::F(v) => *v as i64,
            _ => 0,
        }
    }
    pub fn f(&self) -> f32 {
        match self {
            Val::I(v) => *v as f32,
            Val::F(v) => *v,
            _ => 0.0,
        }
    }
    pub fn yes(&self) -> bool {
        self.i() != 0
    }
    pub fn s(&self) -> &str {
        match self {
            Val::S(v) => v,
            _ => "",
        }
    }
    pub fn bytes(&self) -> &[u8] {
        match self {
            Val::B(v) => v,
            _ => &[],
        }
    }
    /// The record number a reference points to, and whether it is in the same bundle.
    pub fn link(&self) -> (i64, bool) {
        (self.at("m_PathID").i(), self.at("m_FileID").i() == 0)
    }
}

/// Field names that layouts refer to by number instead of spelling out.
const WORDS: &str = "AABB|AnimationClip|AnimationCurve|AnimationState|Array|Base|BitField|bitset|bool|char|ColorRGBA|Component|data|deque|double|dynamic_array|FastPropertyName|first|float|Font|GameObject|Generic Mono|GradientNEW|GUID|GUIStyle|int|list|long long|map|Matrix4x4f|MdFour|MonoBehaviour|MonoScript|m_ByteSize|m_Curve|m_EditorClassIdentifier|m_EditorHideFlags|m_Enabled|m_ExtensionPtr|m_GameObject|m_Index|m_IsArray|m_IsStatic|m_MetaFlag|m_Name|m_ObjectHideFlags|m_PrefabInternal|m_PrefabParentObject|m_Script|m_StaticEditorFlags|m_Type|m_Version|Object|pair|PPtr<Component>|PPtr<GameObject>|PPtr<Material>|PPtr<MonoBehaviour>|PPtr<MonoScript>|PPtr<Object>|PPtr<Prefab>|PPtr<Sprite>|PPtr<TextAsset>|PPtr<Texture>|PPtr<Texture2D>|PPtr<Transform>|Prefab|Quaternionf|Rectf|RectInt|RectOffset|second|set|short|size|SInt16|SInt32|SInt64|SInt8|staticvector|string|TextAsset|TextMesh|Texture|Texture2D|Transform|TypelessData|UInt16|UInt32|UInt64|UInt8|unsigned int|unsigned long long|unsigned short|vector|Vector2f|Vector3f|Vector4f|m_ScriptingClassIdentifier|Gradient|Type*|int2_storage|int3_storage|BoundsInt|m_CorrespondingSourceObject|m_PrefabInstance|m_PrefabAsset|FileSize|Hash128|";

fn layout(nodes: &[u8], strs: &[u8], big: bool) -> R<Node> {
    let word = |o: u32| -> String {
        let b = if o >> 31 == 1 { WORDS.as_bytes() } else { strs };
        let r = b.get((o & 0x7fff_ffff) as usize..).unwrap_or(&[]);
        let n = r.iter().position(|c| *c == 0 || *c == b'|').unwrap_or(r.len());
        String::from_utf8_lossy(&r[..n]).into_owned()
    };
    let mut open: Vec<Node> = vec![];
    fn close(open: &mut Vec<Node>, to: usize) {
        while open.len() > to {
            let n = open.pop().unwrap();
            open.last_mut().unwrap().kids.push(n);
        }
    }
    for n in nodes.chunks_exact(32) {
        let mut r = Rd::new(n, big);
        r.u16()?;
        let level = r.u8()? as usize;
        r.u8()?;
        let (kind, name) = (word(r.u32()?), word(r.u32()?));
        r.take(8)?;
        let align = r.u32()? & 0x4000 != 0;
        if level > open.len() || (level == 0) != open.is_empty() {
            return Err("bad record layout".into());
        }
        if level > 0 {
            close(&mut open, level);
        }
        open.push(Node { kind, name: name.into(), align, kids: vec![] });
    }
    close(&mut open, 1);
    open.pop().ok_or("empty record layout".into())
}

fn read_val(n: &Node, r: &mut Rd) -> R<Val> {
    let v = match n.kind.as_str() {
        "SInt8" => Val::I(r.u8()? as i8 as i64),
        "UInt8" | "char" | "bool" => Val::I(r.u8()? as i64),
        "short" | "SInt16" => Val::I(r.u16()? as i16 as i64),
        "UInt16" | "unsigned short" => Val::I(r.u16()? as i64),
        "int" | "SInt32" => Val::I(r.i32()? as i64),
        "unsigned int" | "UInt32" | "Type*" => Val::I(r.u32()? as i64),
        "long long" | "SInt64" | "UInt64" | "unsigned long long" | "FileSize" => Val::I(r.i64()?),
        "float" => Val::F(r.f32()?),
        "double" => Val::F(f64::from_bits(r.u64()?) as f32),
        "string" => Val::S(r.string()?),
        "TypelessData" => Val::B(r.bytes()?.to_vec()),
        _ if n.kids.len() == 1 && n.kids[0].kind == "Array" => {
            let a = &n.kids[0];
            let e = a.kids.get(1).ok_or("bad list layout")?;
            let count = r.u32()? as usize;
            let v = if matches!(e.kind.as_str(), "UInt8" | "char") {
                Val::B(r.take(count)?.to_vec())
            } else {
                let mut l = Vec::with_capacity(count.min(4096));
                for _ in 0..count {
                    l.push(read_val(e, r)?);
                }
                Val::L(l)
            };
            if a.align {
                r.align(4);
            }
            v
        }
        _ => Val::O(n.kids.iter().map(|k| Ok((k.name.clone(), read_val(k, r)?))).collect::<R<_>>()?),
    };
    if n.align {
        r.align(4);
    }
    Ok(v)
}

pub struct Image {
    pub w: usize,
    pub h: usize,
    /// RGBA, top row first
    pub px: Vec<u8>,
}

#[derive(Clone)]
pub struct SpriteRef {
    pub name: String,
    pub id: i64,
    pub w: f32,
    pub h: f32,
    key: ([u32; 4], i64),
    tex: i64,
    rect: [f32; 4],
    off: [f32; 2],
    settings: u32,
    /// the outline mesh Unity draws, as triangles in picture dots counted from the bottom left
    tris: Vec<[f32; 6]>,
}

impl SpriteRef {
    /// Its sheet, its box there (from the bottom left) and how far that box
    /// is moved in the whole picture.
    pub fn on_sheet(&self) -> (i64, [f32; 4], [f32; 2]) {
        (self.tex, self.rect, self.off)
    }
}

pub const TEXT: i32 = 49;
pub const TEXTURE: i32 = 28;
pub const SPRITE: i32 = 213;
pub const ATLAS: i32 = 687078895;
const BUNDLE: i32 = 142;

impl Bundle {
    pub fn open(path: &std::path::Path) -> R<Bundle> {
        let raw = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::parse(&raw).map_err(|e| format!("{}: {e}", path.display()))
    }

    fn parse(raw: &[u8]) -> R<Bundle> {
        if !raw.starts_with(b"UnityFS\0") {
            return Err("not a plain asset bundle (it may be locked), leaving it closed".into());
        }
        let mut r = Rd::new(raw, true);
        r.cstr()?;
        let ver = r.u32()?;
        r.cstr()?;
        r.cstr()?;
        r.u64()?;
        let (cz, uz, flags) = (r.u32()? as usize, r.u32()? as usize, r.u32()?);
        if ver >= 7 {
            r.align(16);
        }
        let dec = |m: u32, d: &[u8], n: usize| -> R<Vec<u8>> {
            match m {
                0 => Ok(d.to_vec()),
                2 | 3 => lz4(d, n),
                k => Err(format!("compression kind {k} isn't supported")),
            }
        };
        let info = if flags & 0x80 != 0 {
            dec(flags & 0x3f, raw.get(raw.len() - cz..).ok_or("short file")?, uz)?
        } else {
            dec(flags & 0x3f, r.take(cz)?, uz)?
        };
        let mut h = Rd::new(&info, true);
        h.take(16)?;
        let n = h.u32()?;
        let mut data = Vec::new();
        for _ in 0..n {
            let (u, c, f) = (h.u32()? as usize, h.u32()? as usize, h.u16()?);
            data.extend(dec(f as u32 & 0x3f, r.take(c)?, u)?);
        }
        let n = h.u32()?;
        let mut files = Vec::new();
        for _ in 0..n {
            let (o, s, _f, name) = (h.u64()? as usize, h.u64()? as usize, h.u32()?, h.cstr()?);
            files.push((name, data.get(o..o + s).ok_or("bad node")?.to_vec()));
        }
        let main = files.iter().position(|f| !f.0.ends_with(".resS") && !f.0.ends_with(".resource")).ok_or("empty bundle")?;
        let mut b = Bundle { files, main, objs: vec![], container: vec![], layouts: vec![] };
        b.read_serialized()?;
        Ok(b)
    }

    fn read_serialized(&mut self) -> R<()> {
        let d = &self.files[self.main].1;
        let mut r = Rd::new(d, true);
        r.u32()?;
        r.u32()?;
        let version = r.u32()?;
        let data_off = r.u32()? as usize;
        let big = r.u8()? != 0;
        r.take(3)?;
        if version != 21 {
            return Err(format!("asset layout {version} isn't the one this extractor knows (21)"));
        }
        r.big = big;
        r.cstr()?;
        r.i32()?;
        let tree = r.u8()? != 0;
        let nt = r.i32()?;
        let mut types = vec![];
        let mut layouts = vec![];
        for _ in 0..nt {
            let class = r.i32()?;
            r.u8()?;
            let script = r.u16()? as i16;
            let _ = script;
            if class == 114 {
                r.take(16)?;
            }
            r.take(16)?;
            if tree {
                let (nodes, strs) = (r.u32()? as usize, r.u32()? as usize);
                let (nb, sb) = (r.take(nodes * 32)?, r.take(strs)?);
                let deps = r.u32()? as usize;
                r.take(deps * 4)?;
                layouts.push(layout(nb, sb, big).ok());
            } else {
                layouts.push(None);
            }
            types.push(class);
        }
        let n = r.i32()?;
        let mut objs = vec![];
        for _ in 0..n {
            r.align(4);
            let (id, start, size, ty) = (r.i64()?, r.u32()? as usize, r.u32()? as usize, r.u32()? as usize);
            objs.push(Obj { id, class: *types.get(ty).ok_or("bad type index")?, kind: ty, start: start + data_off, size });
        }
        self.objs = objs;
        self.layouts = layouts;
        let mut cont = vec![];
        if let Some(o) = self.objs.iter().find(|o| o.class == BUNDLE) {
            let mut r = self.reader(o)?;
            r.string()?;
            let n = r.u32()? as usize;
            r.take(n * 12)?;
            for _ in 0..r.u32()? {
                let path = r.string()?;
                r.u32()?;
                r.u32()?;
                cont.push((path, r.pptr()?.1));
            }
        }
        self.container = cont;
        Ok(())
    }

    fn reader(&self, o: &Obj) -> R<Rd<'_>> {
        let d = &self.files[self.main].1;
        Ok(Rd::new(d.get(o.start..o.start + o.size).ok_or("bad object")?, false))
    }

    pub fn get(&self, id: i64) -> Option<&Obj> {
        self.objs.iter().find(|o| o.id == id)
    }

    /// A whole record, field by field.
    pub fn record(&self, o: &Obj) -> R<Val> {
        let l = self.layouts.get(o.kind).and_then(|l| l.as_ref()).ok_or("this record has no layout")?;
        read_val(l, &mut self.reader(o)?)
    }

    pub fn text(&self, o: &Obj) -> R<(String, &[u8])> {
        let mut r = self.reader(o)?;
        let n = r.string()?;
        Ok((n, r.bytes()?))
    }

    pub fn texture_name(&self, o: &Obj) -> R<String> {
        self.reader(o)?.string()
    }

    pub fn texture(&self, o: &Obj) -> R<Image> {
        let mut r = self.reader(o)?;
        r.string()?;
        r.i32()?;
        r.u8()?;
        r.align(4);
        let (w, h, _sz, fmt) = (r.u32()? as usize, r.u32()? as usize, r.u32()?, r.u32()?);
        r.u32()?;
        r.take(4)?;
        r.align(4);
        r.take(4 * 3 + 24 + 8)?;
        let inline = r.bytes()?;
        let (off, size, path) = (r.u32()? as usize, r.u32()? as usize, r.string()?);
        let data = if size > 0 {
            let base = path.rsplit('/').next().unwrap_or("");
            let f = self.files.iter().find(|f| f.0 == base).ok_or_else(|| format!("missing picture data {base}"))?;
            f.1.get(off..off + size).ok_or("bad picture data")?
        } else {
            inline
        };
        let mut px = decode_tex(fmt, w, h, data)?;
        // stored bottom row first
        let row = w * 4;
        for y in 0..h / 2 {
            let (a, b) = px.split_at_mut((h - 1 - y) * row);
            a[y * row..(y + 1) * row].swap_with_slice(&mut b[..row]);
        }
        Ok(Image { w, h, px })
    }

    pub fn sprite(&self, o: &Obj) -> R<SpriteRef> {
        let mut r = self.reader(o)?;
        let name = r.string()?;
        let rect = [r.f32()?, r.f32()?, r.f32()?, r.f32()?];
        r.take(8 + 16)?;
        let ppu = r.f32()?;
        let pivot = [r.f32()?, r.f32()?];
        r.take(4)?;
        r.u8()?;
        r.align(4);
        let guid = [r.u32()?, r.u32()?, r.u32()?, r.u32()?];
        let key = (guid, r.i64()?);
        for _ in 0..r.u32()? {
            r.string()?;
        }
        r.pptr()?;
        let tex = r.pptr()?.1;
        r.pptr()?;
        for _ in 0..r.u32()? {
            r.pptr()?;
            r.string()?;
        }
        let n = r.u32()? as usize;
        r.take(n * 48)?;
        let index = r.bytes()?;
        r.align(4);
        let verts = r.u32()? as usize;
        let n = r.u32()? as usize;
        let chans = r.take(n * 4)?;
        let data = r.bytes()?;
        r.align(4);
        let tris = mesh_tris(index, verts, chans, data, ppu, [pivot[0] * rect[2], pivot[1] * rect[3]]);
        let n = r.u32()? as usize;
        r.take(n * 64)?;
        let tr = [r.f32()?, r.f32()?, r.f32()?, r.f32()?];
        let off = [r.f32()?, r.f32()?];
        r.take(8)?;
        let settings = r.u32()?;
        Ok(SpriteRef { name, id: o.id, w: rect[2], h: rect[3], key, tex, rect: tr, off, settings, tris })
    }

    /// All sprites with their place in the packed sheet filled in.
    pub fn sprites(&self) -> R<Vec<SpriteRef>> {
        let mut map: HashMap<([u32; 4], i64), (i64, [f32; 4], [f32; 2], u32)> = HashMap::new();
        for o in self.objs.iter().filter(|o| o.class == ATLAS) {
            let mut r = self.reader(o)?;
            r.string()?;
            let n = r.u32()? as usize;
            r.take(n * 12)?;
            for _ in 0..r.u32()? {
                r.string()?;
            }
            for _ in 0..r.u32()? {
                let g = [r.u32()?, r.u32()?, r.u32()?, r.u32()?];
                let k = (g, r.i64()?);
                let t = r.pptr()?.1;
                r.pptr()?;
                let rect = [r.f32()?, r.f32()?, r.f32()?, r.f32()?];
                let off = [r.f32()?, r.f32()?];
                r.take(8 + 16 + 4)?;
                map.insert(k, (t, rect, off, r.u32()?));
            }
        }
        let mut v = vec![];
        for o in self.objs.iter().filter(|o| o.class == SPRITE) {
            let mut s = self.sprite(o)?;
            if let Some(m) = map.get(&s.key) {
                s.tex = m.0;
                s.rect = m.1;
                s.off = m.2;
                s.settings = m.3;
            }
            v.push(s);
        }
        Ok(v)
    }

    pub fn sprite_image(&self, s: &SpriteRef, cache: &mut HashMap<i64, Image>) -> R<Image> {
        if !cache.contains_key(&s.tex) {
            let o = self.get(s.tex).ok_or_else(|| format!("sheet for {} is in another bundle", s.name))?;
            cache.insert(s.tex, self.texture(o)?);
        }
        let t = &cache[&s.tex];
        let (w, h) = (s.w.round().max(1.0) as usize, s.h.round().max(1.0) as usize);
        let mut px = vec![0u8; w * h * 4];
        let (rx, ry) = (s.rect[0].floor() as i64, s.rect[1].floor() as i64);
        let (rw, rh) = ((s.rect[0] + s.rect[2]).ceil() as i64 - rx, (s.rect[1] + s.rect[3]).ceil() as i64 - ry);
        let (ox, oy) = (s.off[0].floor() as i64, s.off[1].floor() as i64);
        let rot = if s.settings & 1 != 0 { (s.settings >> 2) & 15 } else { 0 };
        // Alone on its sheet: no neighbours to keep out.
        let alone = rw as usize + 2 >= t.w && rh as usize + 2 >= t.h;
        for y in 0..rh {
            for x in 0..rw {
                // sheet coordinates count from the bottom
                let (sx, sy) = match rot {
                    1 => (rw - 1 - x, y),
                    2 => (x, rh - 1 - y),
                    3 => (rw - 1 - x, rh - 1 - y),
                    _ => (x, y),
                };
                let (tx, ty) = (rx + sx, t.h as i64 - 1 - (ry + sy));
                let (dx, dy) = (ox + x, h as i64 - 1 - (oy + y));
                if tx < 0 || ty < 0 || tx >= t.w as i64 || ty >= t.h as i64 || dx < 0 || dy < 0 || dx >= w as i64 || dy >= h as i64 {
                    continue;
                }
                // tightly packed sheets put neighbours inside the box: keep only what the mesh covers
                if !alone && !s.tris.is_empty() && !s.tris.iter().any(|t| inside(t, (ox + x) as f32 + 0.5, (oy + y) as f32 + 0.5)) {
                    continue;
                }
                let (a, b) = ((ty as usize * t.w + tx as usize) * 4, (dy as usize * w + dx as usize) * 4);
                px[b..b + 4].copy_from_slice(&t.px[a..a + 4]);
            }
        }
        Ok(Image { w, h, px })
    }
}

/// Triangles of a sprite's mesh in dots of its picture, from the bottom left. Empty when unreadable.
fn mesh_tris(index: &[u8], verts: usize, chans: &[u8], data: &[u8], ppu: f32, pivot: [f32; 2]) -> Vec<[f32; 6]> {
    const SIZE: [usize; 12] = [4, 2, 1, 1, 2, 2, 1, 1, 2, 2, 4, 4];
    if chans.len() < 4 || chans[0] != 0 || chans[2] != 0 || chans[3] & 15 < 2 {
        return vec![];
    }
    let stride: usize = chans.chunks(4).filter(|c| c[0] == 0 && c[3] & 15 > 0).map(|c| SIZE.get(c[2] as usize).unwrap_or(&4) * (c[3] & 15) as usize).sum();
    let off = chans[1] as usize;
    let pos = |i: usize| -> Option<[f32; 2]> {
        let at = i * stride + off;
        let f = |k: usize| data.get(at + k..at + k + 4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]));
        Some([f(0)? * ppu + pivot[0], f(4)? * ppu + pivot[1]])
    };
    let mut out = vec![];
    for t in index.chunks_exact(6) {
        let ix = [0, 2, 4].map(|k| u16::from_le_bytes([t[k], t[k + 1]]) as usize);
        if ix.iter().any(|&i| i >= verts) {
            return vec![];
        }
        let (Some(a), Some(b), Some(c)) = (pos(ix[0]), pos(ix[1]), pos(ix[2])) else { return vec![] };
        out.push([a[0], a[1], b[0], b[1], c[0], c[1]]);
    }
    out
}

fn inside(t: &[f32; 6], x: f32, y: f32) -> bool {
    let e = |ax: f32, ay: f32, bx: f32, by: f32| (bx - ax) * (y - ay) - (by - ay) * (x - ax);
    let (d1, d2, d3) = (e(t[0], t[1], t[2], t[3]), e(t[2], t[3], t[4], t[5]), e(t[4], t[5], t[0], t[1]));
    let eps = 1e-3;
    !((d1 < -eps || d2 < -eps || d3 < -eps) && (d1 > eps || d2 > eps || d3 > eps))
}

fn c565(c: u16) -> [u8; 3] {
    let (r, g, b) = ((c >> 11) as u32, (c >> 5 & 63) as u32, (c & 31) as u32);
    [(r << 3 | r >> 2) as u8, (g << 2 | g >> 4) as u8, (b << 3 | b >> 2) as u8]
}

fn decode_tex(fmt: u32, w: usize, h: usize, d: &[u8]) -> R<Vec<u8>> {
    let mut o = vec![255u8; w * h * 4];
    let need = |n: usize| if d.len() < n { Err("short picture".to_string()) } else { Ok(()) };
    match fmt {
        1 => {
            need(w * h)?;
            for i in 0..w * h {
                o[i * 4..i * 4 + 4].copy_from_slice(&[255, 255, 255, d[i]]);
            }
        }
        3 => {
            need(w * h * 3)?;
            for i in 0..w * h {
                o[i * 4..i * 4 + 3].copy_from_slice(&d[i * 3..i * 3 + 3]);
            }
        }
        4 => {
            need(w * h * 4)?;
            o.copy_from_slice(&d[..w * h * 4]);
        }
        5 => {
            need(w * h * 4)?;
            for i in 0..w * h {
                let s = &d[i * 4..i * 4 + 4];
                o[i * 4..i * 4 + 4].copy_from_slice(&[s[1], s[2], s[3], s[0]]);
            }
        }
        10 | 12 => {
            let bs = if fmt == 10 { 8 } else { 16 };
            let (bw, bh) = (w.div_ceil(4), h.div_ceil(4));
            need(bw * bh * bs)?;
            for by in 0..bh {
                for bx in 0..bw {
                    let b = &d[(by * bw + bx) * bs..][..bs];
                    let c = &b[bs - 8..];
                    let (c0, c1) = (u16::from_le_bytes([c[0], c[1]]), u16::from_le_bytes([c[2], c[3]]));
                    let (a, e) = (c565(c0), c565(c1));
                    let mix = |p: u32, q: u32, t: u32| {
                        let mut v = [0u8; 3];
                        for i in 0..3 {
                            v[i] = ((a[i] as u32 * p + e[i] as u32 * q) / t) as u8;
                        }
                        v
                    };
                    let four = fmt == 12 || c0 > c1;
                    let pal = if four { [a, e, mix(2, 1, 3), mix(1, 2, 3)] } else { [a, e, mix(1, 1, 2), [0; 3]] };
                    let idx = u32::from_le_bytes([c[4], c[5], c[6], c[7]]);
                    let (a0, a1) = (b[0] as u32, b[1] as u32);
                    let abits = b[2..8].iter().rev().fold(0u64, |v, x| v << 8 | *x as u64);
                    for y in 0..4 {
                        for x in 0..4 {
                            let (px, py) = (bx * 4 + x, by * 4 + y);
                            if px >= w || py >= h {
                                continue;
                            }
                            let i = y * 4 + x;
                            let k = (idx >> (i * 2) & 3) as usize;
                            let q = &mut o[(py * w + px) * 4..][..4];
                            q[..3].copy_from_slice(&pal[k]);
                            q[3] = if fmt == 12 {
                                let n = (abits >> (i * 3) & 7) as u32;
                                (match n {
                                    0 => a0,
                                    1 => a1,
                                    n if a0 > a1 => ((8 - n) * a0 + (n - 1) * a1) / 7,
                                    6 => 0,
                                    7 => 255,
                                    n => ((6 - n) * a0 + (n - 1) * a1) / 5,
                                }) as u8
                            } else if !four && k == 3 {
                                0
                            } else {
                                255
                            };
                        }
                    }
                }
            }
        }
        f => return Err(format!("picture format {f} isn't supported")),
    }
    Ok(o)
}

