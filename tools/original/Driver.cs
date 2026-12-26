// Driver: lets a script outside the game play it, for the rebuild's self-tests.
//
// The game reads commands from BepInEx/driver/in.txt (the file is taken and
// deleted as soon as it is seen; write a new one for more) and answers in
// BepInEx/driver/out.txt (one line per command done, and what it found).
// BepInEx/driver/state.txt always says whether it is busy, the scene, the map
// and the frame. app/tools/original/drive.sh does all this from the shell.
//
// Nothing happens until the first command arrives. From then on, until the
// game closes, the game never saves (its own Save calls are turned away), so
// the owner's saves stay as they were, and it keeps running when its window
// is not in front.
//
// Commands, one per line (# starts a comment):
//   wait S              do nothing for S seconds (real time)
//   frames N            do nothing for N frames
//   press KEY [S]       hold a game key for S seconds (default 0.1)
//   keys K1 K2 ...      tap keys one after another (two frames each, 0.25 s apart);
//                       Kx3 taps a key three times
//   KEY names: action cancel menu shortcut up down left right switchleft
//              switchright start select pageup pagedown
//   shot PATH           screenshot (a Linux path; .png added if missing)
//   burst PATH | burst off   a screenshot every frame to PATH-0001.png ...
//   rec on | rec off    start / stop an animation log (BepInEx/anim-logs)
//   mark                drop a marker in the animation log
//   texts [WORD]        write every text on screen (only those with WORD)
//   until text WORD [S] wait until a text with WORD is on screen (at most S s, default 30)
//   until scene NAME [S]  wait until the scene's name contains NAME
//   until map [S]       wait until the party stands on a map
//   where               write the scene, the map id and the party's position
//   find WORD           write where shown objects named with WORD (or drawing a
//                       picture so named) are, and their size
//   cameras             write every camera's place and view size
//   speed X             game speed (Time.timeScale), 1 = normal
//   echo WORDS          write WORDS to out.txt (to see where a script has got to)
//   hooks               how often the game asked each input hook so far (which way a screen reads keys)
//   newgame [MAP POINT]  a new game from the title, no save touched, starting there
//                        without the opening scenes
//   party, strong, gil, item, goto, gotocell, battle, get, flags, guards: see State.cs
//                       (put the game at any point of the story)
//   cell X Y [Z]        put the party on a cell of the map (FieldEntity.Init, as a landing does);
//                       Z the level (349 bottom, 249 ground, 149 upper; default: where it is)
//   doors               write the map's doors (GotoMap): cell, where each leads
//   flag CAT N V        set a story flag: CAT ScenarioFlag1..4, TreasureFlag1..3 or another
//                       DataStorage category name without its k
//   script NAME         run one of the current map's scripts by name (EventProcedure.EventRunScript)
//   state               write the main game's state (Player, Event, Battle, Message, ChangeMap ...)
//   until menu [S]      get past the title's first screen to its menu
//   until battle [S]    wait until a battle runs
//   until state NAME [S]  wait until `state` says NAME
//   until free [S]      wait until the party can walk (state Player) for half a second
//   quit                close the game
using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Text;
using HarmonyLib;
using Il2CppSystem.Input;
using UnityEngine;

namespace AnimLogger
{
    internal static class Driver
    {
        static readonly CultureInfo Inv = CultureInfo.InvariantCulture;
        internal static bool Armed;
        static string _dir;
        static float _nextPoll;
        static readonly Queue<string> _todo = new Queue<string>();
        static string _now;            // the command being done
        static float _until;           // when a wait ends (real time)
        static int _untilFrame;
        static float _deadline;
        static Func<bool> _cond;       // an `until` waits for this
        static readonly Queue<(string key, float secs)> _taps = new Queue<(string, float)>();
        static float _nextTap;

        // the key being held: its pointer, the frame it went down, when it lets go
        static IntPtr _held;
        static string _heldName = "";
        static int _downFrame = -1, _upFrame = -1;
        static IntPtr _upKey;
        static float _release;
        static int _releaseFrame;

        internal static void Init(Harmony h)
        {
            _dir = Path.Combine(BepInEx.Paths.BepInExRootPath, "driver");
            try { Directory.CreateDirectory(_dir); } catch { }
            try { File.Delete(Path.Combine(_dir, "in.txt")); } catch { }
            Write("state.txt", "waiting " + Core.Game() + "\n");
            Patch(h, typeof(InputListener), "GetKey", nameof(KeyPost));
            Patch(h, typeof(InputListener), "GetKeyDown", nameof(KeyDownPost));
            Patch(h, typeof(InputListener), "GetKeyUp", nameof(KeyUpPost));
            Patch(h, typeof(InputListener), "AnyKey", nameof(AnyPost));
            Patch(h, typeof(InputListener), "AnyKeyDown", nameof(AnyDownPost));
            // the layer below, which some screens (the title) ask directly; keys by number
            Patch(h, typeof(InputSystemManager), "GetKey", nameof(TypePost));
            Patch(h, typeof(InputSystemManager), "GetKeyDown", nameof(TypeDownPost));
            Patch(h, typeof(InputSystemManager), "GetKeyUp", nameof(TypeUpPost));
            Patch(h, typeof(InputSystemManager), "GetAnyKey", nameof(SysAnyPost));
            Patch(h, typeof(Last.Management.SaveSlotManager), "Save", null, nameof(NoSave));
            Patch(h, typeof(Last.Management.SaveSlotManager), "SaveSlot", null, nameof(NoSave));
            AnimLogger.State.Init(h);
        }

        static void Patch(Harmony h, Type t, string name, string post, string pre = null)
        {
            int n = 0;
            foreach (var m in t.GetMethods())
            {
                if (m.Name != name || m.DeclaringType != t) continue;
                try
                {
                    h.Patch(m, prefix: pre == null ? null : new HarmonyMethod(typeof(Driver).GetMethod(pre, AccessTools.all)),
                               postfix: post == null ? null : new HarmonyMethod(typeof(Driver).GetMethod(post, AccessTools.all)));
                    n++;
                }
                catch (Exception e) { Plugin.L.LogWarning("Driver: could not hook " + t.Name + "." + name + ": " + e.Message); }
            }
            if (n == 0) Plugin.L.LogWarning("Driver: " + t.Name + "." + name + " not found");
        }

        // ---- the game's input, answered for the held key -------------------------
        static bool Is(Key key, IntPtr p) => key != null && p != IntPtr.Zero && key.Pointer == p;
        static void KeyPost(Key key, ref bool __result) { _calls[1]++; if (_layers % 2 == 1 && !__result && Down() && Is(key, _held)) __result = true; }
        static void KeyDownPost(Key key, ref bool __result) { _calls[2]++; if (_layers % 2 == 1 && !__result && Time.frameCount == _downFrame && Is(key, _held)) __result = true; }
        static void KeyUpPost(Key key, ref bool __result) { _calls[3]++; if (_layers % 2 == 1 && !__result && Time.frameCount == _upFrame && Is(key, _upKey)) __result = true; }
        static void AnyPost(ref bool __result) { _calls[4]++; if (_layers % 2 == 1 && Down()) __result = true; }
        static void AnyDownPost(ref bool __result) { _calls[5]++; if (_layers % 2 == 1 && Time.frameCount == _downFrame && _held != IntPtr.Zero) __result = true; }
        // held, from the frame it goes down on (not before: a key held without going down reads as a repeat)
        static bool Down() => _held != IntPtr.Zero && Time.frameCount >= _downFrame;
        static int TypeOf(object[] a) { try { return Convert.ToInt32(a[0]); } catch { return -1; } }
        static void TypePost(object[] __args, ref bool __result) { _calls[6]++; if (_layers >= 2 && !__result && Down() && TypeOf(__args) == _heldType) __result = true; }
        static void TypeDownPost(object[] __args, ref bool __result) { _calls[7]++; if (_layers >= 2 && !__result && Time.frameCount == _downFrame && _held != IntPtr.Zero && TypeOf(__args) == _heldType) __result = true; }
        static void TypeUpPost(object[] __args, ref bool __result) { _calls[8]++; if (_layers >= 2 && !__result && Time.frameCount == _upFrame && TypeOf(__args) == _upType) __result = true; }
        static void SysAnyPost(ref bool __result) { _calls[9]++; if (_layers >= 2 && Down()) __result = true; }
        // how often the game asked each hook: shows which way a screen reads its keys
        static readonly long[] _calls = new long[10];
        static readonly string[] _callNames = { "", "GetKey", "GetKeyDown", "GetKeyUp", "AnyKey", "AnyKeyDown", "System.GetKey", "System.GetKeyDown", "System.GetKeyUp", "System.GetAnyKey" };
        static int _heldType = -1, _upType = -1;
        // which input layers answer for the held key: 1 InputListener, 2 InputSystemManager, 3 both
        static int _layers = 3;
        // InputSystemManager's numbers for the keys (InputActionType)
        static int ActionType(string name)
        {
            switch (name.ToLowerInvariant())
            {
                case "action": case "a": case "ok": case "confirm": return 0;
                case "cancel": case "b": case "back": return 1;
                case "shortcut": return 2;
                case "menu": return 3;
                case "up": return 4;
                case "down": return 5;
                case "left": return 6;
                case "right": return 7;
                case "switchleft": case "l": return 8;
                case "switchright": case "r": return 9;
                case "pageup": return 10;
                case "pagedown": return 11;
                case "start": return 12;
            }
            return -1;
        }
        static bool NoSave()
        {
            if (!Armed) return true;
            Plugin.L.LogWarning("Driver: the game tried to save; refused (self-tests never save)");
            Out("save refused");
            return false;
        }

        static Key KeyOf(string name)
        {
            switch (name.ToLowerInvariant())
            {
                case "action": case "a": case "ok": case "confirm": return Key.Action;
                case "cancel": case "b": case "back": return Key.Cancel;
                case "menu": return Key.Menu;
                case "shortcut": return Key.Shortcut;
                case "up": return Key.Up;
                case "down": return Key.Down;
                case "left": return Key.Left;
                case "right": return Key.Right;
                case "switchleft": case "l": return Key.SwitchLeft;
                case "switchright": case "r": return Key.SwitchRight;
                case "start": return Key.Start;
                case "select": return Key.Select;
                case "pageup": return Key.PageUp;
                case "pagedown": return Key.PageDown;
            }
            return null;
        }

        static bool Hold(string name, float secs)
        {
            var k = KeyOf(name);
            if (k == null) { Out("unknown key " + name); return false; }
            LetGo();
            _held = k.Pointer;
            _heldName = name;
            _heldType = ActionType(name);
            // the game reads the key from the next frame on
            _downFrame = Time.frameCount + 1;
            // a tap (0 s) is two frames: long enough to be seen, too short to repeat
            _release = secs <= 0 ? 0 : Time.unscaledTime + secs;
            _releaseFrame = _downFrame + 2;
            return true;
        }

        static void LetGo()
        {
            if (_held == IntPtr.Zero) return;
            _upKey = _held;
            _upType = _heldType;
            _upFrame = Time.frameCount + 1;
            _held = IntPtr.Zero;
            _heldName = "";
        }

        // ---- each frame -----------------------------------------------------------
        internal static void Update()
        {
            try
            {
                if (_held != IntPtr.Zero && Time.unscaledTime >= _release && Time.frameCount >= _releaseFrame) LetGo();
                if (Time.unscaledTime >= _nextPoll) { _nextPoll = Time.unscaledTime + 0.2f; Poll(); }
                if (!Armed) return;
                AnimLogger.State.BirdFrame(PlayerAt());
                Step();
            }
            catch (Exception e) { Plugin.L.LogError("Driver: " + e); Out("error " + e.Message); _now = null; _cond = null; }
        }

        static void Poll()
        {
            var f = Path.Combine(_dir, "in.txt");
            if (File.Exists(f))
            {
                string[] lines;
                try { lines = File.ReadAllLines(f); File.Delete(f); }
                catch { return; }   // still being written
                if (!Armed)
                {
                    Armed = true;
                    Application.runInBackground = true;
                    Out("ready " + Core.Game());
                }
                foreach (var l in lines)
                {
                    var s = l.Trim();
                    if (s.Length > 0 && !s.StartsWith("#")) _todo.Enqueue(s);
                }
            }
            string scene = "";
            try { scene = UnityEngine.SceneManagement.SceneManager.GetActiveScene().name; } catch { }
            bool busy = _now != null || _todo.Count > 0 || _taps.Count > 0 || _held != IntPtr.Zero;
            Write("state.txt", (Armed ? (busy ? "busy" : "idle") : "waiting") + " " + Core.Game() + " frame " + Time.frameCount
                  + " scene " + scene + " map " + MapId() + (busy ? " doing " + (_now ?? "") + " left " + _todo.Count : "") + "\n");
        }

        static void Step()
        {
            if (_taps.Count > 0)
            {
                if (_held != IntPtr.Zero || Time.unscaledTime < _nextTap) return;
                var (k, s) = _taps.Dequeue();
                Hold(k, s);
                _nextTap = Time.unscaledTime + s + 0.25f;
                return;
            }
            if (_now != null)
            {
                if (_cond != null)
                {
                    bool ok = false;
                    try { ok = _cond(); } catch { }
                    if (ok) { Done("ok"); return; }
                    if (Time.unscaledTime >= _deadline) { Done("timed out"); return; }
                    return;
                }
                if (Time.unscaledTime < _until || Time.frameCount < _untilFrame || _held != IntPtr.Zero) return;
                Done(null);
                return;
            }
            if (_todo.Count == 0) return;
            Begin(_todo.Dequeue());
        }

        // Puts commands before the ones still waiting.
        static void Front(params string[] lines)
        {
            var rest = _todo.ToArray();
            _todo.Clear();
            foreach (var l in lines) _todo.Enqueue(l);
            foreach (var l in rest) _todo.Enqueue(l);
        }


        static void Done(string how)
        {
            Out("done " + _now + (how != null ? " -> " + how : ""));
            _now = null;
            _cond = null;
        }

        static void Begin(string line)
        {
            if (line == "newgame" || line.StartsWith("newgame "))
            {
                Front("until scene Title 60", "until menu 30", "startat " + line.Substring(7), "until started 30", "until free 30", "wait 0.5");
                return;
            }
            _now = line;
            _until = 0; _untilFrame = 0; _cond = null;
            var w = line.Split((char[])null, StringSplitOptions.RemoveEmptyEntries);
            string a(int i) => i < w.Length ? w[i] : "";
            float num(int i, float d) => float.TryParse(a(i), NumberStyles.Float, Inv, out var v) ? v : d;
            string rest(int i) => i < w.Length ? string.Join(" ", w, i, w.Length - i) : "";
            switch (w[0].ToLowerInvariant())
            {
                case "wait": _until = Time.unscaledTime + num(1, 1); break;
                case "frames": _untilFrame = Time.frameCount + (int)num(1, 1); break;
                case "press": case "hold": Hold(a(1), num(2, 0.1f)); break;
                case "keys":
                    for (int i = 1; i < w.Length; i++)
                    {
                        var k = w[i]; int times = 1;
                        int x = k.LastIndexOf('x');
                        if (x > 0 && int.TryParse(k.Substring(x + 1), out var t)) { times = t; k = k.Substring(0, x); }
                        for (int j = 0; j < times; j++) _taps.Enqueue((k, 0f));
                    }
                    break;
                case "shot": Core.I.ShotTo(WinPath(Png(rest(1)))); _untilFrame = Time.frameCount + 2; break;
                case "burst":
                    if (a(1) == "off") Core.I.BurstStop();
                    else Core.I.BurstTo(WinPath(rest(1)));
                    break;
                case "rec":
                    if (a(1) == "off") Core.I.End("driver"); else Core.I.Start();
                    break;
                case "mark": Core.I.MarkNow(); break;
                case "texts": Out(Texts(rest(1))); break;
                case "where": Out(Where()); break;
                case "find": Out(Find(rest(1))); break;
                case "cameras": Out(Cameras()); break;
                // draw NAME 0|1: stops or resumes drawing everything of that name,
                // to see which part of the picture it is
                case "draw":
                {
                    int k = 0;
                    foreach (var r in UnityEngine.Object.FindObjectsOfType<Renderer>())
                        if (r.name.IndexOf(a(1), StringComparison.OrdinalIgnoreCase) >= 0) { r.forceRenderingOff = num(2, 0) == 0; k++; }
                    Out("draw " + a(1) + ": " + k);
                    break;
                }
                case "hooks":
                {
                    var sb = new StringBuilder("hooks:");
                    for (int i = 1; i < _calls.Length; i++) sb.Append(' ').Append(_callNames[i]).Append('=').Append(_calls[i]);
                    Out(sb.ToString());
                    break;
                }
                case "speed": Time.timeScale = num(1, 1); break;
                case "layers": _layers = a(1) == "listener" ? 1 : a(1) == "system" ? 2 : 3; Out("layers " + _layers); break;
                case "echo": Out(rest(1)); break;
                case "quit": Out("quitting"); Application.Quit(); break;
                case "startat": case "party": case "slot": case "op": case "syscall": case "static": case "owned": case "foehp": case "colosseum": case "bird": case "birdlog": case "strong": case "gil": case "item": case "goto": case "gotocell": case "vehicle": case "encounters":
                case "battle": case "get": case "flags": case "guards": case "presets":
                    Out(AnimLogger.State.Run(w[0].ToLowerInvariant(), w, rest));
                    _until = Time.unscaledTime + 0.3f;
                    break;
                case "cell": Out(PlaceAt((int)num(1, 0), (int)num(2, 0), w.Length > 3 ? num(3, 0) : (float?)null)); break;
                case "flag":
                {
                    var ds = Last.Interpreter.DataStorage.instance;
                    if (ds == null) { Out("flag: no data storage"); break; }
                    if (!Enum.TryParse<Last.Interpreter.DataStorage.Category>("k" + a(1), out var cat)) { Out("flag: no category " + a(1)); break; }
                    ds.Set(cat, (int)num(2, 0), (int)num(3, 1));
                    Out("flag " + a(1) + " " + a(2) + " = " + ds.Get(cat, (int)num(2, 0)));
                    break;
                }
                case "script":
                {
                    var fm = UnityEngine.Object.FindObjectOfType<FieldMap>();
                    var proc = fm != null && fm.fieldController != null ? fm.fieldController.eventHandle?.TryCast<Last.Map.EventProcedure>() : null;
                    if (proc == null) { Out("script: no event procedure"); break; }
                    proc.EventRunScript(a(1), null);
                    Out("script " + a(1) + " started");
                    break;
                }
                case "entities":
                {
                    var fc = UnityEngine.Object.FindObjectOfType<FieldMap>()?.fieldController;
                    if (fc == null) { Out("entities: not on a map"); break; }
                    fc.SetEventEntityGroup(a(1));
                    Out("entities " + a(1) + " set");
                    break;
                }
                case "state": Out("state " + State()); break;
                case "doors": Out(Doors()); break;
                case "until":
                {
                    var what = a(1).ToLowerInvariant();
                    float secs = 30;
                    string word = rest(2);
                    // a last number is the time limit
                    if (w.Length > 3 && float.TryParse(w[w.Length - 1], NumberStyles.Float, Inv, out var lim)) { secs = lim; word = string.Join(" ", w, 2, w.Length - 3); }
                    if (what == "map" && w.Length > 2 && float.TryParse(a(2), NumberStyles.Float, Inv, out var lim2)) secs = lim2;
                    _deadline = Time.unscaledTime + secs;
                    if (what == "text") _cond = () => Texts(word).Length > 0;
                    else if (what == "scene") _cond = () => UnityEngine.SceneManagement.SceneManager.GetActiveScene().name.IndexOf(word, StringComparison.OrdinalIgnoreCase) >= 0;
                    else if (what == "map") _cond = () => MapId() > 0 && PlayerAt() != null;
                    else if (what == "state") _cond = () => State().IndexOf(word, StringComparison.OrdinalIgnoreCase) >= 0;
                    else if (what == "started")
                    {
                        // New Game, and through whatever it asks first (names, a choice of heroes).
                        if (w.Length > 2 && float.TryParse(a(2), NumberStyles.Float, Inv, out var lim6)) _deadline = Time.unscaledTime + lim6;
                        float next = Time.unscaledTime + 1.5f;   // the menu takes no button while it fades in
                        int named = 0;
                        _cond = () =>
                        {
                            if (State() != "none") return true;
                            if (Time.unscaledTime < next) return false;
                            next = Time.unscaledTime + 1f;
                            // A name box takes a real keyboard only: it is told its text is done.
                            var box = UnityEngine.Object.FindObjectOfType<Last.UI.KeyInput.InputPopup>();
                            if (box != null && box.inputField != null && box.OnEndEdit != null)
                            {
                                var t = box.inputField.text;
                                if (string.IsNullOrEmpty(t)) t = "Hero" + ++named;
                                box.inputField.text = t;
                                box.OnEndEdit.Invoke(t);
                                return false;
                            }
                            // FFI to FFIII ask for everyone at once: names filled in, then Done.
                            if (NameEveryone()) { Hold("menu", 0); return false; }
                            if (Lit("No")) { Hold("left", 0); next = Time.unscaledTime + 0.4f; return false; }
                            if (Texts("Options").Length > 0 && !Lit("New Game")) { Hold("down", 0); next = Time.unscaledTime + 0.4f; }
                            else Hold("action", 0);
                            return false;
                        };
                    }
                    else if (what == "menu")
                    {
                        // The title's menu: past "PRESS ANY BUTTON", with the pointing hand up.
                        if (w.Length > 2 && float.TryParse(a(2), NumberStyles.Float, Inv, out var lim5)) _deadline = Time.unscaledTime + lim5;
                        float again = 0, up = -1;
                        _cond = () =>
                        {
                            if (Texts("PRESS ANY").Length > 0 && Time.unscaledTime >= again) { again = Time.unscaledTime + 1.5f; Hold("left", 0); }
                            if (Texts("New Game").Length == 0) { up = -1; return false; }
                            if (up < 0) up = Time.unscaledTime;
                            return Time.unscaledTime - up >= 1f;
                        };
                    }
                    else if (what == "battle")
                    {
                        if (w.Length > 2 && float.TryParse(a(2), NumberStyles.Float, Inv, out var lim4)) _deadline = Time.unscaledTime + lim4;
                        _cond = AnimLogger.State.InBattle;
                    }
                    else if (what == "free")
                    {
                        if (w.Length > 2 && float.TryParse(a(2), NumberStyles.Float, Inv, out var lim3)) _deadline = Time.unscaledTime + lim3;
                        float since = -1;
                        _cond = () =>
                        {
                            if (State() != "Player") { since = -1; return false; }
                            if (since < 0) since = Time.unscaledTime;
                            return Time.unscaledTime - since >= 0.5f;
                        };
                    }
                    else { Out("until what? " + line); _now = null; }
                    break;
                }
                default: Out("unknown command: " + line); _now = null; return;
            }
        }

        // ---- what is on screen --------------------------------------------------
        // Fills the empty names of the new-game window (each game has its own
        // class for it, so it is reached by name). True when Done is to be pressed next.
        static bool NameEveryone()
        {
            try
            {
                var title = UnityEngine.Object.FindObjectOfType<Last.UI.KeyInput.TitleWindowController>();
                var win = title != null ? title.newGameController : null;
                if (win == null || !win.gameObject.activeInHierarchy) return false;
                var type = typeof(Last.UI.KeyInput.TitleWindowController).Assembly.GetType(win.GetIl2CppType().FullName);
                var own = type != null ? Activator.CreateInstance(type, win.Pointer) : null;
                var list = type?.GetProperty("SelectedDataList")?.GetValue(own) as Il2CppSystem.Collections.Generic.List<Last.Data.NewGameSelectData>;
                if (list == null) return false;
                for (int i = 0; i < list.Count; i++)
                    if (string.IsNullOrEmpty(list[i].CharacterName)) list[i].CharacterName = "Hero" + (i + 1);
                return Texts("Done").Length > 0 && Texts("Yes").Length == 0;
            }
            catch (Exception e) { Out("names: " + e.Message); return false; }
        }

        // Whether a menu's entry is the one pointed at: it is written in yellow.
        static bool Lit(string word)
        {
            foreach (var t in UnityEngine.Object.FindObjectsOfType<UnityEngine.UI.Text>())
                if (t != null && t.text == word && t.color.r - t.color.b > 0.3f) return true;
            return false;
        }

        static string Texts(string word)
        {
            var sb = new StringBuilder();
            foreach (var t in UnityEngine.Object.FindObjectsOfType<UnityEngine.UI.Text>())
            {
                if (t == null || !t.isActiveAndEnabled || t.color.a <= 0.01f) continue;
                var s = t.text;
                if (string.IsNullOrWhiteSpace(s)) continue;
                if (word.Length > 0 && s.IndexOf(word, StringComparison.OrdinalIgnoreCase) < 0) continue;
                if (sb.Length > 0) sb.Append(" | ");
                sb.Append(s.Replace('\n', ' ').Trim());
            }
            return sb.ToString();
        }

        static int MapId()
        {
            try { var u = Last.Management.UserDataManager.Instance(); return u != null ? u.CurrentMapId : -1; }
            catch { return -1; }
        }

        static Transform PlayerAt()
        {
            try { var p = UnityEngine.Object.FindObjectOfType<Last.Entity.Field.FieldPlayer>(); return p != null ? p.transform : null; }
            catch { return null; }
        }

        static string Where()
        {
            string scene = UnityEngine.SceneManagement.SceneManager.GetActiveScene().name;
            var p = PlayerAt();
            string pos = p == null ? "no party on a map" : "party at " + p.position.x.ToString("0.##", Inv) + "," + p.position.y.ToString("0.##", Inv);
            string cell = "";
            try
            {
                var fm = UnityEngine.Object.FindObjectOfType<FieldMap>();
                if (p != null && fm != null && fm.fieldController != null) cell = " cell " + V(fm.fieldController.ConvertWorldPositionToCellPosition(p.position));
            }
            catch { }
            return "scene " + scene + " map " + MapId() + " " + pos + cell + " state " + State();
        }

        // The main game's state: Player (walking), Event, Battle, Message, ChangeMap ...
        static string State()
        {
            try
            {
                var m = Last.Management.SceneManager.Instance?.GetCurrentSubSceneManager()?.TryCast<Last.Management.SubSceneManagerMainGame>();
                return m == null ? "none" : m.GetCurrentState().ToString();
            }
            catch { return "none"; }
        }

        // The map's doors: where each stands and leads.
        static string Doors()
        {
            var fm = UnityEngine.Object.FindObjectOfType<FieldMap>();
            var fc = fm != null ? fm.fieldController : null;
            if (fc == null) return "doors: no field";
            var sb = new StringBuilder("doors:");
            foreach (var e in UnityEngine.Object.FindObjectsOfType<Last.Entity.Field.GotoMapEventEntity>())
            {
                var pg = e?.Property?.TryCast<Last.Map.PropertyGotoMap>();
                if (pg == null) continue;
                sb.Append("\n  cell ").Append(V(fc.ConvertWorldPositionToCellPosition(e.transform.position))).Append(" -> map ").Append(pg.MapId).Append(" point ").Append(pg.PointId).Append(' ').Append(pg.AssetGroupName).Append('/').Append(pg.AssetName);
            }
            return sb.ToString();
        }

        // The party onto a cell, through the entity's own Init (cell, level and
        // layer together; a bare move leaves its cell behind for the triggers).
        static string PlaceAt(int x, int y, float? z)
        {
            var fm = UnityEngine.Object.FindObjectOfType<FieldMap>();
            var fc = fm != null ? fm.fieldController : null;
            var pl = UnityEngine.Object.FindObjectOfType<Last.Entity.Field.FieldPlayer>();
            if (fc == null || pl == null) return "cell: no field or party";
            var cell = fc.ConvertWorldPositionToCellPosition(pl.transform.position);
            var to = fc.ConvertCellPositionToWorldPosition(new Vector3(x, y, cell.z));
            float zz = z ?? pl.transform.position.z;
            var layer = zz > 300f ? LayerSetting.Layers.BottomLayer : zz > 200f ? LayerSetting.Layers.GroundLayer : LayerSetting.Layers.UpperLayer;
            pl.Init(new Vector3(to.x, to.y, zz), layer, 0);
            return "cell " + x + "," + y + " (was " + V(cell) + ") world " + V(to) + " " + layer;
        }

        static string V(Vector3 v) => v.x.ToString("0.###", Inv) + "," + v.y.ToString("0.###", Inv) + "," + v.z.ToString("0.###", Inv);

        // Shown objects whose name holds WORD: where they are, their size and
        // what they cover on the screen.
        static string Find(string word)
        {
            var sb = new StringBuilder("find " + word + ":");
            int n = 0;
            foreach (var t in UnityEngine.Object.FindObjectsOfType<Transform>())
            {
                if (n >= 40) break;
                // figures kept in store stand far off the map
                if (!t.gameObject.activeInHierarchy || t.position.x > 20000) continue;
                string tex = "";
                try
                {
                    var rr = t.GetComponent<Renderer>();
                    var m = rr != null ? rr.sharedMaterial : null;
                    if (m != null && m.mainTexture != null) tex = m.mainTexture.name;
                }
                catch { }
                if (t.name.IndexOf(word, StringComparison.OrdinalIgnoreCase) < 0 && tex.IndexOf(word, StringComparison.OrdinalIgnoreCase) < 0) continue;
                n++;
                sb.Append("\n  ").Append(t.name);
                if (tex.Length > 0) sb.Append(" [").Append(tex).Append(']');
                sb.Append(" pos ").Append(V(t.position)).Append(" local ").Append(V(t.localPosition)).Append(" scale ").Append(V(t.lossyScale));
                if (t.parent != null) sb.Append(" in ").Append(t.parent.name);
                var r = t.GetComponent<Renderer>();
                if (r != null) sb.Append(" bounds ").Append(V(r.bounds.min)).Append(" to ").Append(V(r.bounds.max)).Append(r.enabled ? "" : " (off)");
                // what decides who covers whom: the cameras' layer, the shader
                // and its place in the drawing order
                try
                {
                    var m = r != null ? r.sharedMaterial : null;
                    if (m != null) sb.Append(" layer ").Append(t.gameObject.layer).Append(" queue ").Append(m.renderQueue).Append(" shader ").Append(m.shader.name);
                    // people are drawn in two parts: where the border lies, and
                    // the piece of the sheet
                    if (m != null && m.HasProperty("_AlphaThreshold"))
                    {
                        foreach (var q in new[] { "_AlphaThreshold", "_IsUpper", "_MinV", "_MaxV" }) sb.Append(' ').Append(q).Append(' ').Append(m.GetFloat(q).ToString("0.####", Inv));
                        var sr = r.TryCast<SpriteRenderer>();
                        if (sr != null && sr.sprite != null) sb.Append(" sprite ").Append(sr.sprite.name).Append(' ').Append(sr.sprite.rect.height.ToString(Inv));
                        else if (m.mainTexture != null) sb.Append(" sheet ").Append(m.mainTexture.height);
                    }
                }
                catch { }
            }
            return sb.ToString();
        }

        static string Cameras()
        {
            var sb = new StringBuilder("cameras:");
            foreach (var c in Camera.allCameras)
                sb.Append("\n  ").Append(c.name).Append(" pos ").Append(V(c.transform.position)).Append(c.orthographic ? " ortho " + c.orthographicSize.ToString("0.###", Inv) : " fov " + c.fieldOfView.ToString("0.#", Inv))
                  .Append(" px ").Append(c.pixelWidth).Append('x').Append(c.pixelHeight).Append(" depth ").Append(c.depth.ToString(Inv))
                  .Append(" sees ").Append(c.cullingMask.ToString("X8")).Append(" clear ").Append(c.clearFlags.ToString()).Append(c.targetTexture != null ? " to " + c.targetTexture.name : "");
            return sb.ToString();
        }

        // ---- files ----------------------------------------------------------------
        static string Png(string p) => p.EndsWith(".png", StringComparison.OrdinalIgnoreCase) ? p : p + ".png";

        // Under Proton a Linux path is seen on drive Z:.
        internal static string WinPath(string p)
        {
            if (p.StartsWith("/")) p = "Z:" + p;
            try { Directory.CreateDirectory(Path.GetDirectoryName(p)); } catch { }
            return p;
        }

        static void Out(string s)
        {
            try { File.AppendAllText(Path.Combine(_dir, "out.txt"), Time.frameCount + " " + Time.unscaledTime.ToString("0.00", Inv) + " " + s + "\n"); }
            catch { }
        }

        static void Write(string name, string s)
        {
            try { File.WriteAllText(Path.Combine(_dir, name), s); } catch { }
        }
    }
}
