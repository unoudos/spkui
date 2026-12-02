package dev.spkui;

/** Ejemplo de la capa Ui: java -cp .:jna.jar dev.spkui.UiContador (hace falta ui.js junto a la ventana, como en las demás capas). */
public class UiContador {
    static int n = 0;

    public static void main(String[] args) {
        Ui.window("Contador (Ui en Java)", 360, 260);
        Ui.col(() -> {
            Ui.h1("Contador");
            Ui.bind("n");
            Ui.row(() -> {
                Ui.button("mas", "+1");
                Ui.button("reset", "Reset");
            });
        });
        Ui.state("n", 0);
        Ui.on("mas", () -> Ui.set("n", ++n));
        Ui.on("reset", () -> { n = 0; Ui.set("n", 0); });
        Ui.run();
    }
}
