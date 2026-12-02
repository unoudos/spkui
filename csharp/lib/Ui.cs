// spkui.ui — ventanas con widgets desde C#, sin escribir HTML. Misma capa que spkui_ui.h (C), spkui.ui (Python) y Spkui\Ui (PHP).
//
//   int n = 0;
//   Ui.Window("Contador", 360, 260);
//   Ui.H1("Contador");
//   Ui.Bind("n", "Valor: {}");
//   Ui.Row(() => { Ui.Button("mas", "+1"); Ui.Button("reset", "Reset", new { variant = "outlined" }); });
//   Ui.State("n", 0);
//   Ui.On("mas",   () => Ui.Set("n", ++n));
//   Ui.On("reset", () => Ui.Set("n", n = 0));
//   Ui.Run();                      // bloquea hasta cerrar la ventana
//
// Los atributos son los de HTML (ver c/ui/UI.md) y se pasan como objeto anónimo: new { min = 430, max = 440 }.
// Para palabras reservadas de C# usa un guion bajo al final: new { class_ = "x" } (se envía como "class").
// Eventos: Ui.On("id", v => …) recibe el valor (slider, input, select, checkbox) como JsonElement; los botones no llevan valor.
//          Ui.OnAny((id, v) => …) recibe los que no tienen manejador; "ui:ready" = ventana construida (carga aquí los datos).
using System;
using System.Collections;
using System.Collections.Generic;
using System.Diagnostics.CodeAnalysis;
using DAM = System.Diagnostics.CodeAnalysis.DynamicallyAccessedMembersAttribute;
using System.Globalization;
using System.Linq;
using System.Reflection;
using System.Text;
using System.Text.Json;
using System.Text.RegularExpressions;

public static class Ui
{
    private const int MaxDepth = 32;
    // Native AOT recorta las propiedades de los objetos anónimos salvo que el tipo genérico las pida: por eso los métodos con atributos son genéricos.
    private const DynamicallyAccessedMemberTypes Pp = DynamicallyAccessedMemberTypes.PublicProperties;
    private static readonly Regex NameRx = new Regex("^[A-Za-z0-9_-]+$");

    private static string title = "spkui", theme = "light", primary = "";
    private static uint width = 480, height = 360, flags = 0;
    private static List<Dictionary<string, object?>> root = new List<Dictionary<string, object?>>();
    private static Dictionary<string, object?> state = new Dictionary<string, object?>();
    // pila de listas donde se añade el siguiente hijo (vacía = la raíz)
    private static readonly Stack<List<Dictionary<string, object?>>> stack = new Stack<List<Dictionary<string, object?>>>();
    private static readonly Dictionary<string, Action<JsonElement>> handlers = new Dictionary<string, Action<JsonElement>>();
    private static Action<string, JsonElement>? any;

    /// <summary>Empieza una ventana nueva (descarta lo anterior; los On ya registrados se conservan).</summary>
    public static void Window(string title = "spkui", uint width = 480, uint height = 360) => WindowImpl(title, width, height, null);
    /// <summary>Igual, con opciones: new { theme = "dark", primary = "#07c", flags = Spkui.Devtools }.</summary>
    public static void Window<[DAM(Pp)] T>(string title, uint width, uint height, T opts) => WindowImpl(title, width, height, ToDict(opts));

    private static void WindowImpl(string title, uint width, uint height, Dictionary<string, object?>? o)
    {
        Ui.title = title; Ui.width = width; Ui.height = height;
        o ??= new Dictionary<string, object?>();
        theme = o.TryGetValue("theme", out var t) && t != null ? t.ToString()! : "light";
        primary = o.TryGetValue("primary", out var p) && p != null ? p.ToString()! : "";
        flags = o.TryGetValue("flags", out var f) && f != null ? Convert.ToUInt32(f) : 0;
        root = new List<Dictionary<string, object?>>(); state = new Dictionary<string, object?>(); stack.Clear();
    }

    public static void Theme(string name = "light", string primaryColor = "") { theme = name; primary = primaryColor; }

    // ---- construcción del árbol ----

    // Convierte los atributos (diccionario u objeto anónimo) en un diccionario. T lleva [DAM(Pp)]: así AOT conserva las propiedades del tipo anónimo.
    [UnconditionalSuppressMessage("Trimming", "IL2070", Justification = "Solo se llega con T = object; se avisa en tiempo de ejecución.")]
    [UnconditionalSuppressMessage("Trimming", "IL2075", Justification = "Solo se llega con T = object; se avisa en tiempo de ejecución.")]
    private static Dictionary<string, object?>? ToDict<[DAM(Pp)] T>(T a)
    {
        if (a == null) return null;
        var res = new Dictionary<string, object?>();
        if (a is IDictionary d)
        {
            foreach (DictionaryEntry e in d) res[Convert.ToString(e.Key) ?? ""] = e.Value;
            return res;
        }
        var type = typeof(T);
        if (type == typeof(object)) type = a.GetType();   // T = object: solo se leerá bien sin AOT
        var props = type.GetProperties(BindingFlags.Public | BindingFlags.Instance);
        if (props.Length == 0)
            Console.Error.WriteLine("[spkui-ui] aviso: no se pueden leer los atributos de un " + type.Name + " (¿Native AOT?): pasa el objeto con su tipo o un Dictionary<string, object?>.");
        foreach (var p in props)
            if (p.GetIndexParameters().Length == 0) res[p.Name] = p.GetValue(a);
        return res;
    }

    private static List<KeyValuePair<string, object?>> Clean(IDictionary? a)
    {
        var res = new List<KeyValuePair<string, object?>>();
        if (a == null) return res;
        foreach (DictionaryEntry e in a)
        {
            string orig = Convert.ToString(e.Key) ?? "", k = orig;
            if (k.Length > 1 && k.EndsWith("_")) k = k.Substring(0, k.Length - 1);
            if (k == "t" || k == "c" || !NameRx.IsMatch(k))
            {
                Console.Error.WriteLine("[spkui-ui] atributo ignorado: nombre no válido \"" + orig + "\"");
                continue;
            }
            if (e.Value == null) continue;
            res.Add(new KeyValuePair<string, object?>(k, Num(e.Value)));
        }
        return res;
    }

    private static object? Num(object? v)
    {
        if (v is double d && !double.IsFinite(d)) return 0;
        if (v is float f && !float.IsFinite(f)) return 0;
        return v;
    }

    private static Dictionary<string, object?> D(params (string, object?)[] kv)
    {
        var d = new Dictionary<string, object?>();
        foreach (var (k, v) in kv) d[k] = v;
        return d;
    }

    private static List<Dictionary<string, object?>> Current() => stack.Count > 0 ? stack.Peek() : root;

    /// <summary>Añade un nodo. Si una clave está en first y en second, gana la de first (como el + de arrays de PHP).</summary>
    private static Dictionary<string, object?> Add(string tag, IDictionary? first = null, IDictionary? second = null, string? text = null, bool container = false)
    {
        var node = new Dictionary<string, object?> { ["t"] = tag };
        foreach (var kv in Clean(first)) node[kv.Key] = kv.Value;
        foreach (var kv in Clean(second)) if (!node.ContainsKey(kv.Key)) node[kv.Key] = kv.Value;
        if (text != null) node["text"] = text;
        if (container) node["c"] = new List<Dictionary<string, object?>>();
        Current().Add(node);
        return node;
    }

    /// <summary>Contenedor genérico: Ui.Box("row", new { class_ = "x" }, () => { … }).</summary>
    public static void Box(string tag, Action body) => BoxImpl(tag, null, body);
    public static void Box<[DAM(Pp)] T>(string tag, T attrs, Action body) => BoxImpl(tag, ToDict(attrs), body);
    private static void BoxImpl(string tag, IDictionary? attrs, Action body)
    {
        if (stack.Count >= MaxDepth) throw new InvalidOperationException("spkui.ui: demasiados contenedores anidados");
        var node = Add(tag, attrs, null, null, true);
        stack.Push((List<Dictionary<string, object?>>)node["c"]!);
        try { body(); } finally { stack.Pop(); }
    }
    public static void Div(Action body) => BoxImpl("div", null, body);
    public static void Div<[DAM(Pp)] T>(T attrs, Action body) => BoxImpl("div", ToDict(attrs), body);
    public static void Row(Action body) => BoxImpl("row", null, body);
    public static void Row<[DAM(Pp)] T>(T attrs, Action body) => BoxImpl("row", ToDict(attrs), body);
    public static void Col(Action body) => BoxImpl("col", null, body);
    public static void Col<[DAM(Pp)] T>(T attrs, Action body) => BoxImpl("col", ToDict(attrs), body);
    public static void Card(Action body) => BoxImpl("card", null, body);
    public static void Card<[DAM(Pp)] T>(T attrs, Action body) => BoxImpl("card", ToDict(attrs), body);

    /// <summary>Forma genérica: cualquier etiqueta de UI.md.</summary>
    public static void Tag(string name, string? text = null) => Add(name, null, null, text);
    public static void Tag<[DAM(Pp)] T>(string name, T attrs, string? text = null) => Add(name, ToDict(attrs), null, text);

    // texto
    public static void H1(string text) => Add("h1", null, null, text);
    public static void H1<[DAM(Pp)] T>(string text, T attrs) => Add("h1", ToDict(attrs), null, text);
    public static void H2(string text) => Add("h2", null, null, text);
    public static void H2<[DAM(Pp)] T>(string text, T attrs) => Add("h2", ToDict(attrs), null, text);
    public static void H3(string text) => Add("h3", null, null, text);
    public static void H3<[DAM(Pp)] T>(string text, T attrs) => Add("h3", ToDict(attrs), null, text);
    public static void P(string text) => Add("p", null, null, text);
    public static void P<[DAM(Pp)] T>(string text, T attrs) => Add("p", ToDict(attrs), null, text);
    public static void Span(string text) => Add("span", null, null, text);
    public static void Span<[DAM(Pp)] T>(string text, T attrs) => Add("span", ToDict(attrs), null, text);
    public static void Hr() => Add("hr");
    public static void Hr<[DAM(Pp)] T>(T attrs) => Add("hr", ToDict(attrs));
    /// <summary>Texto que lee el estado key; en fmt, {} es el valor.</summary>
    public static void Bind(string key, string fmt = "{}", int? dec = null) => Add("p", null, D(("bind", key), ("dec", dec)), fmt);
    public static void Bind<[DAM(Pp)] T>(string key, string fmt, int? dec, T attrs) => Add("p", ToDict(attrs), D(("bind", key), ("dec", dec)), fmt);

    // controles
    public static void Button(string id, string text) => Add("button", D(("id", id)), null, text);
    public static void Button<[DAM(Pp)] T>(string id, string text, T attrs) => Add("button", D(("id", id)), ToDict(attrs), text);
    public static void Input<[DAM(Pp)] T>(T attrs) => Add("input", ToDict(attrs));
    public static void Slider(string id, double min, double max, double? value = null)
        => Add("input", D(("id", id), ("type", "range"), ("min", min), ("max", max), ("value", value ?? min), ("live", true)));
    public static void Slider<[DAM(Pp)] T>(string id, double min, double max, double? value, T attrs)
        => Add("input", D(("id", id), ("type", "range"), ("min", min), ("max", max), ("value", value ?? min), ("live", true)), ToDict(attrs));
    public static void Checkbox(string id, string? text = null, bool @checked = false)
        => Add("input", D(("id", id), ("type", "checkbox"), ("checked", @checked)), null, text);
    public static void Checkbox<[DAM(Pp)] T>(string id, string? text, bool @checked, T attrs)
        => Add("input", D(("id", id), ("type", "checkbox"), ("checked", @checked)), ToDict(attrs), text);
    /// <summary>options: "a=Uno|b=Dos", new[] { "Uno", "Dos" } o un diccionario clave→texto.</summary>
    public static void Select(string id, object options, string? value = null)
        => Add("select", D(("id", id), ("options", Options(options)), ("value", value)));
    public static void Select<[DAM(Pp)] T>(string id, object options, string? value, T attrs)
        => Add("select", D(("id", id), ("options", Options(options)), ("value", value)), ToDict(attrs));
    private static string Options(object options)
    {
        if (options is string s) return s;
        if (options is IDictionary d)
        {
            var parts = new List<string>();
            foreach (DictionaryEntry e in d) parts.Add(e.Key + "=" + e.Value);
            return string.Join("|", parts);
        }
        return string.Join("|", ((IEnumerable)options).Cast<object>().Select(o => Convert.ToString(o) ?? ""));
    }
    public static void Progress(string bind, double min = 0, double max = 100)
        => Add("progress", D(("bind", bind), ("min", min), ("max", max)));
    public static void Progress<[DAM(Pp)] T>(string bind, double min, double max, T attrs)
        => Add("progress", D(("bind", bind), ("min", min), ("max", max)), ToDict(attrs));
    public static void Alert(string text, string? variant = null) => Add("alert", D(("variant", variant)), null, text);
    public static void Alert<[DAM(Pp)] T>(string text, string? variant, T attrs) => Add("alert", D(("variant", variant)), ToDict(attrs), text);
    /// <summary>Gráfica de líneas; ymin == ymax → autoescala.</summary>
    public static void Plot(string id, int height = 160, double ymin = 0, double ymax = 0, int points = 512)
        => Add("plot", D(("id", id), ("height", height), ("ymin", ymin), ("ymax", ymax), ("points", points)));
    public static void Plot<[DAM(Pp)] T>(string id, int height, double ymin, double ymax, int points, T attrs)
        => Add("plot", D(("id", id), ("height", height), ("ymin", ymin), ("ymax", ymax), ("points", points)), ToDict(attrs));
    public static void Canvas(string id, int width = 300, int height = 150)
        => Add("canvas", D(("id", id), ("width", width), ("height", height)));
    public static void Canvas<[DAM(Pp)] T>(string id, int width, int height, T attrs)
        => Add("canvas", D(("id", id), ("width", width), ("height", height)), ToDict(attrs));
    /// <summary>Escape: HTML propio, tal cual.</summary>
    public static void Html(string code) => Add("html", D(("html", code)));
    public static void Html<[DAM(Pp)] T>(string code, T attrs) => Add("html", D(("html", code)), ToDict(attrs));
    /// <summary>Estado inicial que no es de ningún widget.</summary>
    public static void State(string key, object? value) => state[key] = Num(value);

    // ---- eventos ----

    public static void On(string id, Action fn) => handlers[id] = _ => fn();
    public static void On(string id, Action<JsonElement> fn) => handlers[id] = fn;
    /// <summary>Recibe los eventos que no tienen manejador propio.</summary>
    public static void OnAny(Action<string, JsonElement> fn) => any = fn;

    private static void Dispatch(string name, string data)
    {
        JsonElement v = default; bool hasV = false;
        if (data.Length > 0)
        {
            try
            {
                using var doc = JsonDocument.Parse(data);
                if (doc.RootElement.ValueKind == JsonValueKind.Object && doc.RootElement.TryGetProperty("v", out var e)) { v = e.Clone(); hasV = true; }
            }
            catch (JsonException) { }
        }
        if (name.StartsWith("ui:", StringComparison.Ordinal) && name != "ui:ready")
        {
            string m = hasV ? (v.ValueKind == JsonValueKind.String ? v.GetString() ?? "" : v.ToString()) : data;
            Console.Error.WriteLine("[spkui-ui] " + name.Substring(3) + ": " + m);
            return;
        }
        if (handlers.TryGetValue(name, out var h)) h(v);
        else any?.Invoke(name, v);
    }

    // ---- ejecución ----

    // JSON escrito a mano: JsonSerializer usa reflexión, y .NET 10 la desactiva en los programas de un solo archivo (dotnet run app.cs).
    // Se escapan < > & \' " y todo lo que no sea ASCII imprimible, así que el resultado es seguro dentro de <script>.
    private static string Json(object? o) { var sb = new StringBuilder(); WriteJson(sb, o); return sb.ToString(); }

    private static void WriteJson(StringBuilder sb, object? o)
    {
        switch (o)
        {
            case null: sb.Append("null"); break;
            case string s: WriteStr(sb, s); break;
            case bool b: sb.Append(b ? "true" : "false"); break;
            case double d: sb.Append(double.IsFinite(d) ? d.ToString("R", CultureInfo.InvariantCulture) : "0"); break;
            case float f: sb.Append(float.IsFinite(f) ? f.ToString("R", CultureInfo.InvariantCulture) : "0"); break;
            case int or long or short or byte or sbyte or uint or ulong or ushort or decimal:
                sb.Append(((IFormattable)o).ToString(null, CultureInfo.InvariantCulture)); break;
            case IDictionary dict:
                {
                    sb.Append('{');
                    bool first = true;
                    foreach (DictionaryEntry e in dict)
                    {
                        if (!first) sb.Append(',');
                        first = false;
                        WriteStr(sb, Convert.ToString(e.Key) ?? "");
                        sb.Append(':');
                        WriteJson(sb, e.Value);
                    }
                    sb.Append('}');
                    break;
                }
            case IEnumerable list:
                {
                    sb.Append('[');
                    bool first = true;
                    foreach (var x in list)
                    {
                        if (!first) sb.Append(',');
                        first = false;
                        WriteJson(sb, x);
                    }
                    sb.Append(']');
                    break;
                }
            default: WriteStr(sb, o.ToString() ?? ""); break;
        }
    }

    private static void WriteStr(StringBuilder sb, string s)
    {
        sb.Append('"');
        foreach (char c in s)
        {
            switch (c)
            {
                case '"': sb.Append("\\\""); break;
                case '\\': sb.Append("\\\\"); break;
                case '\n': sb.Append("\\n"); break;
                case '\r': sb.Append("\\r"); break;
                case '\t': sb.Append("\\t"); break;
                default:
                    if (c < 0x20 || c > 0x7E || c == '<' || c == '>' || c == '&' || c == '\'') sb.Append("\\u").Append(((int)c).ToString("x4"));
                    else sb.Append(c);
                    break;
            }
        }
        sb.Append('"');
    }

    /// <summary>El HTML de la ventana (para depurar). ui.js, spork.min.js y spork.min.css los sirve la propia librería.</summary>
    public static string Page()
    {
        var tree = new Dictionary<string, object?> { ["theme"] = theme, ["primary"] = primary, ["state"] = state, ["c"] = root };
        return "<!doctype html><meta charset=utf-8><meta name=viewport content=\"width=device-width,initial-scale=1\">"
             + "<link rel=stylesheet href=\"spork.min.css\"><body><div id=app></div>"
             + "<script src=\"spork.min.js\"></script><script src=\"ui.js\"></script>"
             + "<script>Ui.build(" + Json(tree) + ");</script>";
    }

    /// <summary>Arma la página y abre la ventana (bloquea hasta cerrarla).</summary>
    public static int Run(string? baseDir = null)
    {
        Spkui.OnMessage(Dispatch);
        return Spkui.Run(Page(), title, width, height, baseDir ?? ".", flags);
    }

    // cambios en la ventana abierta (desde un manejador)
    public static int Eval(string js) => Spkui.Eval(js);
    public static int Close() => Spkui.Close();
    public static int Set(string key, object? value) => Spkui.Eval("Ui.set(" + Json(key) + "," + Json(Num(value)) + ")");
    /// <summary>Temporizador en la página: cada ms llega el evento name (sin datos) a On(name).</summary>
    public static int Every(string name, int ms) => Spkui.Eval("Ui.every(" + Json(name) + "," + ms + ")");
    public static int Cancel(string name) => Spkui.Eval("Ui.cancel(" + Json(name) + ")");
    private static int PlotCall(string fn, string id, IEnumerable<double> data)
        => Spkui.Eval("Ui." + fn + "(" + Json(id) + "," + Json(data.Select(x => double.IsFinite(x) ? x : 0).ToArray()) + ")");
    /// <summary>Sustituye los datos de una gráfica.</summary>
    public static int PlotData(string id, IEnumerable<double> data) => PlotCall("plot", id, data);
    /// <summary>Añade un valor o una lista a una gráfica (se desplaza).</summary>
    public static int Push(string id, double value) => PlotCall("push", id, new[] { value });
    public static int Push(string id, IEnumerable<double> data) => PlotCall("push", id, data);
}
