// Type-check stand-ins only (see Stubs.csproj). Bodies are empty on purpose.
using System;
using System.Collections;
using System.Collections.Generic;

namespace BepInEx
{
    [AttributeUsage(AttributeTargets.Class)]
    public class BepInPlugin : Attribute { public BepInPlugin(string guid, string name, string version) { } }
    public static class Paths { public static string BepInExRootPath => ""; public static string GameRootPath => ""; }
}
namespace BepInEx.Logging
{
    public class ManualLogSource { public void LogInfo(object o) { } public void LogError(object o) { } public void LogWarning(object o) { } }
}
namespace BepInEx.Configuration
{
    public class ConfigEntry<T> { public T Value { get; set; } }
    public class ConfigFile { public ConfigEntry<T> Bind<T>(string section, string key, T def, string description) => new ConfigEntry<T>(); }
}
namespace BepInEx.Unity.IL2CPP
{
    public abstract class BasePlugin
    {
        public BepInEx.Logging.ManualLogSource Log { get; } = new BepInEx.Logging.ManualLogSource();
        public BepInEx.Configuration.ConfigFile Config { get; } = new BepInEx.Configuration.ConfigFile();
        public abstract void Load();
        public T AddComponent<T>() where T : Il2CppInterop.Runtime.InteropTypes.Il2CppObjectBase => default;
    }
}
namespace Il2CppInterop.Runtime.InteropTypes
{
    public class Il2CppObjectBase { public Il2CppObjectBase(IntPtr p) { } }
}
namespace Il2CppInterop.Runtime.InteropTypes.Arrays
{
    public abstract class Il2CppArrayBase<T> : IEnumerable<T>
    {
        public int Length => 0;
        public abstract T this[int i] { get; set; }
        public IEnumerator<T> GetEnumerator() { yield break; }
        IEnumerator IEnumerable.GetEnumerator() => GetEnumerator();
    }
    public class Il2CppStructArray<T> : Il2CppArrayBase<T> where T : unmanaged
    {
        public Il2CppStructArray(long n) { }
        public override T this[int i] { get => default; set { } }
    }
    public class Il2CppReferenceArray<T> : Il2CppArrayBase<T> where T : Il2CppObjectBase
    {
        public override T this[int i] { get => null; set { } }
    }
    public class Il2CppStringArray : Il2CppArrayBase<string>
    {
        public override string this[int i] { get => null; set { } }
    }
}
namespace UnityEngine
{
    using Il2CppInterop.Runtime.InteropTypes;
    using Il2CppInterop.Runtime.InteropTypes.Arrays;

    public struct Vector2 { public float x, y; }
    public struct Vector3 { public float x, y, z; public Vector3(float x, float y, float z) { this.x = x; this.y = y; this.z = z; } }
    public struct Color { public float r, g, b, a; }
    public struct Rect { public float x, y, width, height; }
    public struct Bounds { public Vector3 min => default; public Vector3 max => default; }
    public enum RenderMode { ScreenSpaceOverlay, ScreenSpaceCamera, WorldSpace }

    public class Object : Il2CppObjectBase
    {
        public Object(IntPtr p) : base(p) { }
        public string name { get; set; }
        public int GetInstanceID() => 0;
        public static Il2CppArrayBase<T> FindObjectsOfType<T>() where T : Object => null;
        public static bool operator ==(Object a, Object b) => ReferenceEquals(a, b);
        public static bool operator !=(Object a, Object b) => !ReferenceEquals(a, b);
        public override bool Equals(object o) => ReferenceEquals(this, o);
        public override int GetHashCode() => 0;
    }
    public class GameObject : Object { public GameObject(IntPtr p) : base(p) { } public bool activeInHierarchy => false; public int layer => 0; }
    public class Component : Object
    {
        public Component(IntPtr p) : base(p) { }
        public GameObject gameObject => null;
        public Transform transform => null;
    }
    public class Transform : Component
    {
        public Transform(IntPtr p) : base(p) { }
        public Vector3 position => default;
        public Vector3 lossyScale => default;
        public Vector3 eulerAngles => default;
        public Transform parent => null;
        public int GetSiblingIndex() => 0;
    }
    public class RectTransform : Transform
    {
        public RectTransform(IntPtr p) : base(p) { }
        public Rect rect => default;
        public void GetWorldCorners(Il2CppStructArray<Vector3> c) { }
    }
    public class Behaviour : Component { public Behaviour(IntPtr p) : base(p) { } public bool enabled { get; set; } public bool isActiveAndEnabled => false; }
    public class MonoBehaviour : Behaviour { public MonoBehaviour(IntPtr p) : base(p) { } }
    public class Renderer : Component
    {
        public Renderer(IntPtr p) : base(p) { }
        public bool enabled { get; set; }
        public Bounds bounds => default;
        public Material sharedMaterial => null;
        public string sortingLayerName => null;
        public int sortingOrder => 0;
    }
    public class SpriteRenderer : Renderer
    {
        public SpriteRenderer(IntPtr p) : base(p) { }
        public Sprite sprite => null;
        public Color color => default;
        public bool flipX => false;
        public bool flipY => false;
    }
    public class Sprite : Object
    {
        public Sprite(IntPtr p) : base(p) { }
        public Texture2D texture => null;
        public Rect rect => default;
        public Vector2 pivot => default;
        public float pixelsPerUnit => 0;
    }
    public class Texture : Object { public Texture(IntPtr p) : base(p) { } public int width => 0; public int height => 0; }
    public class Texture2D : Texture { public Texture2D(IntPtr p) : base(p) { } }
    public class RenderTexture : Texture { public RenderTexture(IntPtr p) : base(p) { } }
    public class Shader : Object { public Shader(IntPtr p) : base(p) { } }
    public class Material : Object
    {
        public Material(IntPtr p) : base(p) { }
        public Shader shader => null;
        public Color color => default;
        public bool HasProperty(string n) => false;
        public Il2CppStringArray shaderKeywords => null;
    }
    public class Camera : Behaviour
    {
        public Camera(IntPtr p) : base(p) { }
        public static Camera main => null;
        public static Il2CppReferenceArray<Camera> allCameras => null;
        public int cullingMask => 0;
        public float depth => 0;
        public bool orthographic => false;
        public float orthographicSize => 0;
        public float fieldOfView => 0;
        public Rect rect => default;
        public int pixelWidth => 0;
        public int pixelHeight => 0;
        public Color backgroundColor => default;
        public RenderTexture targetTexture => null;
        public Vector3 WorldToScreenPoint(Vector3 p) => default;
    }
    public class RuntimeAnimatorController : Object { public RuntimeAnimatorController(IntPtr p) : base(p) { } }
    public struct AnimatorStateInfo { public int fullPathHash => 0; public float length => 0; public float normalizedTime => 0; }
    public class Animator : Behaviour
    {
        public Animator(IntPtr p) : base(p) { }
        public RuntimeAnimatorController runtimeAnimatorController => null;
        public float speed => 0;
        public int layerCount => 0;
        public AnimatorStateInfo GetCurrentAnimatorStateInfo(int l) => default;
        public bool IsInTransition(int l) => false;
    }
    public class Canvas : Behaviour
    {
        public Canvas(IntPtr p) : base(p) { }
        public Canvas rootCanvas => null;
        public RenderMode renderMode => 0;
        public Camera worldCamera => null;
        public string sortingLayerName => null;
        public int sortingOrder => 0;
    }
    public static class Screen { public static int width => 0; public static int height => 0; }
    public static class Time
    {
        public static float time => 0;
        public static float unscaledTime => 0;
        public static float unscaledDeltaTime => 0;
        public static float timeScale => 0;
        public static float fixedDeltaTime => 0;
        public static int frameCount => 0;
    }
    public static class Application { public static string unityVersion => null; public static string version => null; public static int targetFrameRate => 0; public static string dataPath => null; public static string productName => null; }
    public static class ScreenCapture { public static void CaptureScreenshot(string file) { } }
    public static class QualitySettings { public static int vSyncCount => 0; }
}
namespace UnityEngine.SceneManagement
{
    public struct Scene { public string name => null; }
    public static class SceneManager { public static Scene GetActiveScene() => default; }
}
namespace UnityEngine.UI
{
    public class Graphic : UnityEngine.MonoBehaviour
    {
        public Graphic(IntPtr p) : base(p) { }
        public UnityEngine.Color color => default;
        public UnityEngine.RectTransform rectTransform => null;
        public UnityEngine.Canvas canvas => null;
        public UnityEngine.Material materialForRendering => null;
    }
    public class MaskableGraphic : Graphic { public MaskableGraphic(IntPtr p) : base(p) { } }
    public class Image : MaskableGraphic
    {
        public Image(IntPtr p) : base(p) { }
        public enum Type { Simple, Sliced, Tiled, Filled }
        public UnityEngine.Sprite sprite => null;
        public float fillAmount => 0;
        public Type type => 0;
    }
    public class RawImage : MaskableGraphic
    {
        public RawImage(IntPtr p) : base(p) { }
        public UnityEngine.Texture texture => null;
        public UnityEngine.Rect uvRect => default;
    }
}
