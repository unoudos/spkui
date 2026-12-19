# Publicar spkui

Todo lo que cuelga de una release sale del tag `vX.Y.Z` (la CI `release.yml` compila Windows, Linux y macOS, sube
`spkui-<so>-<arq>.<ext>` + `SHA256SUMS` a la release de GitHub y publica los paquetes que tengan su secreto).

## 0. Una vez
- Renombra el repositorio en GitHub a `unoudos/spkui`.
- Secretos del repositorio (Settings → Secrets → Actions): `PYPI_API_TOKEN`, `NPM_TOKEN`, `CARGO_REGISTRY_TOKEN`.
- La versión está en: `Cargo.toml`, `python/pyproject.toml` (`0.4.0b4`), `ts/package.json`,
  `java/pom.xml`, `julia/Project.toml`, y la constante de descarga de cada binding
  (`LIB_VERSION` en Java/Julia). Cámbiala en todos a la vez.

## 1. Release (PyPI, npm y crates.io automáticos)
```
git tag v0.4.0-beta.4 && git push origin v0.4.0-beta.4
```
Cuando termine la CI, la release de GitHub tiene los binarios y los paquetes con secreto ya están publicados.

## 2. Lo que se publica con un paso manual
- **Java (Maven Central)**: aplazado. Cuando se retome: crea el espacio `io.github.unoudos` en central.sonatype.com (verifica tu cuenta
  de GitHub), cambia el `groupId` de `java/pom.xml` a `io.github.unoudos`, añade sources/javadoc/firma GPG y `mvn deploy`.
  Mientras tanto Java se usa copiando `Spkui.java` (con JNA) al proyecto.
- **Julia**: registra el paquete en el Registro General con `@JuliaRegistrator register subdir=julia` en un comentario del commit.
- **vcpkg / Conan (C/C++)**: opcional; el header `cpp/spkui.hpp` se puede copiar a mano.

## 3. Comprobar
Instala cada paquete en un proyecto limpio y ejecuta el ejemplo del contador: la primera vez baja la librería y abre la ventana.
