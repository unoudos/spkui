package spkui

import (
	"crypto/sha256"
	"encoding/hex"
	"errors"
	"fmt"
	"io"
	"net/http"
	"os"
	"path/filepath"
	"runtime"
	"strings"
	"time"
)

// LibVersion es la versión de la librería nativa que se descarga (tag vX de la release de GitHub).
const LibVersion = "0.2.0-beta.1"

// downloadLib baja la librería de la release de GitHub de esta versión, verifica su SHA256 y la deja en la
// caché del usuario (SPKUI_HOME, %LOCALAPPDATA%\spkui o ~/.cache/spkui). SPKUI_RELEASE_URL permite un espejo propio.
func downloadLib(name string) (string, error) {
	if os.Getenv("SPKUI_NO_DOWNLOAD") != "" {
		return "", errors.New("no encuentro " + name + "; define SPKUI_DLL=ruta (la descarga automática está desactivada)")
	}
	osName := map[string]string{"windows": "windows", "darwin": "macos"}[runtime.GOOS]
	ext := map[string]string{"windows": "dll", "darwin": "dylib"}[runtime.GOOS]
	if osName == "" {
		osName, ext = "linux", "so"
	}
	arch := "x64"
	if runtime.GOARCH == "arm64" {
		arch = "arm64"
	}
	asset := fmt.Sprintf("spkui-%s-%s.%s", osName, arch, ext)

	home := os.Getenv("SPKUI_HOME")
	if home == "" {
		if runtime.GOOS == "windows" {
			base := os.Getenv("LOCALAPPDATA")
			if base == "" {
				base = os.TempDir()
			}
			home = filepath.Join(base, "spkui")
		} else {
			base := os.Getenv("XDG_CACHE_HOME")
			if base == "" {
				h, _ := os.UserHomeDir()
				base = filepath.Join(h, ".cache")
			}
			home = filepath.Join(base, "spkui")
		}
	}
	dir := filepath.Join(home, LibVersion)
	dest := filepath.Join(dir, name)
	if st, err := os.Stat(dest); err == nil && !st.IsDir() {
		return dest, nil
	}
	if err := os.MkdirAll(dir, 0o755); err != nil {
		return "", err
	}
	base := os.Getenv("SPKUI_RELEASE_URL")
	if base == "" {
		base = "https://github.com/unoudos/spkui/releases/download/v" + LibVersion + "/"
	}
	if !strings.HasSuffix(base, "/") {
		base += "/"
	}
	cli := &http.Client{Timeout: 180 * time.Second}
	get := func(u string) ([]byte, error) {
		r, err := cli.Get(u)
		if err != nil {
			return nil, err
		}
		defer r.Body.Close()
		if r.StatusCode != 200 {
			return nil, fmt.Errorf("%s: HTTP %d", u, r.StatusCode)
		}
		return io.ReadAll(r.Body)
	}
	sums, err := get(base + "SHA256SUMS")
	if err != nil {
		return "", fmt.Errorf("no pude descargar SHA256SUMS (%v); define SPKUI_DLL=ruta para usar una librería local", err)
	}
	want := ""
	for _, ln := range strings.Split(string(sums), "\n") {
		f := strings.Fields(ln)
		if len(f) >= 2 && strings.TrimPrefix(f[1], "*") == asset {
			want = strings.ToLower(f[0])
			break
		}
	}
	if want == "" {
		return "", fmt.Errorf("SHA256SUMS de la release v%s no incluye %s", LibVersion, asset)
	}
	data, err := get(base + asset)
	if err != nil {
		return "", err
	}
	h := sha256.Sum256(data)
	if hex.EncodeToString(h[:]) != want {
		return "", fmt.Errorf("SHA256 de %s no coincide: descarga rechazada", asset)
	}
	tmp := dest + ".part"
	if err := os.WriteFile(tmp, data, 0o755); err != nil {
		return "", err
	}
	return dest, os.Rename(tmp, dest)
}
