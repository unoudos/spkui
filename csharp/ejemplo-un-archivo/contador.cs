#:project ../lib/Spkui.csproj
#:package Spkui@0.3.2-beta.1

// Un solo archivo, sin .csproj (.NET 10):   dotnet run contador.cs
// Para probar con el código de este repositorio en vez del paquete, cambia la línea de arriba por:
//   #:project ../lib/Spkui.csproj
int n = 0;
Spkui.OnMessage((name, data) =>
{
    n = name == "mas" ? n + 1 : 0;
    Spkui.Eval($"document.getElementById('n').textContent = {n}");
});
Spkui.Run("<body style='font:20px sans-serif;text-align:center;padding:2em'><h1 id=n>0</h1>"
        + "<button onclick=\"spkui_emit('mas', {})\">+1</button> "
        + "<button onclick=\"spkui_emit('reset', {})\">Reset</button></body>", "Contador (C#)", 360, 240);
