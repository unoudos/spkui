package dev.spkui;

import com.sun.jna.Callback;
import com.sun.jna.Library;
import com.sun.jna.Native;
import com.sun.jna.Pointer;

import java.io.File;
import java.util.ArrayList;
import java.util.List;
import java.util.function.BiConsumer;

/**
 * spkui — ventanas de escritorio con HTML/CSS/JS desde Java (WebView nativo, sin Electron).
 *
 * <pre>
 * Spkui.onMessage((name, data) -> Spkui.eval("document.title = 'recibido'"));
 * Spkui.run("&lt;button onclick=\"spkui_emit('clic', {})\"&gt;Pulsa&lt;/button&gt;", "Demo", 400, 300);
 * </pre>
 *
 * {@code run} bloquea hasta que se cierra la ventana y debe llamarse desde el hilo principal
 * (en macOS arranca la JVM con {@code -XstartOnFirstThread}). Desde la página, {@code spkui_emit(nombre, datos)}
 * llega al manejador de {@link #onMessage}. Necesita JNA (net.java.dev.jna:jna) en el classpath.
 */
public final class Spkui {
    public static final int DEVTOOLS = 1, FRAMELESS = 2, ALWAYS_ON_TOP = 4, NO_DMABUF = 8;

    private interface MessageCb extends Callback {
        void invoke(String name, String data, Pointer user);
    }

    private interface Lib extends Library {
        String spkui_version();
        void spkui_set_message_callback(MessageCb cb, Pointer user);
        int spkui_eval(String js);
        int spkui_close();
        int spkui_run_html(String html, String title, int width, int height, String baseDir, int flags);
        int spkui_open(String path, int flags);
    }

    private static Lib lib;
    private static MessageCb keep;   // el callback tiene que seguir vivo mientras la librería lo pueda llamar

    private Spkui() {}

    private static String libName() {
        String os = System.getProperty("os.name").toLowerCase();
        return os.contains("win") ? "spkui.dll" : os.contains("mac") ? "libspkui.dylib" : "libspkui.so";
    }

    /** Busca la librería: SPKUI_DLL, junto al programa, ./lib, ../target/release (desarrollo) o C:\spork (Windows). */
    static String find() {
        String name = libName();
        List<String> cands = new ArrayList<>();
        String env = System.getenv("SPKUI_DLL");
        if (env != null && !env.isEmpty()) cands.add(env);
        for (String d : new String[] {".", "lib", "..", "../target/release", "../../target/release"}) cands.add(new File(d, name).getPath());
        if (System.getProperty("os.name").toLowerCase().contains("win")) {
            cands.add("C:\\spork\\" + name);
            cands.add("C:\\spork_studio\\" + name);
        }
        String old = System.getenv("VSPK_DLL");   // alias antiguo: el último, por si apunta a una librería vieja
        if (old != null && !old.isEmpty()) cands.add(old);
        for (String c : cands) if (new File(c).isFile()) return new File(c).getAbsolutePath();
        return download(name);   // última opción: bajarla de la release de GitHub (SPKUI_NO_DOWNLOAD=1 lo desactiva)
    }

    /** Versión de la librería nativa que se descarga (tag vX de la release de GitHub). */
    public static final String LIB_VERSION = "0.2.0-beta.1";

    /** Descarga la librería de la release de GitHub de esta versión (verifica SHA256) a la caché del usuario. */
    private static String download(String name) {
        if (System.getenv("SPKUI_NO_DOWNLOAD") != null)
            throw new IllegalStateException("No encuentro " + name + "; define SPKUI_DLL=ruta (la descarga automática está desactivada)");
        try {
            String os = System.getProperty("os.name").toLowerCase();
            String osName = os.contains("win") ? "windows" : os.contains("mac") ? "macos" : "linux";
            String ext = os.contains("win") ? "dll" : os.contains("mac") ? "dylib" : "so";
            String a = System.getProperty("os.arch").toLowerCase();
            String arch = (a.contains("aarch64") || a.contains("arm64")) ? "arm64" : "x64";
            String asset = "spkui-" + osName + "-" + arch + "." + ext;
            String home = System.getenv("SPKUI_HOME");
            if (home == null || home.isEmpty()) {
                if (os.contains("win")) {
                    String b = System.getenv("LOCALAPPDATA");
                    home = new File(b != null ? b : System.getProperty("java.io.tmpdir"), "spkui").getPath();
                } else {
                    String b = System.getenv("XDG_CACHE_HOME");
                    home = new File(b != null ? b : System.getProperty("user.home") + "/.cache", "spkui").getPath();
                }
            }
            File dir = new File(home, LIB_VERSION);
            File dest = new File(dir, name);
            if (dest.isFile()) return dest.getAbsolutePath();
            dir.mkdirs();
            String base = System.getenv("SPKUI_RELEASE_URL");
            if (base == null || base.isEmpty()) base = "https://github.com/unoudos/spkui/releases/download/v" + LIB_VERSION + "/";
            if (!base.endsWith("/")) base += "/";
            java.net.http.HttpClient cli = java.net.http.HttpClient.newBuilder().followRedirects(java.net.http.HttpClient.Redirect.ALWAYS).build();
            String sums = new String(get(cli, base + "SHA256SUMS"), java.nio.charset.StandardCharsets.UTF_8);
            String want = null;
            for (String ln : sums.split("\\r?\\n")) {
                String[] f = ln.trim().split("\\s+");
                if (f.length >= 2 && f[1].replaceFirst("^\\*", "").equals(asset)) { want = f[0].toLowerCase(); break; }
            }
            if (want == null) throw new IllegalStateException("SHA256SUMS de la release v" + LIB_VERSION + " no incluye " + asset);
            byte[] data = get(cli, base + asset);
            StringBuilder hex = new StringBuilder();
            for (byte b : java.security.MessageDigest.getInstance("SHA-256").digest(data)) hex.append(String.format("%02x", b));
            if (!hex.toString().equals(want)) throw new IllegalStateException("SHA256 de " + asset + " no coincide: descarga rechazada");
            File tmp = new File(dir, name + ".part");
            java.nio.file.Files.write(tmp.toPath(), data);
            java.nio.file.Files.move(tmp.toPath(), dest.toPath(), java.nio.file.StandardCopyOption.REPLACE_EXISTING);
            return dest.getAbsolutePath();
        } catch (IllegalStateException e) {
            throw e;
        } catch (Exception e) {
            throw new IllegalStateException("No pude descargar la librería (" + e + "); define SPKUI_DLL=ruta para usar una local", e);
        }
    }

    private static byte[] get(java.net.http.HttpClient cli, String url) throws Exception {
        java.net.http.HttpResponse<byte[]> r = cli.send(java.net.http.HttpRequest.newBuilder(java.net.URI.create(url)).build(),
            java.net.http.HttpResponse.BodyHandlers.ofByteArray());
        if (r.statusCode() != 200) throw new IllegalStateException(url + ": HTTP " + r.statusCode());
        return r.body();
    }

    private static synchronized Lib lib() {
        if (lib == null) lib = Native.load(find(), Lib.class);
        return lib;
    }

    public static String version() { return lib().spkui_version(); }

    /** Registra (o quita, con null) el manejador de los spkui_emit(nombre, datos) de la página (datos = JSON como texto). */
    public static void onMessage(BiConsumer<String, String> handler) {
        Lib l = lib();
        keep = handler == null ? null : (name, data, user) -> handler.accept(name, data);
        l.spkui_set_message_callback(keep, null);
    }

    /** Ejecuta JS en la página; seguro desde cualquier hilo. Devuelve 0 si salió bien. */
    public static int eval(String js) { return lib().spkui_eval(js); }

    /** Pide cerrar la ventana (hace volver a {@link #run}). */
    public static int close() { return lib().spkui_close(); }

    /** Abre la ventana y NO vuelve hasta que se cierra. */
    public static int run(String html, String title, int width, int height, String baseDir, int flags) {
        return lib().spkui_run_html(html, title, width, height, baseDir == null ? "." : baseDir, flags);
    }

    public static int run(String html, String title, int width, int height) { return run(html, title, width, height, ".", 0); }

    /** Abre un .htv / .spk / .wsk en este proceso y NO vuelve hasta que se cierra. */
    public static int open(String path, int flags) { return lib().spkui_open(path, flags); }
}
