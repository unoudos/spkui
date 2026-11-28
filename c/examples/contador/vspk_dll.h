/*
 * vspk_dll.h — API C de vspk como librería (vspk.dll / libvspk.so / libvspk.dylib).
 * Es el contrato del que salen los bindings de Python, PHP, JS y Go (misma lista de funciones).
 * No es el vspk.h de run_vspk (ese lanza vspk.exe y habla por HTTP/SSE).
 *
 * vspk_run_html() debe llamarse desde el HILO PRINCIPAL y no vuelve hasta que se cierra la ventana
 * (como mainloop() de tkinter). El resto puede llamarse desde otros hilos o dentro del callback.
 */
#ifndef VSPK_DLL_H
#define VSPK_DLL_H

#ifdef __cplusplus
extern "C" {
#endif

/* flags de vspk_run_html */
#define VSPK_DEVTOOLS       1u
#define VSPK_FRAMELESS      2u
#define VSPK_ALWAYS_ON_TOP  4u
#define VSPK_NO_DMABUF      8u   /* solo Linux: WEBKIT_DISABLE_DMABUF_RENDERER=1 (pantalla en blanco con algunas NVIDIA) */

/* códigos de retorno */
#define VSPK_OK            0
#define VSPK_E_NO_WINDOW  (-1)
#define VSPK_E_NULL_ARG   (-2)
#define VSPK_E_LOCK       (-3)
#define VSPK_E_CREATE     (-4)   /* no se pudo crear la ventana */
#define VSPK_E_PANIC      (-5)   /* pánico interno capturado */

/* La página llama a vspk_emit(nombre, datos) y llega aquí (datos = JSON como texto). */
typedef void (*vspk_msg_cb)(const char *name, const char *data, void *user);

const char *vspk_version(void);
void vspk_set_message_callback(vspk_msg_cb cb, void *user);   /* cb = NULL lo quita */
int  vspk_eval(const char *js);       /* ejecuta JS en la página; no espera resultado */
int  vspk_close(void);                /* pide cerrar; hace volver a vspk_run_html */
int  vspk_run_html(const char *html, const char *title, unsigned int width, unsigned int height,
                   const char *base_dir /* NULL = "." */, unsigned int flags);
int  vspk_open(const char *path, unsigned int flags);  /* .htv/.spk/.wsk en este proceso; bloquea */
int  vspk_open_config(const char *config_json);       /* como `vspk --config x.json`; bloquea */

#ifdef __cplusplus
}
#endif
#endif
