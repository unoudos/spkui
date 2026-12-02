// spkui — ventanas de escritorio con HTML/CSS/JS desde C# (WebView nativo, sin Electron).
//
//   Spkui.OnMessage((name, data) => Spkui.Eval("document.title = 'recibido'"));
//   Spkui.Run("<button onclick=\"spkui_emit('clic', {})\">Pulsa</button>", "Demo", 400, 300);
//
// Run bloquea hasta que se cierra la ventana y debe llamarse desde el hilo principal.
// Desde la página, spkui_emit(nombre, datos) llega al manejador de OnMessage (datos = JSON como texto).
using System;
using System.IO;
using System.Reflection;
using System.Runtime.InteropServices;

public static class Spkui
{
    public const uint Devtools = 1, Frameless = 2, AlwaysOnTop = 4, NoDmabuf = 8;

    [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
    private delegate void MessageCb(IntPtr name, IntPtr data, IntPtr user);

    private const string Lib = "spkui";

    [DllImport(Lib, CallingConvention = CallingConvention.Cdecl)] private static extern IntPtr spkui_version();
    [DllImport(Lib, CallingConvention = CallingConvention.Cdecl)] private static extern void spkui_set_message_callback(MessageCb? cb, IntPtr user);
    [DllImport(Lib, CallingConvention = CallingConvention.Cdecl)] private static extern int spkui_eval([MarshalAs(UnmanagedType.LPUTF8Str)] string js);
    [DllImport(Lib, CallingConvention = CallingConvention.Cdecl)] private static extern int spkui_close();
    [DllImport(Lib, CallingConvention = CallingConvention.Cdecl)]
    private static extern int spkui_run_html([MarshalAs(UnmanagedType.LPUTF8Str)] string html, [MarshalAs(UnmanagedType.LPUTF8Str)] string title,
        uint width, uint height, [MarshalAs(UnmanagedType.LPUTF8Str)] string baseDir, uint flags);
    [DllImport(Lib, CallingConvention = CallingConvention.Cdecl)] private static extern int spkui_open([MarshalAs(UnmanagedType.LPUTF8Str)] string path, uint flags);

    private static MessageCb? keep;   // el callback tiene que seguir vivo mientras la librería lo pueda llamar

    static Spkui()
    {
        NativeLibrary.SetDllImportResolver(typeof(Spkui).Assembly, (name, asm, path) =>
            name == Lib ? NativeLibrary.Load(Find()) : IntPtr.Zero);
    }

    /// <summary>Busca la librería: SPKUI_DLL, junto al programa, ./lib, ../target/release (desarrollo) o C:\spork (Windows).</summary>
    private static string Find()
    {
        string file = RuntimeInformation.IsOSPlatform(OSPlatform.Windows) ? "spkui.dll"
                    : RuntimeInformation.IsOSPlatform(OSPlatform.OSX) ? "libspkui.dylib" : "libspkui.so";
        var cands = new System.Collections.Generic.List<string>();
        var env = Environment.GetEnvironmentVariable("SPKUI_DLL");
        if (!string.IsNullOrEmpty(env)) cands.Add(env);
        foreach (var d in new[] { AppContext.BaseDirectory, ".", "lib", "..", "../target/release", "../../target/release" })
            cands.Add(Path.Combine(d, file));
        if (RuntimeInformation.IsOSPlatform(OSPlatform.Windows)) { cands.Add(@"C:\spork\" + file); cands.Add(@"C:\spork_studio\" + file); }
        var old = Environment.GetEnvironmentVariable("VSPK_DLL");   // alias antiguo: el último, por si apunta a una librería vieja
        if (!string.IsNullOrEmpty(old)) cands.Add(old);
        foreach (var c in cands) if (File.Exists(c)) { var full = Path.GetFullPath(c); if (Environment.GetEnvironmentVariable("SPKUI_DEBUG") != null) Console.Error.WriteLine("spkui: cargando " + full); return full; }
        return Download(file);   // última opción: bajarla de la release de GitHub (SPKUI_NO_DOWNLOAD=1 lo desactiva)
    }

    /// <summary>Versión de la librería nativa que se descarga (tag vX de la release de GitHub).</summary>
    public const string LibVersion = "0.2.0-beta.1";

    /// <summary>Descarga la librería de la release de GitHub de esta versión (verifica SHA256) a la caché del usuario.</summary>
    private static string Download(string file)
    {
        if (Environment.GetEnvironmentVariable("SPKUI_NO_DOWNLOAD") != null)
            throw new FileNotFoundException("No encuentro " + file + "; define SPKUI_DLL=ruta (la descarga automática está desactivada)");
        bool win = RuntimeInformation.IsOSPlatform(OSPlatform.Windows), mac = RuntimeInformation.IsOSPlatform(OSPlatform.OSX);
        string os = win ? "windows" : mac ? "macos" : "linux", ext = win ? "dll" : mac ? "dylib" : "so";
        string arch = RuntimeInformation.OSArchitecture == Architecture.Arm64 ? "arm64" : "x64";
        string asset = $"spkui-{os}-{arch}.{ext}";
        string? home = Environment.GetEnvironmentVariable("SPKUI_HOME");
        if (string.IsNullOrEmpty(home))
            home = win ? Path.Combine(Environment.GetEnvironmentVariable("LOCALAPPDATA") ?? Path.GetTempPath(), "spkui")
                       : Path.Combine(Environment.GetEnvironmentVariable("XDG_CACHE_HOME") ?? Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.UserProfile), ".cache"), "spkui");
        string dir = Path.Combine(home, LibVersion), dest = Path.Combine(dir, file);
        if (File.Exists(dest)) return dest;
        Directory.CreateDirectory(dir);
        string url = Environment.GetEnvironmentVariable("SPKUI_RELEASE_URL") ?? $"https://github.com/unoudos/spkui/releases/download/v{LibVersion}/";
        if (!url.EndsWith("/")) url += "/";
        using var http = new System.Net.Http.HttpClient { Timeout = TimeSpan.FromMinutes(3) };
        string sums = http.GetStringAsync(url + "SHA256SUMS").GetAwaiter().GetResult();
        string? want = null;
        foreach (var ln in sums.Split('\n'))
        {
            var f = ln.Trim().Split((char[]?)null, StringSplitOptions.RemoveEmptyEntries);
            if (f.Length >= 2 && f[1].TrimStart('*') == asset) { want = f[0].ToLowerInvariant(); break; }
        }
        if (want == null) throw new FileNotFoundException($"SHA256SUMS de la release v{LibVersion} no incluye {asset}");
        byte[] data = http.GetByteArrayAsync(url + asset).GetAwaiter().GetResult();
        if (Convert.ToHexString(System.Security.Cryptography.SHA256.HashData(data)).ToLowerInvariant() != want)
            throw new InvalidDataException($"SHA256 de {asset} no coincide: descarga rechazada");
        File.WriteAllBytes(dest + ".part", data);
        File.Move(dest + ".part", dest, true);
        return dest;
    }

    public static string Version() => Marshal.PtrToStringUTF8(spkui_version()) ?? "";

    /// <summary>Registra (o quita, con null) el manejador de los spkui_emit(nombre, datos) de la página.</summary>
    public static void OnMessage(Action<string, string>? handler)
    {
        // Una excepción que escapara de aquí volvería al código nativo y cerraría el proceso sin decir nada: se captura y se muestra.
        keep = handler == null ? null : (n, d, _) =>
        {
            try { handler(Marshal.PtrToStringUTF8(n) ?? "", Marshal.PtrToStringUTF8(d) ?? ""); }
            catch (Exception e) { Console.Error.WriteLine("spkui: error en OnMessage: " + e); }
        };
        spkui_set_message_callback(keep, IntPtr.Zero);
    }

    /// <summary>Ejecuta JS en la página; seguro desde cualquier hilo. Devuelve 0 si salió bien.</summary>
    public static int Eval(string js) => spkui_eval(js);

    /// <summary>Pide cerrar la ventana (hace volver a Run).</summary>
    public static int Close() => spkui_close();

    /// <summary>Abre la ventana y NO vuelve hasta que se cierra.</summary>
    public static int Run(string html, string title = "spkui", uint width = 800, uint height = 600, string baseDir = ".", uint flags = 0)
        => Sta(() => spkui_run_html(html, title, width, height, baseDir, flags));

    /// <summary>Abre un .htv / .spk / .wsk en este proceso y NO vuelve hasta que se cierra.</summary>
    public static int Open(string path, uint flags = 0) => Sta(() => spkui_open(path, flags));

    // En Windows la ventana necesita un hilo STA (OleInitialize); el hilo principal de .NET suele ser MTA.
    private static int Sta(Func<int> f)
    {
        if (!RuntimeInformation.IsOSPlatform(OSPlatform.Windows) || System.Threading.Thread.CurrentThread.GetApartmentState() == System.Threading.ApartmentState.STA) return f();
        int r = 0;
        var t = new System.Threading.Thread(() => { r = f(); });
        t.SetApartmentState(System.Threading.ApartmentState.STA);
        t.Start(); t.Join();
        return r;
    }
}
