package vspk

import (
	"errors"
	"os"
	"path/filepath"
	"runtime"
)

func libName() string {
	switch runtime.GOOS {
	case "windows":
		return "vspk.dll"
	case "darwin":
		return "libvspk.dylib"
	}
	return "libvspk.so"
}

// findLib busca la librería: VSPK_DLL, junto al ejecutable, ./lib, o ../target/release (desarrollo).
func findLib() (string, error) {
	name := libName()
	cands := []string{os.Getenv("VSPK_DLL")}
	if exe, err := os.Executable(); err == nil {
		d := filepath.Dir(exe)
		cands = append(cands, filepath.Join(d, name), filepath.Join(d, "lib", name))
	}
	cands = append(cands, filepath.Join("lib", name), filepath.Join("..", "target", "release", name),
		filepath.Join("..", "..", "target", "release", name), filepath.Join("..", "..", "..", "target", "release", name))
	if runtime.GOOS == "windows" { // instalaciones habituales de Spork
		cands = append(cands, `C:\spork\`+name, `C:\spork_studio\`+name)
	}
	for _, c := range cands {
		if c == "" {
			continue
		}
		if st, err := os.Stat(c); err == nil && !st.IsDir() {
			return c, nil
		}
	}
	return "", errors.New("no encuentro " + name + "; define VSPK_DLL=ruta o copia la librería junto al ejecutable")
}
