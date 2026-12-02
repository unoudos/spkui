package dev.spkui;

import java.util.*;
import java.util.function.Consumer;

/**
 * dev.spkui.Ui — capa declarativa de widgets (mismo vocabulario que ui.js y spkui.ui de Python).
 * <pre>
 * Ui.window("Contador", 360, 260);
 * Ui.col(() -> { Ui.h1("Contador"); Ui.bind("n"); Ui.button("mas", "+1"); });
 * Ui.state("n", 0);
 * Ui.on("mas", v -> Ui.set("n", ++n[0]));
 * Ui.run();
 * </pre>
 * Atributos extra: pares clave, valor al final (p. ej. {@code Ui.button("ok", "OK", "variant", "primary")}).
 */
public final class Ui {
    private Ui() {}

    private static String title = "spkui", theme = "light", primary = "";
    private static int w = 480, h = 360, flags = 0;
    private static final Map<String, Object> state = new LinkedHashMap<>();
    private static final Deque<List<Object>> stack = new ArrayDeque<>();
    static { stack.push(new ArrayList<>()); }
    private static final Map<String, Consumer<Object>> handlers = new HashMap<>();

    public static void window(String t, int width, int height) { title = t; w = width; h = height; }
    public static void theme(String name, String prim) { theme = name; primary = prim; }
    public static void flags(int f) { flags = f; }
    public static void state(String key, Object value) { state.put(key, value); }

    private static Map<String, Object> node(String t, String text, Object... kv) {
        Map<String, Object> m = new LinkedHashMap<>();
        m.put("t", t);
        if (text != null) m.put("text", text);
        for (int i = 0; i + 1 < kv.length; i += 2) if (kv[i + 1] != null) m.put(String.valueOf(kv[i]), kv[i + 1]);
        return m;
    }
    private static void add(Object n) { stack.peek().add(n); }

    public static void tag(String name, String text, Object... attrs) { add(node(name, text, attrs)); }

    public static void container(String name, Runnable body, Object... attrs) {
        stack.push(new ArrayList<>());
        try { body.run(); } finally {
            List<Object> kids = stack.pop();
            Map<String, Object> n = node(name, null, attrs);
            n.put("c", kids);
            add(n);
        }
    }
    public static void div(Runnable b, Object... a)  { container("div", b, a); }
    public static void row(Runnable b, Object... a)  { container("row", b, a); }
    public static void col(Runnable b, Object... a)  { container("col", b, a); }
    public static void card(Runnable b, Object... a) { container("card", b, a); }

    private static Object[] cat(Object[] a, Object... b) {
        Object[] r = Arrays.copyOf(a, a.length + b.length);
        System.arraycopy(b, 0, r, a.length, b.length);
        return r;
    }
    private static Object[] pre(Object[] a, Object... b) {
        Object[] r = Arrays.copyOf(b, b.length + a.length);
        System.arraycopy(a, 0, r, b.length, a.length);
        return r;
    }

    public static void h1(String t, Object... a)   { tag("h1", t, a); }
    public static void h2(String t, Object... a)   { tag("h2", t, a); }
    public static void h3(String t, Object... a)   { tag("h3", t, a); }
    public static void p(String t, Object... a)    { tag("p", t, a); }
    public static void span(String t, Object... a) { tag("span", t, a); }
    public static void hr(Object... a)             { tag("hr", null, a); }
    /** Texto que lee el estado {@code key}; en fmt, {} es el valor. */
    public static void bind(String key, String fmt, Object... a) { tag("p", fmt, pre(a, "bind", key)); }
    public static void bind(String key, Object... a) { bind(key, "{}", a); }
    public static void button(String id, String text, Object... a) { tag("button", text, pre(a, "id", id)); }
    public static void slider(String id, double min, double max, double value, Object... a) {
        tag("input", null, pre(a, "id", id, "type", "range", "min", min, "max", max, "value", value, "live", true));
    }
    public static void input(String id, String placeholder, Object... a) {
        tag("input", null, pre(a, "id", id, "type", "text", "placeholder", placeholder, "value", ""));
    }
    public static void checkbox(String id, String text, boolean checked, Object... a) {
        tag("input", text, pre(a, "id", id, "type", "checkbox", "checked", checked));
    }
    /** options: "a=Uno|b=Dos" o "Uno|Dos". */
    public static void select(String id, String options, Object... a) { tag("select", null, pre(a, "id", id, "options", options)); }
    public static void progress(String bind, double min, double max, Object... a) {
        tag("progress", null, pre(a, "bind", bind, "min", min, "max", max));
    }
    public static void alert(String text, Object... a) { tag("alert", text, a); }
    public static void plot(String id, int height, Object... a) {
        tag("plot", null, pre(a, "id", id, "height", height, "ymin", 0, "ymax", 0, "points", 512));
    }
    public static void canvas(String id, int width, int height, Object... a) {
        tag("canvas", null, pre(a, "id", id, "width", width, "height", height));
    }
    public static void html(String code, Object... a) { tag("html", null, pre(a, "html", code)); }

    /** Manejador del widget {@code id} (recibe el valor, o null si el evento no trae). "*" = el resto. */
    public static void on(String id, Consumer<Object> f) { handlers.put(id, f); }
    public static void on(String id, Runnable f) { handlers.put(id, v -> f.run()); }

    // ---- JSON ----
    static String json(Object o) {
        StringBuilder sb = new StringBuilder();
        write(sb, o);
        return sb.toString();
    }
    private static void write(StringBuilder sb, Object o) {
        if (o == null) sb.append("null");
        else if (o instanceof String) str(sb, (String) o);
        else if (o instanceof Double || o instanceof Float) {
            double d = ((Number) o).doubleValue();
            if (Double.isNaN(d) || Double.isInfinite(d)) sb.append("null");
            else if (d == Math.rint(d) && Math.abs(d) < 1e15) sb.append((long) d);
            else sb.append(d);
        }
        else if (o instanceof Number || o instanceof Boolean) sb.append(o);
        else if (o instanceof Map) {
            sb.append('{'); boolean first = true;
            for (Map.Entry<?, ?> e : ((Map<?, ?>) o).entrySet()) { if (!first) sb.append(','); first = false; str(sb, String.valueOf(e.getKey())); sb.append(':'); write(sb, e.getValue()); }
            sb.append('}');
        } else if (o instanceof Iterable) {
            sb.append('['); boolean first = true;
            for (Object x : (Iterable<?>) o) { if (!first) sb.append(','); first = false; write(sb, x); }
            sb.append(']');
        } else if (o instanceof double[]) {
            double[] a = (double[]) o;
            sb.append('['); for (int i = 0; i < a.length; i++) { if (i > 0) sb.append(','); write(sb, a[i]); } sb.append(']');
        }
        else str(sb, String.valueOf(o));
    }
    private static void str(StringBuilder sb, String s) {
        sb.append('"');
        for (int i = 0; i < s.length(); i++) {
            char c = s.charAt(i);
            if (c == '"') sb.append("\\\"");
            else if (c == '\\') sb.append("\\\\");
            else if (c == '\n') sb.append("\\n");
            else if (c == '\r') sb.append("\\r");
            else if (c == '\t') sb.append("\\t");
            else if (c < 0x20 || c > 0x7e || c == '<' || c == '>' || c == '&') sb.append(String.format("\\u%04x", (int) c));
            else sb.append(c);
        }
        sb.append('"');
    }

    /** Lee un JSON mínimo (objeto/array/cadena/número/bool/null). */
    static Object parse(String s) {
        int[] i = {0};
        try { return val(s, i); } catch (RuntimeException e) { return null; }
    }
    private static void ws(String s, int[] i) { while (i[0] < s.length() && Character.isWhitespace(s.charAt(i[0]))) i[0]++; }
    private static Object val(String s, int[] i) {
        ws(s, i);
        char c = s.charAt(i[0]);
        if (c == '{') {
            Map<String, Object> m = new LinkedHashMap<>(); i[0]++; ws(s, i);
            if (s.charAt(i[0]) == '}') { i[0]++; return m; }
            while (true) {
                ws(s, i); String k = (String) val(s, i); ws(s, i); i[0]++;
                m.put(k, val(s, i)); ws(s, i);
                if (s.charAt(i[0]++) == '}') return m;
            }
        }
        if (c == '[') {
            List<Object> l = new ArrayList<>(); i[0]++; ws(s, i);
            if (s.charAt(i[0]) == ']') { i[0]++; return l; }
            while (true) { l.add(val(s, i)); ws(s, i); if (s.charAt(i[0]++) == ']') return l; }
        }
        if (c == '"') {
            StringBuilder sb = new StringBuilder(); i[0]++;
            while (true) {
                char d = s.charAt(i[0]++);
                if (d == '"') return sb.toString();
                if (d == '\\') {
                    char e = s.charAt(i[0]++);
                    if (e == 'n') sb.append('\n'); else if (e == 't') sb.append('\t'); else if (e == 'r') sb.append('\r');
                    else if (e == 'b') sb.append('\b'); else if (e == 'f') sb.append('\f');
                    else if (e == 'u') { sb.append((char) Integer.parseInt(s.substring(i[0], i[0] + 4), 16)); i[0] += 4; }
                    else sb.append(e);
                } else sb.append(d);
            }
        }
        if (s.startsWith("true", i[0]))  { i[0] += 4; return Boolean.TRUE; }
        if (s.startsWith("false", i[0])) { i[0] += 5; return Boolean.FALSE; }
        if (s.startsWith("null", i[0]))  { i[0] += 4; return null; }
        int st = i[0];
        while (i[0] < s.length() && "+-0123456789.eE".indexOf(s.charAt(i[0])) >= 0) i[0]++;
        double d = Double.parseDouble(s.substring(st, i[0]));
        return d == Math.rint(d) && Math.abs(d) < 1e15 ? (Object) (long) d : (Object) d;
    }

    private static void dispatch(String name, String data) {
        Object v = data == null || data.isEmpty() ? null : parse(data);
        Object val = v instanceof Map ? ((Map<?, ?>) v).get("v") : null;
        if (name.startsWith("ui:") && !name.equals("ui:ready")) { System.err.println("[spkui-ui] " + name.substring(3) + ": " + val); return; }
        Consumer<Object> f = handlers.get(name);
        if (f == null) f = handlers.get("*");
        if (f == null) return;
        try { f.accept(val); } catch (Throwable t) { t.printStackTrace(); }
    }

    /** HTML de la ventana (para depurar). */
    public static String page() {
        Map<String, Object> tree = new LinkedHashMap<>();
        tree.put("theme", theme); tree.put("primary", primary); tree.put("state", state); tree.put("c", stack.peekLast());
        return "<!doctype html><meta charset=utf-8><meta name=viewport content=\"width=device-width,initial-scale=1\">"
             + "<link rel=stylesheet href=\"spork.min.css\"><body><div id=app></div><script src=\"spork.min.js\"></script>"
             + "<script src=\"ui.js\"></script><script>Ui.build(" + json(tree) + ");</script>";
    }

    /** Abre la ventana y bloquea hasta cerrarla (hilo principal). */
    public static int run() {
        Spkui.onMessage(Ui::dispatch);
        return Spkui.run(page(), title, w, h, ".", flags);
    }

    // cambios en la ventana abierta
    public static boolean set(String key, Object value) { return Spkui.eval("Ui.set(" + json(key) + "," + json(value) + ")") == 0; }
    public static boolean plotData(String id, double[] d) { return Spkui.eval("Ui.plot(" + json(id) + "," + json(d) + ")") == 0; }
    public static boolean push(String id, double v) { return Spkui.eval("Ui.push(" + json(id) + "," + json(v) + ")") == 0; }
    public static boolean every(String name, int ms) { return Spkui.eval("Ui.every(" + json(name) + "," + ms + ")") == 0; }
    public static boolean cancel(String name) { return Spkui.eval("Ui.cancel(" + json(name) + ")") == 0; }
}
