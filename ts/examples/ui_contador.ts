import * as ui from "../src/ui.ts";

let n = 0;
ui.window("Contador", 360, 260);
ui.h1("Contador");
ui.bind("n", "Valor: {}");
ui.row(() => {
  ui.button("mas", "+1");
  ui.button("reset", "Reset", { variant: "outlined" });
});
ui.state("n", 0);

ui.on("mas", () => ui.set("n", ++n));
ui.on("reset", () => ui.set("n", (n = 0)));

ui.run();
