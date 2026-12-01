package dev.spkui;

/** Ejemplo: contador. Compila y ejecuta con JNA en el classpath:  java -cp .:jna.jar dev.spkui.Contador */
public class Contador {
    static int n = 0;

    public static void main(String[] args) {
        String html = "<body style='font:20px sans-serif;text-align:center;padding:2em'>"
            + "<h1 id=n>0</h1>"
            + "<button onclick=\"spkui_emit('mas', {})\">+1</button> "
            + "<button onclick=\"spkui_emit('reset', {})\">Reset</button></body>";
        Spkui.onMessage((name, data) -> {
            n = name.equals("mas") ? n + 1 : 0;
            Spkui.eval("document.getElementById('n').textContent = " + n);
        });
        Spkui.run(html, "Contador (Java)", 360, 240);
    }
}
