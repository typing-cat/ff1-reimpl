// AnimLogger: a BepInEx 6 (IL2CPP) plugin for the original game.
//
// Works in all six FINAL FANTASY Pixel Remaster games (same Unity 2019.4 engine);
// it tells them apart by the install folder's name.
//
// While recording it writes, frame by frame, what is on screen: every sprite and
// UI picture with its screen rectangle, position, scale, rotation, flip, colour,
// draw order, sprite/texture name, material and shader, plus animator states and
// cameras. To keep files small only what changed since the last frame is written.
//
// Keys (polled from Windows/Wine, so they work whatever input system the game uses):
//   F9  start / stop recording
//   F10 drop a marker ("that looked wrong just now")
//   F11 write a full snapshot of everything on screen now
//   F6  take a screenshot
//   F7  start / stop a burst of screenshots (one every frame until pressed again)
//
// Screenshots: <Screenshots.Folder>/<ff1..ff6>/<date>-<time>.png, bursts as
// <date>-<time>-burst-0001.png ... with <date>-<time>-burst.txt listing each
// shot's frame and game time.  (Empty folder = BepInEx/screenshots.)
//
// Output: BepInEx/anim-logs/<date>-<time>.jsonl (one JSON object per line).
// Line kinds ("k"):
//   head   recording started: screen size, game version info, settings
//   f      a new frame: frame number, game time, unscaled time, delta, time scale, scene
//   spr    a SpriteRenderer          ui  a UI Image / RawImage
//   mesh   a MeshRenderer (battle bodies, effects drawn as meshes; texture, uv, screen box)
//   fx     a particle system with live particles (screen box of its particles)
//   anim   an Animator state         cam a camera
//   gone   an object from earlier frames is no longer drawn
//   mark   F10 marker                end recording stopped
using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Runtime.InteropServices;
using System.Text;
using BepInEx;
using BepInEx.Configuration;
using BepInEx.Logging;
using BepInEx.Unity.IL2CPP;
using Il2CppInterop.Runtime.InteropTypes.Arrays;
using UnityEngine;
using UnityEngine.UI;

namespace AnimLogger
{
    [BepInPlugin("craftanything.animlogger", "AnimLogger", "1.0.0")]
    public class Plugin : BasePlugin
    {
        internal static ManualLogSource L;
        internal static ConfigEntry<int> KeyToggle, KeyMark, KeySnap, MaxSeconds, KeyShot, KeyBurst, BurstMax;
        internal static ConfigEntry<bool> IncludeHidden, LogAnimators, LogCameras;
        internal static ConfigEntry<string> OutDir, ShotDir;

        public override void Load()
        {
            L = Log;
            KeyToggle = Config.Bind("Keys", "Toggle", 0x78, "Windows key code that starts/stops recording (0x78 = F9)");
            KeyMark = Config.Bind("Keys", "Marker", 0x79, "Windows key code that drops a marker (0x79 = F10)");
            KeySnap = Config.Bind("Keys", "Snapshot", 0x7A, "Windows key code that writes a full snapshot (0x7A = F11)");
            MaxSeconds = Config.Bind("Recording", "MaxSeconds", 120, "Recording stops by itself after this many seconds (0 = never)");
            IncludeHidden = Config.Bind("Recording", "IncludeHidden", false, "Also log disabled renderers and fully transparent pictures");
            LogAnimators = Config.Bind("Recording", "Animators", true, "Log Animator state changes");
            LogCameras = Config.Bind("Recording", "Cameras", true, "Log camera position and zoom");
            OutDir = Config.Bind("Recording", "Folder", "", "Where logs go (empty = BepInEx/anim-logs)");
            KeyShot = Config.Bind("Screenshots", "Single", 0x75, "Windows key code that takes one screenshot (0x75 = F6)");
            KeyBurst = Config.Bind("Screenshots", "Burst", 0x76, "Windows key code that starts/stops a burst of screenshots, one every frame (0x76 = F7)");
            BurstMax = Config.Bind("Screenshots", "BurstMaxShots", 3000, "A burst stops by itself after this many pictures (0 = never)");
            ShotDir = Config.Bind("Screenshots", "Folder", "", "Where screenshots go; a folder per game (ff1 ... ff6) is made inside (empty = BepInEx/screenshots)");
            AddComponent<Recorder>();
            try { Driver.Init(new HarmonyLib.Harmony("craftanything.animlogger.driver")); }
            catch (Exception e) { L.LogError("Driver could not start: " + e); }
            L.LogInfo("AnimLogger ready in " + Core.Game() + ": F9 start/stop recording, F10 marker, F11 full snapshot, F6 screenshot, F7 burst on/off");
        }
    }

    // The only class injected into the game: it forwards Unity's per-frame calls to Core,
    // a plain C# class, so none of the helpers below has to cross into IL2CPP.
    public class Recorder : MonoBehaviour
    {
        public Recorder(IntPtr ptr) : base(ptr) { }
        public void Update() { Core.I.Update(); Driver.Update(); }
        public void LateUpdate() { Core.I.LateUpdate(); }
        public void OnDestroy() { Core.I.End("game closed"); }
        public void OnApplicationQuit() { Core.I.End("game closed"); }
    }

    internal sealed class Core
    {
        internal static readonly Core I = new Core();

        [DllImport("user32.dll")]
        static extern short GetAsyncKeyState(int vKey);

        static readonly CultureInfo Inv = CultureInfo.InvariantCulture;

        StreamWriter _w;
        string _file;
        float _startUnscaled;
        int _frames, _lines, _marks;
        readonly Dictionary<int, string> _last = new Dictionary<int, string>();
        readonly HashSet<int> _seen = new HashSet<int>();
        readonly Dictionary<int, string> _paths = new Dictionary<int, string>();
        readonly bool[] _down = new bool[5];
        // burst of screenshots: file name start, pictures taken, index file
        string _burst;
        int _burstN;
        StreamWriter _burstIdx;
        static string _game;
        bool _snapNext;
        readonly StringBuilder _sb = new StringBuilder(512);
        readonly Il2CppStructArray<Vector3> _corners = new Il2CppStructArray<Vector3>(4);
        readonly List<UnityEngine.Camera> _cams = new List<UnityEngine.Camera>();

        bool Pressed(int slot, int vk)
        {
            bool now;
            try { now = (GetAsyncKeyState(vk) & 0x8000) != 0; } catch { now = false; }
            bool edge = now && !_down[slot];
            _down[slot] = now;
            return edge;
        }

        internal void Update()
        {
            try
            {
                if (Pressed(0, Plugin.KeyToggle.Value)) { if (_w == null) Begin(); else End("key"); }
                if (Pressed(1, Plugin.KeyMark.Value)) Mark();
                if (Pressed(2, Plugin.KeySnap.Value)) { if (_w == null) Begin(); _snapNext = true; }
                if (Pressed(3, Plugin.KeyShot.Value)) Shot();
                if (Pressed(4, Plugin.KeyBurst.Value)) { if (_burst == null) BurstBegin(); else BurstEnd("key"); }
            }
            catch (Exception e) { Plugin.L.LogError("AnimLogger key handling: " + e); }
        }

        // LateUpdate runs after animations and scripts have moved things this frame.
        internal void LateUpdate()
        {
            if (_burst != null)
            {
                try { BurstShot(); }
                catch (Exception e) { Plugin.L.LogError("AnimLogger burst stopped after an error: " + e); BurstEnd("error"); }
            }
            if (_w == null) return;
            try
            {
                int max = Plugin.MaxSeconds.Value;
                if (max > 0 && Time.unscaledTime - _startUnscaled > max) { End("time limit"); return; }
                Frame();
            }
            catch (Exception e)
            {
                Plugin.L.LogError("AnimLogger stopped after an error: " + e);
                End("error");
            }
        }

        // ---- which game is running ----------------------------------------------
        // "FINAL FANTASY IV PR" (install folder) or "FINAL FANTASY IV_Data" -> "ff4".
        internal static string Game()
        {
            if (_game != null) return _game;
            var names = new List<string>();
            try { names.Add(Path.GetFileName(Paths.GameRootPath.TrimEnd('/', '\\'))); } catch { }
            try { names.Add(Path.GetFileName(Path.GetDirectoryName(Application.dataPath + "/x"))); } catch { }
            try { names.Add(Application.productName); } catch { }
            foreach (var n in names)
            {
                if (string.IsNullOrEmpty(n)) continue;
                var u = n.ToUpperInvariant();
                int at = u.IndexOf("FINAL FANTASY", StringComparison.Ordinal);
                if (at < 0) continue;
                var rest = u.Substring(at + 13).Replace("_DATA", " ").Replace(" PR", " ").Trim();
                var word = rest.Split(' ')[0];
                string[] roman = { "", "II", "III", "IV", "V", "VI" };
                int i = Array.IndexOf(roman, word);
                if (i >= 0) return _game = "ff" + (i + 1);
            }
            return _game = "ff";
        }

        // ---- screenshots -------------------------------------------------------
        static string ShotFolder()
        {
            string dir = Plugin.ShotDir.Value;
            if (string.IsNullOrWhiteSpace(dir)) dir = Path.Combine(Paths.BepInExRootPath, "screenshots");
            dir = Path.Combine(dir, Game());
            Directory.CreateDirectory(dir);
            return dir;
        }

        static string Stamp() => DateTime.Now.ToString("yyyyMMdd-HHmmss-fff", Inv);

        // Unity writes the picture at the end of this frame, whole screen, as PNG.
        void Shot()
        {
            var file = Path.Combine(ShotFolder(), Stamp() + ".png");
            ScreenCapture.CaptureScreenshot(file);
            if (_w != null) Line("{\"k\":\"shot\",\"file\":" + Q(Path.GetFileName(file)) + ",\"frame\":" + Time.frameCount + ",\"gt\":" + F(Time.time, 4) + "}");
            Plugin.L.LogInfo("AnimLogger screenshot: " + file);
        }

        // For the driver: a screenshot to a given file, and bursts to a given name.
        internal void ShotTo(string file)
        {
            ScreenCapture.CaptureScreenshot(file);
            if (_w != null) Line("{\"k\":\"shot\",\"file\":" + Q(Path.GetFileName(file)) + ",\"frame\":" + Time.frameCount + ",\"gt\":" + F(Time.time, 4) + "}");
        }
        internal void BurstTo(string prefix) { BurstEnd("new burst"); BurstBegin(prefix); }
        internal void BurstStop() => BurstEnd("driver");
        internal void Start() { if (_w == null) Begin(); }
        internal void MarkNow() => Mark();

        void BurstBegin(string prefix = null)
        {
            _burst = prefix ?? Path.Combine(ShotFolder(), Stamp() + "-burst");
            _burstN = 0;
            _burstIdx = new StreamWriter(_burst + ".txt", false, new UTF8Encoding(false));
            _burstIdx.WriteLine("# picture  frame  game-time(s)  unscaled-time(s)");
            if (_w != null) Line("{\"k\":\"burst\",\"file\":" + Q(Path.GetFileName(_burst)) + ",\"frame\":" + Time.frameCount + "}");
            Plugin.L.LogInfo("AnimLogger burst started: " + _burst + "-NNNN.png (press F7 again to stop)");
        }

        void BurstShot()
        {
            _burstN++;
            var name = _burst + "-" + _burstN.ToString("0000", Inv) + ".png";
            ScreenCapture.CaptureScreenshot(name);
            _burstIdx.WriteLine(Path.GetFileName(name) + "  " + Time.frameCount + "  " + F(Time.time, 4) + "  " + F(Time.unscaledTime, 4));
            int max = Plugin.BurstMax.Value;
            if (max > 0 && _burstN >= max) BurstEnd("limit of " + max + " pictures");
        }

        void BurstEnd(string why)
        {
            if (_burst == null) return;
            try { _burstIdx?.Flush(); _burstIdx?.Dispose(); } catch { }
            Plugin.L.LogInfo("AnimLogger burst stopped (" + why + "): " + _burstN + " pictures, " + _burst + "-NNNN.png");
            _burst = null;
            _burstIdx = null;
        }

        void Begin()
        {
            string dir = Plugin.OutDir.Value;
            if (string.IsNullOrWhiteSpace(dir)) dir = Path.Combine(Paths.BepInExRootPath, "anim-logs");
            Directory.CreateDirectory(dir);
            _file = Path.Combine(dir, DateTime.Now.ToString("yyyyMMdd-HHmmss", Inv) + ".jsonl");
            _w = new StreamWriter(_file, false, new UTF8Encoding(false), 1 << 16);
            _last.Clear(); _paths.Clear();
            _frames = 0; _lines = 0; _marks = 0;
            _startUnscaled = Time.unscaledTime;
            _snapNext = true;
            Line("{\"k\":\"head\",\"game\":" + Q(Game()) + ",\"screen\":[" + Screen.width + "," + Screen.height + "],\"unity\":" + Q(Application.unityVersion)
                 + ",\"version\":" + Q(Application.version) + ",\"targetFps\":" + Application.targetFrameRate
                 + ",\"vsync\":" + QualitySettings.vSyncCount + ",\"fixedDt\":" + F(Time.fixedDeltaTime, 5)
                 + ",\"started\":" + Q(DateTime.Now.ToString("o", Inv)) + "}");
            Plugin.L.LogInfo("AnimLogger recording to " + _file);
        }

        internal void End(string why)
        {
            if (why == "game closed") BurstEnd(why);
            if (_w == null) return;
            try
            {
                Line("{\"k\":\"end\",\"why\":" + Q(why) + ",\"frames\":" + _frames + ",\"lines\":" + _lines + ",\"marks\":" + _marks + "}");
                _w.Flush(); _w.Dispose();
            }
            catch { }
            _w = null;
            Plugin.L.LogInfo("AnimLogger stopped (" + why + "): " + _frames + " frames, " + _marks + " markers in " + _file);
        }

        void Mark()
        {
            if (_w == null) { Plugin.L.LogInfo("AnimLogger: press F9 to record before dropping a marker"); return; }
            _marks++;
            Line("{\"k\":\"mark\",\"n\":" + _marks + ",\"frame\":" + Time.frameCount + ",\"t\":" + F(Time.unscaledTime - _startUnscaled, 4) + "}");
            _w.Flush();
            Plugin.L.LogInfo("AnimLogger marker " + _marks + " at frame " + Time.frameCount);
        }

        void Frame()
        {
            _frames++;
            bool full = _snapNext;
            _snapNext = false;
            if (full) _last.Clear();
            string scene = "";
            try { scene = UnityEngine.SceneManagement.SceneManager.GetActiveScene().name; } catch { }
            Line("{\"k\":\"f\",\"n\":" + Time.frameCount + ",\"t\":" + F(Time.unscaledTime - _startUnscaled, 4)
                 + ",\"gt\":" + F(Time.time, 4) + ",\"dt\":" + F(Time.unscaledDeltaTime, 5)
                 + ",\"ts\":" + F(Time.timeScale, 3) + ",\"scene\":" + Q(scene) + (full ? ",\"full\":1" : "") + "}");

            _seen.Clear();
            _cams.Clear();
            foreach (var c in UnityEngine.Camera.allCameras) if (c != null) _cams.Add(c);
            if (Plugin.LogCameras.Value)
                foreach (var c in _cams) if (c != null) Emit(c.GetInstanceID(), CamLine(c));
            foreach (var sr in UnityEngine.Object.FindObjectsOfType<SpriteRenderer>())
                if (sr != null) Emit(sr.GetInstanceID(), SpriteLine(sr));
            foreach (var img in UnityEngine.Object.FindObjectsOfType<Image>())
                if (img != null) Emit(img.GetInstanceID(), ImageLine(img));
            foreach (var raw in UnityEngine.Object.FindObjectsOfType<RawImage>())
                if (raw != null) Emit(raw.GetInstanceID(), RawLine(raw));
            // Battle bodies, effects and other pictures drawn as meshes, and
            // particle systems (where an effect starts and how far it goes).
            foreach (var mr in UnityEngine.Object.FindObjectsOfType<MeshRenderer>())
                if (mr != null) Emit(mr.GetInstanceID(), MeshLine(mr));
            foreach (var ps in UnityEngine.Object.FindObjectsOfType<ParticleSystemRenderer>())
                if (ps != null) Emit(ps.GetInstanceID(), ParticleLine(ps));
            if (Plugin.LogAnimators.Value)
                foreach (var a in UnityEngine.Object.FindObjectsOfType<Animator>())
                    if (a != null) Emit(a.GetInstanceID(), AnimLine(a));

            // objects that were logged before but aren't drawn now
            List<int> gone = null;
            foreach (var id in _last.Keys) if (!_seen.Contains(id)) (gone ??= new List<int>()).Add(id);
            if (gone != null)
                foreach (var id in gone)
                {
                    _last.Remove(id);
                    Line("{\"k\":\"gone\",\"id\":" + id + "}");
                }
        }

        void Emit(int id, string body)
        {
            if (body == null) return; // hidden: treated as not drawn
            _seen.Add(id);
            if (_last.TryGetValue(id, out var prev) && prev == body) return;
            _last[id] = body;
            Line("{\"id\":" + id + "," + body + "}");
        }

        string SpriteLine(SpriteRenderer sr)
        {
            var go = sr.gameObject;
            bool on = sr.enabled && go.activeInHierarchy;
            var col = sr.color;
            if (!Plugin.IncludeHidden.Value && (!on || col.a <= 0f)) return null;
            var sp = sr.sprite;
            if (sp == null && !Plugin.IncludeHidden.Value) return null;
            var t = sr.transform;
            _sb.Clear();
            _sb.Append("\"k\":\"spr\",\"path\":").Append(Q(PathOf(t)));
            if (!on) _sb.Append(",\"off\":1");
            AppendSprite(sp);
            var b = sr.bounds;
            AppendScreenRect(b.min, b.max, CamFor(go.layer), false);
            AppendTransform(t);
            if (sr.flipX || sr.flipY) _sb.Append(",\"flip\":\"").Append(sr.flipX ? "x" : "").Append(sr.flipY ? "y" : "").Append('"');
            _sb.Append(",\"col\":").Append(Col(col));
            _sb.Append(",\"order\":").Append(Q(sr.sortingLayerName + "/" + sr.sortingOrder));
            _sb.Append(",\"layer\":").Append(go.layer);
            AppendMaterial(sr.sharedMaterial);
            return _sb.ToString();
        }

        string MeshLine(MeshRenderer mr)
        {
            var go = mr.gameObject;
            bool on = mr.enabled && go.activeInHierarchy;
            if (!Plugin.IncludeHidden.Value && !on) return null;
            var m = mr.sharedMaterial;
            _sb.Clear();
            _sb.Append("\"k\":\"mesh\",\"path\":").Append(Q(PathOf(mr.transform)));
            if (!on) _sb.Append(",\"off\":1");
            try
            {
                if (m != null && m.HasProperty("_MainTex"))
                {
                    var tex = m.mainTexture;
                    if (tex != null) _sb.Append(",\"tex\":").Append(Q(tex.name));
                    var o = m.mainTextureOffset; var sc = m.mainTextureScale;
                    _sb.Append(",\"uv\":[").Append(F(o.x, 4)).Append(',').Append(F(o.y, 4)).Append(',').Append(F(sc.x, 4)).Append(',').Append(F(sc.y, 4)).Append(']');
                }
                var mf = go.GetComponent<MeshFilter>();
                var mesh = mf != null ? mf.sharedMesh : null;
                if (mesh != null)
                {
                    _sb.Append(",\"mesh\":").Append(Q(mesh.name)).Append(",\"verts\":").Append(mesh.vertexCount);
                    var uvs = mesh.uv;
                    if (uvs != null && uvs.Length > 0)
                    {
                        float x0 = 9, y0 = 9, x1 = -9, y1 = -9;
                        foreach (var u in uvs) { x0 = Math.Min(x0, u.x); y0 = Math.Min(y0, u.y); x1 = Math.Max(x1, u.x); y1 = Math.Max(y1, u.y); }
                        _sb.Append(",\"uvBox\":[").Append(F(x0, 4)).Append(',').Append(F(y0, 4)).Append(',').Append(F(x1, 4)).Append(',').Append(F(y1, 4)).Append(']');
                    }
                }
            }
            catch { }
            var b = mr.bounds;
            AppendScreenRect(b.min, b.max, CamFor(go.layer), false);
            AppendTransform(mr.transform);
            _sb.Append(",\"order\":").Append(Q(mr.sortingLayerName + "/" + mr.sortingOrder));
            _sb.Append(",\"layer\":").Append(go.layer);
            AppendMaterial(m);
            return _sb.ToString();
        }

        string ParticleLine(ParticleSystemRenderer pr)
        {
            var go = pr.gameObject;
            if (!pr.enabled || !go.activeInHierarchy) return null;
            var ps = go.GetComponent<ParticleSystem>();
            int n = ps != null ? ps.particleCount : 0;
            if (n == 0) return null;
            _sb.Clear();
            _sb.Append("\"k\":\"fx\",\"path\":").Append(Q(PathOf(pr.transform))).Append(",\"n\":").Append(n);
            var b = pr.bounds;
            AppendScreenRect(b.min, b.max, CamFor(go.layer), false);
            AppendTransform(pr.transform);
            _sb.Append(",\"order\":").Append(Q(pr.sortingLayerName + "/" + pr.sortingOrder));
            _sb.Append(",\"layer\":").Append(go.layer);
            AppendMaterial(pr.sharedMaterial);
            return _sb.ToString();
        }

        string ImageLine(Image img)
        {
            var go = img.gameObject;
            bool on = img.enabled && go.activeInHierarchy;
            var col = img.color;
            if (!Plugin.IncludeHidden.Value && (!on || col.a <= 0f)) return null;
            _sb.Clear();
            _sb.Append("\"k\":\"ui\",\"type\":\"img\",\"path\":").Append(Q(PathOf(img.transform)));
            if (!on) _sb.Append(",\"off\":1");
            AppendSprite(img.sprite);
            AppendUiRect(img.rectTransform, img.canvas);
            AppendTransform(img.transform);
            _sb.Append(",\"col\":").Append(Col(col));
            _sb.Append(",\"fill\":").Append(F(img.fillAmount, 3));
            _sb.Append(",\"imgType\":").Append((int)img.type);
            var cv = img.canvas;
            if (cv != null) _sb.Append(",\"order\":").Append(Q(cv.sortingLayerName + "/" + cv.sortingOrder + "/" + img.transform.GetSiblingIndex()));
            AppendMaterial(img.materialForRendering);
            return _sb.ToString();
        }

        string RawLine(RawImage raw)
        {
            var go = raw.gameObject;
            bool on = raw.enabled && go.activeInHierarchy;
            var col = raw.color;
            if (!Plugin.IncludeHidden.Value && (!on || col.a <= 0f)) return null;
            _sb.Clear();
            _sb.Append("\"k\":\"ui\",\"type\":\"raw\",\"path\":").Append(Q(PathOf(raw.transform)));
            if (!on) _sb.Append(",\"off\":1");
            var tex = raw.texture;
            if (tex != null) _sb.Append(",\"tex\":").Append(Q(tex.name)).Append(",\"texSize\":[").Append(tex.width).Append(',').Append(tex.height).Append(']');
            var uv = raw.uvRect;
            _sb.Append(",\"uv\":[").Append(F(uv.x, 4)).Append(',').Append(F(uv.y, 4)).Append(',').Append(F(uv.width, 4)).Append(',').Append(F(uv.height, 4)).Append(']');
            AppendUiRect(raw.rectTransform, raw.canvas);
            AppendTransform(raw.transform);
            _sb.Append(",\"col\":").Append(Col(col));
            AppendMaterial(raw.materialForRendering);
            return _sb.ToString();
        }

        string AnimLine(Animator a)
        {
            if (!a.isActiveAndEnabled) return Plugin.IncludeHidden.Value ? "\"k\":\"anim\",\"path\":" + Q(PathOf(a.transform)) + ",\"off\":1" : null;
            _sb.Clear();
            _sb.Append("\"k\":\"anim\",\"path\":").Append(Q(PathOf(a.transform)));
            var ctl = a.runtimeAnimatorController;
            if (ctl != null) _sb.Append(",\"ctl\":").Append(Q(ctl.name));
            _sb.Append(",\"speed\":").Append(F(a.speed, 3));
            int layers = a.layerCount;
            _sb.Append(",\"layers\":[");
            for (int i = 0; i < layers && i < 4; i++)
            {
                var st = a.GetCurrentAnimatorStateInfo(i);
                if (i > 0) _sb.Append(',');
                // state hash, clip length (s), loop count so far: the line changes when the
                // state changes or loops, and the frame lines give the exact timing.
                _sb.Append('[').Append(st.fullPathHash).Append(',').Append(F(st.length, 4)).Append(',')
                   .Append((int)Math.Floor(st.normalizedTime)).Append(',').Append(a.IsInTransition(i) ? 1 : 0).Append(']');
            }
            _sb.Append(']');
            return _sb.ToString();
        }

        string CamLine(UnityEngine.Camera c)
        {
            if (!c.isActiveAndEnabled) return null;
            var t = c.transform;
            var p = t.position;
            var r = c.rect;
            var bg = c.backgroundColor;
            return "\"k\":\"cam\",\"path\":" + Q(PathOf(t)) + ",\"pos\":[" + F(p.x, 3) + "," + F(p.y, 3) + "," + F(p.z, 3) + "]"
                   + ",\"rot\":" + F(t.eulerAngles.z, 2)
                   + (c.orthographic ? ",\"ortho\":" + F(c.orthographicSize, 4) : ",\"fov\":" + F(c.fieldOfView, 2))
                   + ",\"depth\":" + F(c.depth, 1) + ",\"mask\":" + c.cullingMask
                   + ",\"view\":[" + F(r.x, 3) + "," + F(r.y, 3) + "," + F(r.width, 3) + "," + F(r.height, 3) + "]"
                   + ",\"px\":[" + c.pixelWidth + "," + c.pixelHeight + "]"
                   + ",\"bg\":" + Col(bg) + ",\"target\":" + (c.targetTexture != null ? Q(c.targetTexture.name) : "null");
        }

        void AppendSprite(Sprite sp)
        {
            if (sp == null) return;
            _sb.Append(",\"sprite\":").Append(Q(sp.name));
            var tex = sp.texture;
            if (tex != null) _sb.Append(",\"tex\":").Append(Q(tex.name));
            var r = sp.rect;
            _sb.Append(",\"rect\":[").Append(F(r.x, 1)).Append(',').Append(F(r.y, 1)).Append(',').Append(F(r.width, 1)).Append(',').Append(F(r.height, 1)).Append(']');
            var pv = sp.pivot;
            _sb.Append(",\"pivot\":[").Append(F(pv.x, 2)).Append(',').Append(F(pv.y, 2)).Append(']');
            _sb.Append(",\"ppu\":").Append(F(sp.pixelsPerUnit, 2));
        }

        void AppendTransform(Transform t)
        {
            var p = t.position;
            var s = t.lossyScale;
            _sb.Append(",\"pos\":[").Append(F(p.x, 3)).Append(',').Append(F(p.y, 3)).Append(',').Append(F(p.z, 3)).Append(']');
            if (Math.Abs(s.x - 1f) > 1e-4f || Math.Abs(s.y - 1f) > 1e-4f)
                _sb.Append(",\"scale\":[").Append(F(s.x, 4)).Append(',').Append(F(s.y, 4)).Append(']');
            float rz = t.eulerAngles.z;
            if (Math.Abs(rz) > 1e-3f && Math.Abs(rz - 360f) > 1e-3f) _sb.Append(",\"rot\":").Append(F(rz, 2));
        }

        // Screen rectangle in pixels, origin top-left, as [x, y, w, h].
        void AppendScreenRect(Vector3 min, Vector3 max, UnityEngine.Camera cam, bool already)
        {
            Vector3 a, b;
            if (already) { a = min; b = max; }
            else if (cam != null) { a = cam.WorldToScreenPoint(min); b = cam.WorldToScreenPoint(max); }
            else return;
            float x0 = Math.Min(a.x, b.x), x1 = Math.Max(a.x, b.x), y0 = Math.Min(a.y, b.y), y1 = Math.Max(a.y, b.y);
            float h = Screen.height;
            _sb.Append(",\"scr\":[").Append(F(x0, 1)).Append(',').Append(F(h - y1, 1)).Append(',').Append(F(x1 - x0, 1)).Append(',').Append(F(y1 - y0, 1)).Append(']');
        }

        void AppendUiRect(RectTransform rt, Canvas cv)
        {
            if (rt == null) return;
            rt.GetWorldCorners(_corners);
            var c0 = _corners[0];
            float x0 = c0.x, y0 = c0.y, z0 = c0.z, x1 = c0.x, y1 = c0.y, z1 = c0.z;
            for (int i = 1; i < 4; i++)
            {
                var c = _corners[i];
                x0 = Math.Min(x0, c.x); y0 = Math.Min(y0, c.y); z0 = Math.Min(z0, c.z);
                x1 = Math.Max(x1, c.x); y1 = Math.Max(y1, c.y); z1 = Math.Max(z1, c.z);
            }
            var min = _corners[0]; min.x = x0; min.y = y0; min.z = z0;
            var max = _corners[0]; max.x = x1; max.y = y1; max.z = z1;
            var root = cv != null ? cv.rootCanvas : null;
            if (root == null || root.renderMode == RenderMode.ScreenSpaceOverlay) AppendScreenRect(min, max, null, true);
            else AppendScreenRect(min, max, root.worldCamera != null ? root.worldCamera : CamFor(rt.gameObject.layer), false);
            var sz = rt.rect;
            _sb.Append(",\"size\":[").Append(F(sz.width, 1)).Append(',').Append(F(sz.height, 1)).Append(']');
        }

        void AppendMaterial(Material m)
        {
            if (m == null) return;
            _sb.Append(",\"mat\":").Append(Q(m.name));
            var sh = m.shader;
            if (sh != null) _sb.Append(",\"shader\":").Append(Q(sh.name));
            try
            {
                if (m.HasProperty("_Color")) _sb.Append(",\"matCol\":").Append(Col(m.color));
                var kw = m.shaderKeywords;
                if (kw != null && kw.Length > 0)
                {
                    _sb.Append(",\"kw\":[");
                    for (int i = 0; i < kw.Length; i++) { if (i > 0) _sb.Append(','); _sb.Append(Q(kw[i])); }
                    _sb.Append(']');
                }
            }
            catch { }
        }

        UnityEngine.Camera CamFor(int layer)
        {
            UnityEngine.Camera best = null;
            foreach (var c in _cams)
                if (c != null && (c.cullingMask & (1 << layer)) != 0 && (best == null || c.depth > best.depth)) best = c;
            return best ?? UnityEngine.Camera.main;
        }

        string PathOf(Transform t)
        {
            int id = t.GetInstanceID();
            if (_paths.TryGetValue(id, out var p)) return p;
            var parts = new List<string>();
            for (var x = t; x != null && parts.Count < 12; x = x.parent) parts.Add(x.name);
            parts.Reverse();
            p = string.Join("/", parts);
            _paths[id] = p;
            return p;
        }

        void Line(string s)
        {
            _w.Write(s);
            _w.Write('\n');
            _lines++;
        }

        static string F(float v, int digits)
        {
            if (float.IsNaN(v) || float.IsInfinity(v)) return "null";
            return Math.Round(v, digits).ToString("0.#####", Inv);
        }

        static string Col(Color c)
        {
            int r = B(c.r), g = B(c.g), b = B(c.b), a = B(c.a);
            return "\"" + r.ToString("x2") + g.ToString("x2") + b.ToString("x2") + a.ToString("x2") + "\"";
        }

        static int B(float v) => (int)Math.Round((v < 0f ? 0f : v > 1f ? 1f : v) * 255f);

        static string Q(string s)
        {
            if (s == null) return "null";
            var sb = new StringBuilder(s.Length + 2);
            sb.Append('"');
            foreach (char ch in s)
            {
                switch (ch)
                {
                    case '"': sb.Append("\\\""); break;
                    case '\\': sb.Append("\\\\"); break;
                    case '\n': sb.Append("\\n"); break;
                    case '\r': sb.Append("\\r"); break;
                    case '\t': sb.Append("\\t"); break;
                    default:
                        if (ch < 0x20) sb.Append("\\u").Append(((int)ch).ToString("x4")); else sb.Append(ch);
                        break;
                }
            }
            sb.Append('"');
            return sb.ToString();
        }
    }
}
