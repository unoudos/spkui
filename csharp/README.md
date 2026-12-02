# Spkui para C#

Ventanas de escritorio con HTML/CSS/JS desde C# (WebView nativo, sin Electron).

```
dotnet add package Spkui
```

```csharp
Spkui.OnMessage((name, data) => Spkui.Eval("document.title = 'recibido'"));
Spkui.Run("<button onclick=\"spkui_emit('clic', {})\">Pulsa</button>", "Demo", 400, 300);
```

## Un solo archivo (.NET 10)

```csharp
#:package Spkui@0.2.0-beta.1
Spkui.OnMessage((name, data) => Spkui.Eval("document.title = 'recibido'"));
Spkui.Run("<button onclick=\"spkui_emit('clic', {})\">Pulsa</button>", "Demo", 400, 300);
```

Guárdalo como `app.cs` y ejecuta `dotnet run app.cs`, sin `.csproj`.

## Sin escribir HTML

```csharp
int n = 0;
Ui.Window("Contador", 360, 260);
Ui.H1("Contador");
Ui.Bind("n", "Valor: {}");
Ui.Row(() => { Ui.Button("mas", "+1"); Ui.Button("reset", "Reset"); });
Ui.State("n", 0);
Ui.On("mas", () => Ui.Set("n", ++n));
Ui.On("reset", () => Ui.Set("n", n = 0));
Ui.Run();
```

Los widgets y atributos son los de [UI.md](https://github.com/unoudos/spkui/blob/main/c/ui/UI.md), iguales en todos los lenguajes.

## Ejecutable nativo (AOT)

Compatible con Native AOT: `dotnet publish app.cs` (o `PublishAot` en un proyecto) da un `.exe` de unos 2-5 MB que no necesita .NET instalado. En Windows hace falta
«Desarrollo para el escritorio con C++» de Visual Studio, y la `spkui.dll` va junto al `.exe`.

La librería nativa (`spkui.dll` / `libspkui.so` / `libspkui.dylib`) se descarga de la release de GitHub la primera vez
(se verifica su SHA256) y queda en la caché del usuario. `SPKUI_DLL=ruta` usa una local; `SPKUI_NO_DOWNLOAD=1` lo desactiva.
