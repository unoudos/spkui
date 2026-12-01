# Spkui para C#

Ventanas de escritorio con HTML/CSS/JS desde C# (WebView nativo, sin Electron).

```
dotnet add package Spkui
```

```csharp
Spkui.OnMessage((name, data) => Spkui.Eval("document.title = 'recibido'"));
Spkui.Run("<button onclick=\"spkui_emit('clic', {})\">Pulsa</button>", "Demo", 400, 300);
```

La librería nativa (`spkui.dll` / `libspkui.so` / `libspkui.dylib`) se descarga de la release de GitHub la primera vez
(se verifica su SHA256) y queda en la caché del usuario. `SPKUI_DLL=ruta` usa una local; `SPKUI_NO_DOWNLOAD=1` lo desactiva.
