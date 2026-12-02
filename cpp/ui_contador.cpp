// Ejemplo: contador con widgets, sin escribir HTML.   g++ -std=c++11 ui_contador.cpp -o ui_contador -ldl
#include "spkui_ui.hpp"
using namespace spkui;

int main() {
  static int n = 0;
  ui::window("Contador (C++)", 360, 260);
  ui::h1("Contador", {{"style", "text-align:center"}});
  ui::bind("n", "Valor: {}", -1, {{"style", "text-align:center"}});
  ui::row([] {
    ui::button("mas", "+1");
    ui::button("reset", "Reset", {{"variant", "outlined"}});
  });
  ui::state("n", 0);
  ui::on("mas",   [] { ui::set("n", ++n); });
  ui::on("reset", [] { ui::set("n", n = 0); });
  return ui::run();
}
