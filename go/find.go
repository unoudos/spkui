package spkui

import (
	"os"
	"path/filepath"
	"runtime"
)

func libName() string {
	switch runtime.GOOS {
	case "windows":
		return "spkui.dll"
	case "darwin":
		return "libspkui.dylib"
	}
	return "libspkui.so"
}

// findLib busca la librería: SPKUI_DLL, junto al ejecutable, ./lib, o ../target/release (desarrollo).
func findLib() (string, error) {
	name := libName()
	cands := []string{os.Getenv("SPKUI_DLL")}
	if exe, err := os.Executable(); err == nil {
		d := filepath.Dir(exe)
		cands = append(cands, filepath.Join(d, name), filepath.Join(d, "lib", name))
	}
	cands = append(cands, filepath.Join("lib", name), filepath.Join("..", "target", "release", name),
		filepath.Join("..", "..", "target", "release", name), filepath.Join("..", "..", "..", "target", "release", name))
	if runtime.GOOS == "windows" { // instalaciones habituales de Spork
		cands = append(cands, `C:\spork\`+name, `C:\spork_studio\`+name)
	}
	cands = append(cands, os.Getenv("VSPK_DLL")) // alias antiguo: el último, por si apunta a una librería vieja
	for _, c := range cands {
		if c == "" {
			continue
		}
		if st, err := os.Stat(c); err == nil && !st.IsDir() {
			return c, nil
		}
	}
	return downloadLib(name) // última opción: bajarla de la release de GitHub (SPKUI_NO_DOWNLOAD=1 lo desactiva)
}
