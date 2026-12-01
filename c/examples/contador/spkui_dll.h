/*
 * spkui_dll.h — API C de spkui como librería (spkui.dll / libspkui.so / libspkui.dylib).
 * Es el contrato del que salen los bindings de Python, PHP, JS y Go (misma lista de funciones).
 * No es el spkui.h de run_spkui (ese lanza spkui.exe y habla por HTTP/SSE).
 *
 * spkui_run_html() debe llamarse desde el HILO PRINCIPAL y no vuelve hasta que se cierra la ventana
 * (como mainloop() de tkinter). El resto puede llamarse desde otros hilos o dentro del callback.
 */
#ifndef SPKUI_DLL_H
#define SPKUI_DLL_H

#ifdef __cplusplus
extern "C" {
#endif

/* flags de spkui_run_html */
#define SPKUI_DEVTOOLS       1u
#define SPKUI_FRAMELESS      2u
#define SPKUI_ALWAYS_ON_TOP  4u
#define SPKUI_NO_DMABUF      8u   /* solo Linux: WEBKIT_DISABLE_DMABUF_RENDERER=1 (pantalla en blanco con algunas NVIDIA) */

/* códigos de retorno */
#define SPKUI_OK            0
#define SPKUI_E_NO_WINDOW  (-1)
#define SPKUI_E_NULL_ARG   (-2)
#define SPKUI_E_LOCK       (-3)
#define SPKUI_E_CREATE     (-4)   /* no se pudo crear la ventana */
#define SPKUI_E_PANIC      (-5)   /* pánico interno capturado */

/* La página llama a spkui_emit(nombre, datos) y llega aquí (datos = JSON como texto). */
typedef void (*spkui_msg_cb)(const char *name, const char *data, void *user);

const char *spkui_version(void);
void spkui_set_message_callback(spkui_msg_cb cb, void *user);   /* cb = NULL lo quita */
int  spkui_eval(const char *js);       /* ejecuta JS en la página; no espera resultado */
int  spkui_close(void);                /* pide cerrar; hace volver a spkui_run_html */
int  spkui_run_html(const char *html, const char *title, unsigned int width, unsigned int height,
                   const char *base_dir /* NULL = "." */, unsigned int flags);
int  spkui_open(const char *path, unsigned int flags);  /* .htv/.spk/.wsk en este proceso; bloquea */
int  spkui_open_config(const char *config_json);       /* como `spkui --config x.json`; bloquea */

#ifdef __cplusplus
}
#endif
#endif
