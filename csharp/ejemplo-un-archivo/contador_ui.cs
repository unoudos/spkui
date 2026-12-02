#:project ../lib/Spkui.csproj
#:property OutputType=WinExe
// Contador con widgets, sin escribir HTML (.NET 10):   dotnet run contador_ui.cs
// Cuando el paquete esté en NuGet, cambia la línea de arriba por:   #:package Spkui@0.2.0-beta.1
int n = 0;
Ui.Window("Contador (C#)", 360, 260);
Ui.H1("Contador", new { style = "text-align:center" });
Ui.Bind("n", "Valor: {}", null, new { style = "text-align:center" });
Ui.Row(() =>
{
    Ui.Button("mas", "+1");
    Ui.Button("reset", "Reset", new { variant = "outlined" });
});
Ui.State("n", 0);
Ui.On("mas", () => Ui.Set("n", ++n));
Ui.On("reset", () => Ui.Set("n", n = 0));
Ui.Run();
