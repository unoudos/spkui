// spkui_ui.hpp — ventanas con widgets desde C++, sin escribir HTML. Misma capa que spkui_ui.h (C), spkui.ui (Python), Spkui\Ui (PHP) y Ui (C#).
// Una sola cabecera (C++11) sobre spkui.hpp: carga la librería en tiempo de ejecución, sin enlazar nada. Linux: compilar con -ldl.
//
//   #include "spkui_ui.hpp"
//   int main() {
//     static int n = 0;
//     spkui::ui::window("Contador", 360, 260);
//     spkui::ui::h1("Contador");
//     spkui::ui::bind("n", "Valor: {}");
//     spkui::ui::row([] { spkui::ui::button("mas", "+1"); spkui::ui::button("reset", "Reset", {{"variant", "outlined"}}); });
//     spkui::ui::state("n", 0);
//     spkui::ui::on("mas",   [] { spkui::ui::set("n", ++n); });
//     spkui::ui::on("reset", [] { spkui::ui::set("n", n = 0); });
//     return spkui::ui::run();          // bloquea hasta cerrar la ventana
//   }
//
// Los atributos son los de HTML (ver c/ui/UI.md) y se pasan entre llaves: {{"min", 430}, {"max", 440}, {"style", "color:red"}}.
// Valores: texto, número o bool. Contenedores con lambda: row([]{ … }), row({{"align", "start"}}, []{ … }); también col, card, div, box.
// Eventos: on("id", [](const Value& v){ … v.num() / v.str() / v.boolean() }) o on("id", []{ … }) para los botones;
//          on_any([](const std::string& id, const Value& v){ … }) recibe los que no tienen manejador; "ui:ready" = ventana construida.
#ifndef SPKUI_UI_HPP
#define SPKUI_UI_HPP

#include "spkui.hpp"
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <functional>
#include <iostream>
#include <map>
#include <set>
#include <string>
#include <utility>
#include <vector>

namespace spkui {
namespace ui {

// Valor de un atributo, ya como JSON.
struct Val {
  std::string json;
  Val(const char* s);
  Val(const std::string& s);
  Val(bool b) : json(b ? "true" : "false") {}
  Val(int n) : json(std::to_string(n)) {}
  Val(unsigned n) : json(std::to_string(n)) {}
  Val(long n) : json(std::to_string(n)) {}
  Val(long long n) : json(std::to_string(n)) {}
  Val(double d);
};
typedef std::vector<std::pair<std::string, Val>> Attrs;

// Dato de un evento: lo que llega en {"v": …} (slider, input, select, checkbox). Los botones no llevan valor.
struct Value {
  bool has = false;
  std::string raw;                  // el valor tal cual venía (JSON)
  double num() const { return has ? std::strtod((raw.size() && raw[0] == '"' ? str() : raw).c_str(), nullptr) : 0.0; }
  bool boolean() const { return has && (raw.compare(0, 4, "true") == 0 || (raw != "false" && raw != "null" && num() != 0)); }
  std::string str() const;
};

namespace detail {

inline std::string quote(const std::string& s) {   // JSON seguro dentro de <script>: escapa < > & ' " \ y los controles
  std::string o = "\"";
  for (size_t i = 0; i < s.size(); i++) {
    unsigned char c = (unsigned char)s[i];
    char b[8];
    switch (c) {
      case '"': o += "\\\""; break;
      case '\\': o += "\\\\"; break;
      case '\n': o += "\\n"; break;
      case '\r': o += "\\r"; break;
      case '\t': o += "\\t"; break;
      default:
        if (c < 0x20 || c == '<' || c == '>' || c == '&' || c == '\'') { std::snprintf(b, sizeof b, "\\u%04x", c); o += b; }
        else if (c == 0xE2 && i + 2 < s.size() && (unsigned char)s[i + 1] == 0x80 && ((unsigned char)s[i + 2] == 0xA8 || (unsigned char)s[i + 2] == 0xA9)) {
          o += (unsigned char)s[i + 2] == 0xA8 ? "\\u2028" : "\\u2029"; i += 2;   // separadores de línea de JS
        } else o += (char)c;
    }
  }
  return o + "\"";
}
inline std::string number(double d) {
  if (!std::isfinite(d)) return "0";
  char b[40];
  std::snprintf(b, sizeof b, "%.15g", d);
  return b;
}

struct Ctx {
  std::string title = "spkui", theme = "light", primary;
  unsigned w = 480, h = 360, flags = 0;
  std::string tree;                 // JSON de los hijos de la raíz
  std::vector<bool> first;          // por nivel: todavía no se ha escrito ningún hijo
  std::map<std::string, std::string> state;
  std::map<std::string, std::function<void(const Value&)>> handlers;
  std::function<void(const std::string&, const Value&)> any;
  Ctx() : first(1, true) {}
};
inline Ctx& g() { static Ctx c; return c; }

inline void sep() { Ctx& c = g(); if (!c.first.back()) c.tree += ','; c.first.back() = false; }

inline bool valid_name(const std::string& k) {
  if (k.empty() || k == "t" || k == "c") return false;
  for (size_t i = 0; i < k.size(); i++) {
    char ch = k[i];
    if (!((ch >= 'a' && ch <= 'z') || (ch >= 'A' && ch <= 'Z') || (ch >= '0' && ch <= '9') || ch == '_' || ch == '-')) return false;
  }
  return true;
}

// Escribe un nodo. Si una clave está en «first» y en «second», gana la de «first» (los valores por defecto del widget).
inline void begin(const std::string& tag, const Attrs& first, const Attrs& second, const std::string* text, bool container) {
  Ctx& c = g();
  sep();
  c.tree += "{\"t\":" + quote(tag);
  std::set<std::string> seen;
  const Attrs* lists[2] = {&first, &second};
  for (int li = 0; li < 2; li++)
    for (size_t i = 0; i < lists[li]->size(); i++) {
      const std::pair<std::string, Val>& kv = (*lists[li])[i];
      if (!valid_name(kv.first)) { std::cerr << "[spkui-ui] atributo ignorado: nombre no válido \"" << kv.first << "\"\n"; continue; }
      if (!seen.insert(kv.first).second) continue;
      c.tree += "," + quote(kv.first) + ":" + kv.second.json;
    }
  if (text) c.tree += ",\"text\":" + quote(*text);
  if (container) { c.tree += ",\"c\":["; c.first.push_back(true); }
  else c.tree += "}";
}
inline void end_container() { Ctx& c = g(); c.tree += "]}"; c.first.pop_back(); }

inline void leaf(const std::string& tag, const Attrs& defs, const Attrs& user, const char* text = nullptr) {
  std::string t = text ? text : "";
  begin(tag, defs, user, text ? &t : nullptr, false);
}

inline void dispatch(const std::string& name, const std::string& data) {
  Value v;
  size_t k = data.find("\"v\":");
  if (k != std::string::npos) {
    size_t i = k + 4;
    while (i < data.size() && (data[i] == ' ' || data[i] == '\t')) i++;
    size_t j = i;
    if (i < data.size() && data[i] == '"') {                    // cadena: hasta la comilla de cierre sin escapar
      for (j = i + 1; j < data.size() && data[j] != '"'; j++) if (data[j] == '\\') j++;
      j = j < data.size() ? j + 1 : data.size();
    } else while (j < data.size() && data[j] != ',' && data[j] != '}') j++;
    v.raw = data.substr(i, j - i);
    while (!v.raw.empty() && (v.raw.back() == ' ' || v.raw.back() == '\n')) v.raw.pop_back();
    v.has = true;
  }
  Ctx& c = g();
  if (name.compare(0, 3, "ui:") == 0 && name != "ui:ready") {
    std::cerr << "[spkui-ui] " << name.substr(3) << ": " << (v.has ? v.str() : data) << "\n";
    return;
  }
  try {
    std::map<std::string, std::function<void(const Value&)>>::iterator it = c.handlers.find(name);
    if (it != c.handlers.end()) it->second(v);
    else if (c.any) c.any(name, v);
  } catch (const std::exception& e) { std::cerr << "spkui: error en el manejador de «" << name << "»: " << e.what() << "\n"; }
  catch (...) { std::cerr << "spkui: error en el manejador de «" << name << "»\n"; }
}

}  // namespace detail

inline Val::Val(const char* s) : json(detail::quote(s ? s : "")) {}
inline Val::Val(const std::string& s) : json(detail::quote(s)) {}
inline Val::Val(double d) : json(detail::number(d)) {}

inline std::string Value::str() const {
  if (raw.empty() || raw[0] != '"') return raw;
  std::string o;
  for (size_t i = 1; i < raw.size() && raw[i] != '"'; i++) {
    if (raw[i] != '\\' || i + 1 >= raw.size()) { o += raw[i]; continue; }
    char e = raw[++i];
    if (e == 'n') o += '\n'; else if (e == 't') o += '\t'; else if (e == 'r') o += '\r';
    else if (e == 'u' && i + 4 < raw.size()) {                  // \uXXXX → UTF-8 (sin pares sustitutos)
      unsigned cp = (unsigned)std::strtoul(raw.substr(i + 1, 4).c_str(), nullptr, 16); i += 4;
      if (cp < 0x80) o += (char)cp;
      else if (cp < 0x800) { o += (char)(0xC0 | (cp >> 6)); o += (char)(0x80 | (cp & 0x3F)); }
      else { o += (char)(0xE0 | (cp >> 12)); o += (char)(0x80 | ((cp >> 6) & 0x3F)); o += (char)(0x80 | (cp & 0x3F)); }
    } else o += e;
  }
  return o;
}

// ---- ventana ----

// Empieza una ventana nueva (descarta lo anterior; los on() ya registrados se conservan).
inline void window(const std::string& title = "spkui", unsigned width = 480, unsigned height = 360) {
  detail::Ctx& c = detail::g();
  c.title = title; c.w = width; c.h = height;
  c.tree.clear(); c.first.assign(1, true); c.state.clear();
}
inline void theme(const std::string& name = "light", const std::string& primary = "") { detail::g().theme = name; detail::g().primary = primary; }
inline void flags(unsigned f) { detail::g().flags = f; }       // spkui::DEVTOOLS, spkui::NO_DMABUF…

// ---- contenedores ----

inline void box(const std::string& tag, const Attrs& attrs, const std::function<void()>& body) {
  if (detail::g().first.size() > 32) throw std::runtime_error("spkui.ui: demasiados contenedores anidados");
  detail::begin(tag, attrs, Attrs(), nullptr, true);
  try { body(); } catch (...) { detail::end_container(); throw; }
  detail::end_container();
}
inline void div(const std::function<void()>& b) { box("div", Attrs(), b); }
inline void div(const Attrs& a, const std::function<void()>& b) { box("div", a, b); }
inline void row(const std::function<void()>& b) { box("row", Attrs(), b); }
inline void row(const Attrs& a, const std::function<void()>& b) { box("row", a, b); }
inline void col(const std::function<void()>& b) { box("col", Attrs(), b); }
inline void col(const Attrs& a, const std::function<void()>& b) { box("col", a, b); }
inline void card(const std::function<void()>& b) { box("card", Attrs(), b); }
inline void card(const Attrs& a, const std::function<void()>& b) { box("card", a, b); }

// ---- widgets ----

// Forma genérica: cualquier etiqueta de UI.md.
inline void tag(const std::string& name, const Attrs& attrs = Attrs(), const char* text = nullptr) { detail::leaf(name, Attrs(), attrs, text); }

inline void h1(const std::string& t, const Attrs& a = Attrs())   { detail::leaf("h1", Attrs(), a, t.c_str()); }
inline void h2(const std::string& t, const Attrs& a = Attrs())   { detail::leaf("h2", Attrs(), a, t.c_str()); }
inline void h3(const std::string& t, const Attrs& a = Attrs())   { detail::leaf("h3", Attrs(), a, t.c_str()); }
inline void p(const std::string& t, const Attrs& a = Attrs())    { detail::leaf("p", Attrs(), a, t.c_str()); }
inline void span(const std::string& t, const Attrs& a = Attrs()) { detail::leaf("span", Attrs(), a, t.c_str()); }
inline void hr(const Attrs& a = Attrs())                         { detail::leaf("hr", Attrs(), a); }
// Texto que lee el estado «key»; en fmt, {} es el valor. dec: decimales (-1 = sin fijar).
inline void bind(const std::string& key, const std::string& fmt = "{}", int dec = -1, const Attrs& a = Attrs()) {
  Attrs d; d.push_back(std::make_pair("bind", Val(key)));
  if (dec >= 0) d.push_back(std::make_pair("dec", Val(dec)));
  detail::leaf("p", a, d, fmt.c_str());
}

inline void button(const std::string& id, const std::string& text, const Attrs& a = Attrs()) {
  Attrs d; d.push_back(std::make_pair("id", Val(id)));
  detail::leaf("button", d, a, text.c_str());
}
inline void input(const Attrs& a) { detail::leaf("input", Attrs(), a); }
inline void slider(const std::string& id, double min, double max, double value, const Attrs& a = Attrs()) {
  Attrs d;
  d.push_back(std::make_pair("id", Val(id))); d.push_back(std::make_pair("type", Val("range")));
  d.push_back(std::make_pair("min", Val(min))); d.push_back(std::make_pair("max", Val(max)));
  d.push_back(std::make_pair("value", Val(value))); d.push_back(std::make_pair("live", Val(true)));
  detail::leaf("input", d, a);
}
inline void slider(const std::string& id, double min, double max) { slider(id, min, max, min); }
inline void checkbox(const std::string& id, const std::string& text = "", bool checked = false, const Attrs& a = Attrs()) {
  Attrs d;
  d.push_back(std::make_pair("id", Val(id))); d.push_back(std::make_pair("type", Val("checkbox"))); d.push_back(std::make_pair("checked", Val(checked)));
  detail::leaf("input", d, a, text.empty() ? nullptr : text.c_str());
}
// options: "a=Uno|b=Dos" o una lista de textos.
inline void select(const std::string& id, const std::string& options, const std::string& value = "", const Attrs& a = Attrs()) {
  Attrs d;
  d.push_back(std::make_pair("id", Val(id))); d.push_back(std::make_pair("options", Val(options)));
  if (!value.empty()) d.push_back(std::make_pair("value", Val(value)));
  detail::leaf("select", d, a);
}
inline void select(const std::string& id, const std::vector<std::string>& options, const std::string& value = "", const Attrs& a = Attrs()) {
  std::string o;
  for (size_t i = 0; i < options.size(); i++) o += (i ? "|" : "") + options[i];
  select(id, o, value, a);
}
inline void progress(const std::string& bind, double min = 0, double max = 100, const Attrs& a = Attrs()) {
  Attrs d;
  d.push_back(std::make_pair("bind", Val(bind))); d.push_back(std::make_pair("min", Val(min))); d.push_back(std::make_pair("max", Val(max)));
  detail::leaf("progress", d, a);
}
inline void alert(const std::string& text, const std::string& variant = "", const Attrs& a = Attrs()) {
  Attrs d; if (!variant.empty()) d.push_back(std::make_pair("variant", Val(variant)));
  detail::leaf("alert", d, a, text.c_str());
}
// Gráfica de líneas; ymin == ymax → autoescala.
inline void plot(const std::string& id, int height = 160, double ymin = 0, double ymax = 0, int points = 512, const Attrs& a = Attrs()) {
  Attrs d;
  d.push_back(std::make_pair("id", Val(id))); d.push_back(std::make_pair("height", Val(height)));
  d.push_back(std::make_pair("ymin", Val(ymin))); d.push_back(std::make_pair("ymax", Val(ymax))); d.push_back(std::make_pair("points", Val(points)));
  detail::leaf("plot", d, a);
}
inline void canvas(const std::string& id, int width = 300, int height = 150, const Attrs& a = Attrs()) {
  Attrs d;
  d.push_back(std::make_pair("id", Val(id))); d.push_back(std::make_pair("width", Val(width))); d.push_back(std::make_pair("height", Val(height)));
  detail::leaf("canvas", d, a);
}
// Escape: HTML propio, tal cual.
inline void html(const std::string& code, const Attrs& a = Attrs()) {
  Attrs d; d.push_back(std::make_pair("html", Val(code)));
  detail::leaf("html", d, a);
}
// Estado inicial que no es de ningún widget.
inline void state(const std::string& key, const Val& v) { detail::g().state[key] = v.json; }

// ---- eventos ----

inline void on(const std::string& id, std::function<void(const Value&)> fn) { detail::g().handlers[id] = fn; }
inline void on(const std::string& id, std::function<void()> fn) { detail::g().handlers[id] = [fn](const Value&) { fn(); }; }
inline void on_any(std::function<void(const std::string&, const Value&)> fn) { detail::g().any = fn; }

// ---- ejecución ----

// El HTML de la ventana (para depurar). ui.js, spork.min.js y spork.min.css los sirve la propia librería.
inline std::string page() {
  detail::Ctx& c = detail::g();
  std::string st = "{";
  bool first = true;
  for (std::map<std::string, std::string>::const_iterator it = c.state.begin(); it != c.state.end(); ++it) {
    if (!first) st += ",";
    first = false;
    st += detail::quote(it->first) + ":" + it->second;
  }
  st += "}";
  return "<!doctype html><meta charset=utf-8><meta name=viewport content=\"width=device-width,initial-scale=1\">"
         "<link rel=stylesheet href=\"spork.min.css\"><body><div id=app></div>"
         "<script src=\"spork.min.js\"></script><script src=\"ui.js\"></script>"
         "<script>Ui.build({\"theme\":" + detail::quote(c.theme) + ",\"primary\":" + detail::quote(c.primary) +
         ",\"state\":" + st + ",\"c\":[" + c.tree + "]});</script>";
}

// Arma la página y abre la ventana (bloquea hasta cerrarla).
inline int run(const std::string& base_dir = ".") {
  spkui::on_message(detail::dispatch);
  return spkui::run(page(), detail::g().title, detail::g().w, detail::g().h, base_dir, detail::g().flags);
}

// Cambios en la ventana abierta (desde un manejador o desde otro hilo).
inline int eval(const std::string& js) { return spkui::eval(js); }
inline int close() { return spkui::close(); }
inline int set(const std::string& key, const Val& v) { return spkui::eval("Ui.set(" + detail::quote(key) + "," + v.json + ")"); }
// Temporizador en la página: cada ms llega el evento «name» (sin datos) a on(name).
inline int every(const std::string& name, int ms) { return spkui::eval("Ui.every(" + detail::quote(name) + "," + std::to_string(ms) + ")"); }
inline int cancel(const std::string& name) { return spkui::eval("Ui.cancel(" + detail::quote(name) + ")"); }
inline int plot_call(const char* fn, const std::string& id, const std::vector<double>& d) {
  std::string a = "[";
  for (size_t i = 0; i < d.size(); i++) a += (i ? "," : "") + detail::number(d[i]);
  return spkui::eval(std::string("Ui.") + fn + "(" + detail::quote(id) + "," + a + "])");
}
inline int plot_data(const std::string& id, const std::vector<double>& d) { return plot_call("plot", id, d); }   // sustituye los datos
inline int push(const std::string& id, const std::vector<double>& d) { return plot_call("push", id, d); }      // añade valores (se desplaza)
inline int push(const std::string& id, double v) { return plot_call("push", id, std::vector<double>(1, v)); }

}  // namespace ui
}  // namespace spkui
#endif
