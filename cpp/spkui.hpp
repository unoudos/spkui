// spkui.hpp — ventanas de escritorio con HTML/CSS/JS desde C++ (WebView nativo, sin Electron).
// Una sola cabecera (C++11): carga la librería en tiempo de ejecución, sin enlazar nada.
//
//   #include "spkui.hpp"
//   int main() {
//     spkui::on_message([](const std::string& name, const std::string& data) { spkui::eval("document.title='recibido'"); });
//     return spkui::run("<button onclick=\"spkui_emit('clic', {})\">Pulsa</button>", "Demo", 400, 300);
//   }
//
// run() bloquea hasta que se cierra la ventana y debe llamarse desde el hilo principal.
// Desde la página, spkui_emit(nombre, datos) llega al manejador de on_message (datos = JSON como texto).
// Linux: compilar con -ldl.
#ifndef SPKUI_HPP
#define SPKUI_HPP

#include <cstdlib>
#include <functional>
#include <stdexcept>
#include <string>
#include <vector>
#include <sys/stat.h>
#ifdef _WIN32
  #include <windows.h>
#else
  #include <dlfcn.h>
#endif

namespace spkui {

enum : unsigned { DEVTOOLS = 1, FRAMELESS = 2, ALWAYS_ON_TOP = 4, NO_DMABUF = 8 };

namespace detail {
typedef void (*msg_cb)(const char*, const char*, void*);

struct Api {
  const char* (*version)();
  void (*set_cb)(msg_cb, void*);
  int (*eval)(const char*);
  int (*close)();
  int (*run_html)(const char*, const char*, unsigned, unsigned, const char*, unsigned);
  int (*open)(const char*, unsigned);
};

inline bool exists(const std::string& p) { struct stat st; return stat(p.c_str(), &st) == 0; }

inline std::string find() {
#ifdef _WIN32
  const char* file = "spkui.dll";
#elif defined(__APPLE__)
  const char* file = "libspkui.dylib";
#else
  const char* file = "libspkui.so";
#endif
  std::vector<std::string> c;
  const char* env = std::getenv("SPKUI_DLL");
  if (env && *env) c.push_back(env);
  for (const char* d : {".", "lib", "..", "../target/release", "../../target/release"}) c.push_back(std::string(d) + "/" + file);
#ifdef _WIN32
  c.push_back(std::string("C:\\spork\\") + file);
  c.push_back(std::string("C:\\spork_studio\\") + file);
#endif
  const char* old = std::getenv("VSPK_DLL");   // alias antiguo: el último, por si apunta a una librería vieja
  if (old && *old) c.push_back(old);
  for (auto& p : c) if (exists(p)) return p;
  throw std::runtime_error(std::string("No encuentro ") + file + "; define SPKUI_DLL=ruta o copia la libreria junto al programa");
}

template <class F> inline F sym(void* h, const char* name) {
#ifdef _WIN32
  void* p = (void*)GetProcAddress((HMODULE)h, name);
#else
  void* p = dlsym(h, name);
#endif
  if (!p) throw std::runtime_error(std::string("falta el simbolo ") + name);
  return reinterpret_cast<F>(p);
}

inline Api& api() {
  static Api a = [] {
    std::string path = find();
#ifdef _WIN32
    void* h = (void*)LoadLibraryA(path.c_str());
#else
    void* h = dlopen(path.c_str(), RTLD_NOW);
#endif
    if (!h) throw std::runtime_error("no se pudo cargar " + path);
    Api x;
    x.version  = sym<const char* (*)()>(h, "spkui_version");
    x.set_cb   = sym<void (*)(msg_cb, void*)>(h, "spkui_set_message_callback");
    x.eval     = sym<int (*)(const char*)>(h, "spkui_eval");
    x.close    = sym<int (*)()>(h, "spkui_close");
    x.run_html = sym<int (*)(const char*, const char*, unsigned, unsigned, const char*, unsigned)>(h, "spkui_run_html");
    x.open     = sym<int (*)(const char*, unsigned)>(h, "spkui_open");
    return x;
  }();
  return a;
}

inline std::function<void(const std::string&, const std::string&)>& handler() {
  static std::function<void(const std::string&, const std::string&)> h;
  return h;
}
inline void trampoline(const char* n, const char* d, void*) { if (handler()) handler()(n ? n : "", d ? d : ""); }
}  // namespace detail

inline std::string version() { return detail::api().version(); }

// Registra (o quita, con un std::function vacío) el manejador de los spkui_emit() de la página.
inline void on_message(std::function<void(const std::string&, const std::string&)> h) {
  detail::handler() = h;
  detail::api().set_cb(h ? detail::trampoline : nullptr, nullptr);
}

// Ejecuta JS en la página; seguro desde cualquier hilo. Devuelve 0 si salió bien.
inline int eval(const std::string& js) { return detail::api().eval(js.c_str()); }
inline int close() { return detail::api().close(); }

// Abre la ventana y NO vuelve hasta que se cierra.
inline int run(const std::string& html, const std::string& title = "spkui", unsigned width = 800, unsigned height = 600,
               const std::string& base_dir = ".", unsigned flags = 0) {
  return detail::api().run_html(html.c_str(), title.c_str(), width, height, base_dir.c_str(), flags);
}

// Abre un .htv / .spk / .wsk en este proceso y NO vuelve hasta que se cierra.
inline int open(const std::string& path, unsigned flags = 0) { return detail::api().open(path.c_str(), flags); }

}  // namespace spkui
#endif
