// Ejemplo: contador.   g++ -std=c++11 contador.cpp -o contador -ldl
#include "spkui.hpp"

int main() {
  static int n = 0;
  spkui::on_message([](const std::string& name, const std::string&) {
    n = name == "mas" ? n + 1 : 0;
    spkui::eval("document.getElementById('n').textContent = " + std::to_string(n));
  });
  return spkui::run("<body style='font:20px sans-serif;text-align:center;padding:2em'><h1 id=n>0</h1>"
                    "<button onclick=\"spkui_emit('mas', {})\">+1</button> "
                    "<button onclick=\"spkui_emit('reset', {})\">Reset</button></body>", "Contador (C++)", 360, 240);
}
