# Publicar spkui

Todo lo que cuelga de una release sale del tag `vX.Y.Z` (la CI `release.yml` compila Windows, Linux y macOS, sube
`spkui-<so>-<arq>.<ext>` + `SHA256SUMS` a la release de GitHub y publica los paquetes que tengan su secreto).

## 0. Una vez
- Renombra el repositorio en GitHub a `unoudos/spkui`.
- Secretos del repositorio (Settings → Secrets → Actions): `PYPI_API_TOKEN`, `NPM_TOKEN`, `CARGO_REGISTRY_TOKEN`, `NUGET_API_KEY`.
- La versión está en: `Cargo.toml`, `python/pyproject.toml` (`0.3.2b1`), `ts/package.json`, `csharp/lib/Spkui.csproj`,
  `java/pom.xml`, `julia/Project.toml`, `v/v.mod`, y la constante de descarga de cada binding
  (`Spkui::VERSION` en PHP, `LibVersion` en Go, `LIB_VERSION` en Java/Julia/V, `LibVersion` en C#). Cámbiala en todos a la vez.

## 1. Release (PyPI, npm, crates.io, NuGet automáticos)
```
git tag v0.3.2-beta.1 && git push origin v0.3.2-beta.1
```
Cuando termine la CI, la release de GitHub tiene los binarios y los paquetes con secreto ya están publicados.

## 2. Lo que se publica con un paso manual
- **Packagist (PHP)**: en packagist.org → Submit → `https://github.com/unoudos/spkui`. Ya hay `composer.json` en la raíz y
  `.gitattributes` deja el paquete solo con el PHP. Activa el webhook de GitHub para que se actualice con cada tag.
- **Go**: el módulo vive en `go/`, así que el tag lleva prefijo: `git tag go/v0.3.2-beta.1 && git push origin go/v0.3.2-beta.1`.
  Después `GOPROXY=proxy.golang.org go list -m github.com/unoudos/spkui/go@go/v0.3.2-beta.1` para que pkg.go.dev lo indexe.
- **Java (Maven Central)**: aplazado. Cuando se retome: crea el espacio `io.github.unoudos` en central.sonatype.com (verifica tu cuenta
  de GitHub), cambia el `groupId` de `java/pom.xml` a `io.github.unoudos`, añade sources/javadoc/firma GPG y `mvn deploy`.
  Mientras tanto Java se usa copiando `Spkui.java` (con JNA) al proyecto.
- **Julia**: registra el paquete en el Registro General con `@JuliaRegistrator register subdir=julia` en un comentario del commit.
- **V**: publica en vpm.vlang.io con tu cuenta de GitHub (`v.mod` ya está en `v/`).
- **vcpkg / Conan (C/C++)**: opcional; el header `cpp/spkui.hpp` se puede copiar a mano.

## 3. Comprobar
Instala cada paquete en un proyecto limpio y ejecuta el ejemplo del contador: la primera vez baja la librería y abre la ventana.
